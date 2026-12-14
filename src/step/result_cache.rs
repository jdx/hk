//! Remembers that a check passed, so the same check is not run again on
//! exactly the same file contents.
//!
//! A step opts in with `cache = true`. Only a check that exited successfully
//! is recorded, and only a check is ever skipped: a fixer always runs.
//!
//! An entry is an empty file named after a key. The key is a SHA-256 over the
//! hk version, the step's rendered command, working directory, environment,
//! shell and stdin, the content (not the mtime) of the files the check
//! reads: the job's files, or, when the step sets `cache_inputs`, the files
//! those globs match, the content of the configuration files named in
//! `cache_config` found beside those files or in any parent directory, and
//! the identity of each executable named in `cache_tools`. Entries are
//! renamed into place, so concurrent hk processes never see a partial entry,
//! and the directory is pruned to [`MAX_ENTRIES`] on write.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::{Result, env, glob, settings::Settings};

/// Most entries kept; the oldest are deleted beyond it.
const MAX_ENTRIES: usize = 2000;
/// Entries not used for this long are deleted.
const MAX_AGE: Duration = Duration::from_secs(14 * 24 * 60 * 60);

/// What a check's result is keyed on, besides the contents of its files.
pub struct Inputs<'a> {
    pub step: &'a str,
    pub command: &'a str,
    pub dir: &'a Path,
    pub env: &'a [(String, String)],
    pub clean_git_env: bool,
    pub shell: Option<String>,
    pub stdin: Option<&'a str>,
    /// Files the check reads when the step lists no `cache_inputs`.
    pub files: &'a [PathBuf],
    /// Globs of files the whole check depends on, replacing `files`.
    pub cache_inputs: Option<&'a [String]>,
    /// Executables the check runs, keyed on the file each one resolves to.
    pub tools: &'a [String],
    /// The `PATH` the command sees, for resolving `tools`; `None` for hk's own.
    pub path: Option<&'a str>,
    /// The `PATHEXT` the command sees on Windows; `None` for hk's own.
    pub pathext: Option<&'a str>,
    /// Configuration file names the tool looks for beside each file it reads
    /// and in every parent directory, added to the files in the key.
    pub config: &'a [String],
}

fn dir() -> PathBuf {
    env::HK_CACHE_DIR.join("results")
}

fn entry_path(key: &str) -> PathBuf {
    dir().join(key)
}

fn add(buf: &mut Vec<u8>, label: &str, value: &[u8]) {
    // Length-prefixed, so ("ab", "c") and ("a", "bc") hash differently.
    buf.extend((label.len() as u64).to_le_bytes());
    buf.extend(label.as_bytes());
    buf.extend((value.len() as u64).to_le_bytes());
    buf.extend(value);
}

fn add_file(buf: &mut Vec<u8>, path: &Path) -> Result<()> {
    let content = xx::hash::file_hash_sha256(path)?;
    add(buf, &path.to_string_lossy(), content.as_bytes());
    Ok(())
}

/// Every file in the work tree (tracked, or untracked and not ignored).
fn work_tree_files() -> Result<Vec<PathBuf>> {
    let output = std::process::Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()?;
    if !output.status.success() {
        eyre::bail!("git ls-files failed");
    }
    Ok(output
        .stdout
        .split(|b| *b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| PathBuf::from(String::from_utf8_lossy(p).into_owned()))
        .collect())
}

/// The key for a check, or `None` when it cannot be keyed (a file cannot be
/// read, or git cannot list the inputs): such a check always runs.
pub fn key(inputs: &Inputs) -> Option<String> {
    key_result(inputs)
        .map_err(|err| debug!("{}: not caching: {err:#}", inputs.step))
        .ok()
}

fn key_result(inputs: &Inputs) -> Result<String> {
    // First, since a tool that cannot be keyed makes hashing the files moot.
    let tools = inputs
        .tools
        .iter()
        .map(|tool| {
            let identity = tool_identity(tool, inputs.path, inputs.pathext, inputs.dir)?;
            Ok((tool, identity))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut buf = Vec::new();
    add(&mut buf, "hk", env!("CARGO_PKG_VERSION").as_bytes());
    add(&mut buf, "step", inputs.step.as_bytes());
    add(&mut buf, "command", inputs.command.as_bytes());
    add(&mut buf, "dir", inputs.dir.to_string_lossy().as_bytes());
    for (k, v) in inputs.env {
        add(&mut buf, &format!("env:{k}"), v.as_bytes());
    }
    add(&mut buf, "clean_git_env", &[u8::from(inputs.clean_git_env)]);
    add(
        &mut buf,
        "shell",
        inputs.shell.as_deref().unwrap_or("").as_bytes(),
    );
    add(&mut buf, "stdin", inputs.stdin.unwrap_or("").as_bytes());
    let mut files = match inputs.cache_inputs {
        Some(globs) => glob::get_matches(globs, &work_tree_files()?)?,
        None => inputs.files.to_vec(),
    };
    if inputs.cache_inputs.is_some() && files.is_empty() {
        // A typo in the globs would otherwise key on nothing and skip forever.
        eyre::bail!("cache_inputs matched no files");
    }
    files.sort();
    files.dedup();
    for file in &files {
        add_file(&mut buf, file)?;
    }
    for config in config_files(inputs.config, &files, inputs.dir)? {
        add(&mut buf, "config", config.to_string_lossy().as_bytes());
        add_file(&mut buf, &config)?;
    }
    for (tool, identity) in tools {
        add(&mut buf, &format!("tool:{tool}"), identity.as_bytes());
    }
    Ok(xx::hash::sha256(&buf))
}

/// Every file named in `names` that exists beside one of `files`, beside
/// `dir`, or in a parent directory of either, up to the filesystem root:
/// tools that look for their configuration upward stop at the first one they
/// find, so keying on all of them is never too few.
fn config_files(names: &[String], files: &[PathBuf], dir: &Path) -> Result<Vec<PathBuf>> {
    if names.is_empty() {
        return Ok(vec![]);
    }
    let root = std::env::current_dir()?;
    let mut dirs = BTreeSet::new();
    let starts = files
        .iter()
        .filter_map(|file| root.join(file).parent().map(Path::to_path_buf))
        .chain(std::iter::once(root.join(dir)));
    for start in starts {
        let mut next = Some(start.as_path());
        // Every ancestor of a directory already seen is in the set too.
        while let Some(dir) = next
            && dirs.insert(dir.to_path_buf())
        {
            next = dir.parent();
        }
    }
    let mut found = vec![];
    for dir in &dirs {
        for name in names {
            let path = dir.join(name);
            if path.is_file() {
                found.push(path);
            }
        }
    }
    Ok(found)
}

/// What a tool's results depend on besides its arguments and inputs: the
/// executable `name` runs as, with its size, modification time and (on Unix)
/// inode, so installing another version, in place or elsewhere, changes it.
fn tool_identity(
    name: &str,
    path: Option<&str>,
    pathext: Option<&str>,
    dir: &Path,
) -> Result<String> {
    let real = resolve_tool(name, path, pathext, dir)?;
    let meta = std::fs::metadata(&real)?;
    // Signed, so times before 1970 stay distinct instead of all reading 0.
    let modified = match meta.modified()?.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => after.as_nanos() as i128,
        Err(before) => -(before.duration().as_nanos() as i128),
    };
    #[cfg(unix)]
    let inode = std::os::unix::fs::MetadataExt::ino(&meta);
    #[cfg(not(unix))]
    let inode = 0;
    Ok(format!(
        "{}\0{}\0{modified}\0{inode}",
        real.display(),
        meta.len()
    ))
}

/// The executable file `name` runs as. A launcher that picks a version at
/// run time is refused, since its file does not change when the version it
/// runs does: a shim (mise's, asdf's, rbenv's, …), a script, or a binary
/// under another name, such as rustup's proxies.
///
/// A mise shim could be followed with `mise which`, but that costs about as
/// much as the shim launch a skipped check saves.
fn resolve_tool(
    name: &str,
    path: Option<&str>,
    pathext: Option<&str>,
    dir: &Path,
) -> Result<PathBuf> {
    let found = find_on_path(name, path, pathext, dir)?;
    let real = std::fs::canonicalize(&found)?;
    let in_shims = found
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|dir| dir == "shims");
    if in_shims || (is_program(&real, "mise") && !is_program(Path::new(name), "mise")) {
        eyre::bail!(
            "{} is a shim, which does not change with the version it runs",
            found.display()
        );
    }
    if !is_program(&real, name) {
        eyre::bail!(
            "{name} resolves to {}, a launcher that picks the version it runs",
            real.display()
        );
    }
    if let Some(proxy) = multi_call_proxy(&real)? {
        eyre::bail!(
            "{name} resolves to {}, a copy of or link to {}, which picks the version it runs",
            real.display(),
            proxy.display()
        );
    }
    if is_script(&real)? {
        eyre::bail!(
            "{name} resolves to the script {}, which does not change with what it runs",
            real.display()
        );
    }
    Ok(real)
}

/// The launcher `real` is a hard link to or copy of, if any: a multi-call
/// binary such as rustup, whose proxies (`rustfmt`, `cargo`, …) keep the
/// tool's name while their file describes the launcher. On Unix any file with
/// more than one name is treated as one; everywhere, so is a file the same
/// size as a `rustup` beside it, which covers rustup's copied proxies.
fn multi_call_proxy(real: &Path) -> Result<Option<PathBuf>> {
    let meta = std::fs::metadata(real)?;
    #[cfg(unix)]
    if std::os::unix::fs::MetadataExt::nlink(&meta) > 1 {
        return Ok(Some(real.to_path_buf()));
    }
    let Some(dir) = real.parent() else {
        return Ok(None);
    };
    for launcher in ["rustup", "rustup.exe", "rustup-init", "rustup-init.exe"] {
        let candidate = dir.join(launcher);
        if candidate != real
            && std::fs::metadata(&candidate).is_ok_and(|m| m.is_file() && m.len() == meta.len())
        {
            return Ok(Some(candidate));
        }
    }
    Ok(None)
}

/// Whether `path`'s file name is the program `name` (ignoring a Windows
/// executable extension and case there).
fn is_program(path: &Path, name: &str) -> bool {
    let name = Path::new(name);
    if cfg!(windows) {
        let stem = |p: &Path| p.file_stem().map(|s| s.to_string_lossy().to_lowercase());
        stem(path).is_some() && stem(path) == stem(name)
    } else {
        path.file_name().is_some() && path.file_name() == name.file_name()
    }
}

fn is_script(path: &Path) -> Result<bool> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if ["bat", "cmd", "ps1"].contains(&ext.as_str()) {
        return Ok(true);
    }
    use std::io::Read;
    let mut magic = [0u8; 2];
    let n = std::fs::File::open(path)?.read(&mut magic)?;
    Ok(n == 2 && magic == *b"#!")
}

/// The executable `name` runs as on `path` (hk's `PATH` when `None`), with
/// relative entries taken from `dir`, as the command would find it.
///
/// On Windows, `cmd.exe` looks in the working directory before `PATH`, and
/// both it and a directly started program try the step's `PATHEXT`. When the
/// working directory holds a match that `PATH` alone would not pick, which of
/// the two runs depends on how the command starts, so the tool is not keyed.
fn find_on_path(
    name: &str,
    path: Option<&str>,
    pathext: Option<&str>,
    dir: &Path,
) -> Result<PathBuf> {
    let program = Path::new(name);
    let extensions = || -> Vec<String> {
        if cfg!(windows) && program.extension().is_none() {
            pathext
                .map(str::to_string)
                .or_else(|| std::env::var("PATHEXT").ok())
                .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string())
                .split(';')
                .filter(|ext| !ext.is_empty())
                .map(str::to_string)
                .collect()
        } else {
            vec![String::new()]
        }
    };
    let in_dir = |base: &Path| {
        extensions()
            .into_iter()
            .map(|ext| {
                // Append in OS bytes: `display()` would mangle non-UTF-8 names.
                let mut candidate = base.join(program).into_os_string();
                candidate.push(ext);
                PathBuf::from(candidate)
            })
            .find(|c| is_executable(c))
    };
    let not_found = || eyre::eyre!("{name} is not on PATH");
    if program.components().count() > 1 {
        return in_dir(dir).ok_or_else(not_found);
    }
    let path = path
        .map(std::ffi::OsString::from)
        .or_else(|| std::env::var_os("PATH"))
        .ok_or_else(not_found)?;
    let on_path = std::env::split_paths(&path).find_map(|entry| in_dir(&dir.join(entry)));
    if cfg!(windows)
        && let Some(local) = in_dir(dir)
        && on_path.as_ref() != Some(&local)
    {
        eyre::bail!(
            "{} in the working directory may run instead of the {name} on PATH",
            local.display()
        );
    }
    on_path.ok_or_else(not_found)
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    meta.is_file()
}

/// Whether check results are cached at all: `HK_CACHE=0` turns off every hk
/// cache, the `result_cache` setting only this one.
pub fn enabled() -> bool {
    *env::HK_CACHE && Settings::get().result_cache
}

/// Whether a check with this key already passed. A hit refreshes the entry's
/// age so a check that keeps being skipped is not pruned.
pub fn hit(key: &str) -> bool {
    if !enabled() {
        return false;
    }
    let path = entry_path(key);
    if !path.is_file() {
        return false;
    }
    if let Ok(file) = std::fs::File::options().write(true).open(&path) {
        let _ = file.set_modified(SystemTime::now());
    }
    true
}

/// Records that the check with this key passed.
pub fn record(key: &str) {
    if !enabled() {
        return;
    }
    if let Err(err) = write(key) {
        warn!("failed to write a step result: {err:#}");
    }
}

fn write(key: &str) -> Result<()> {
    let dir = dir();
    std::fs::create_dir_all(&dir)?;
    let path = entry_path(key);
    let tmp = dir.join(format!("{key}.{}.tmp", std::process::id()));
    std::fs::write(&tmp, b"")?;
    if let Err(err) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.into());
    }
    prune(&dir, MAX_ENTRIES, MAX_AGE);
    Ok(())
}

/// Deletes entries past `max_age`, then the oldest beyond `max_entries`.
/// Another process may delete the same entry first; that is not an error.
fn prune(dir: &Path, max_entries: usize, max_age: Duration) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    let mut entries = vec![];
    for entry in read.flatten() {
        let Ok(modified) = entry.metadata().and_then(|m| m.modified()) else {
            continue;
        };
        let age = now.duration_since(modified).unwrap_or_default();
        let name = entry.file_name();
        let is_tmp = name.to_string_lossy().ends_with(".tmp");
        // A temporary file is only left behind by a crash; give a live
        // writer a minute before treating it as one.
        if age > max_age || (is_tmp && age > Duration::from_secs(60)) {
            let _ = std::fs::remove_file(entry.path());
        } else if !is_tmp {
            entries.push((modified, entry.path()));
        }
    }
    if entries.len() > max_entries {
        entries.sort();
        let excess = entries.len() - max_entries;
        for (_, path) in entries.into_iter().take(excess) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs<'a>(command: &'a str, files: &'a [PathBuf]) -> Inputs<'a> {
        Inputs {
            step: "s",
            command,
            dir: Path::new("/repo"),
            env: &[],
            clean_git_env: false,
            shell: None,
            stdin: None,
            files,
            cache_inputs: None,
            tools: &[],
            path: None,
            pathext: None,
            config: &[],
        }
    }

    #[test]
    fn key_follows_content_and_command_not_mtime() {
        let tmp = tempfile::tempdir().unwrap();
        let f = tmp.path().join("a.txt");
        std::fs::write(&f, "one").unwrap();
        let files = [f.clone()];
        let k1 = key(&inputs("lint", &files)).unwrap();
        // Rewriting the same bytes changes the mtime only.
        std::fs::write(&f, "one").unwrap();
        assert_eq!(k1, key(&inputs("lint", &files)).unwrap());
        assert_ne!(k1, key(&inputs("lint --strict", &files)).unwrap());
        std::fs::write(&f, "two").unwrap();
        assert_ne!(k1, key(&inputs("lint", &files)).unwrap());
    }

    /// An executable `name` in `dir` that is not a script.
    #[cfg(unix)]
    fn binary(dir: &Path, name: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, b"\x7fELF fake").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[test]
    fn key_follows_the_tool_executable() {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        let tool = binary(&bin, "fmt");
        let f = tmp.path().join("a.sh");
        std::fs::write(&f, "x").unwrap();
        let files = [f];
        let path = bin.to_string_lossy().into_owned();
        let tools = ["fmt".to_string()];
        let key_now = || {
            key(&Inputs {
                tools: &tools,
                path: Some(&path),
                ..inputs("fmt -d", &files)
            })
            .unwrap()
        };
        let k1 = key_now();
        assert_eq!(k1, key_now());
        assert_ne!(k1, key(&inputs("fmt -d", &files)).unwrap());
        // Reinstalled in place: same path, another modification time.
        let f = std::fs::File::options().write(true).open(&tool).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(3600))
            .unwrap();
        let k2 = key_now();
        assert_ne!(k1, k2);
        // Another version, earlier on PATH.
        let newer = tmp.path().join("newer");
        binary(&newer, "fmt");
        let path2 = format!("{}:{path}", newer.display());
        let k3 = key(&Inputs {
            tools: &tools,
            path: Some(&path2),
            ..inputs("fmt -d", &files)
        })
        .unwrap();
        assert_ne!(k2, k3);
    }

    #[cfg(unix)]
    #[test]
    fn a_tool_whose_version_cannot_be_told_is_not_cached() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        // Missing.
        assert!(resolve_tool("absent", Some(&dir.to_string_lossy()), None, dir).is_err());
        // A script, such as a Python entry point or a tool stub.
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("lint"), "#!/bin/sh\nexec real-lint\n").unwrap();
        std::fs::set_permissions(bin.join("lint"), std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(resolve_tool("lint", Some(&bin.to_string_lossy()), None, dir).is_err());
        // A proxy under another name, such as rustup's `rustfmt`.
        binary(&bin, "rustup");
        std::os::unix::fs::symlink(bin.join("rustup"), bin.join("rustfmt")).unwrap();
        assert!(resolve_tool("rustfmt", Some(&bin.to_string_lossy()), None, dir).is_err());
        // A hard-linked proxy keeps the tool's name, as rustup's can.
        let hard = dir.join("hard");
        binary(&hard, "rustup");
        std::fs::hard_link(hard.join("rustup"), hard.join("rustfmt")).unwrap();
        assert!(resolve_tool("rustfmt", Some(&hard.to_string_lossy()), None, dir).is_err());
        // So does a copy beside rustup.
        let copied = dir.join("copied");
        binary(&copied, "rustup");
        std::fs::copy(copied.join("rustup"), copied.join("rustfmt")).unwrap();
        assert!(resolve_tool("rustfmt", Some(&copied.to_string_lossy()), None, dir).is_err());
        // Another version manager's shim.
        let shims = dir.join("shims");
        binary(&shims, "fmt");
        assert!(resolve_tool("fmt", Some(&shims.to_string_lossy()), None, dir).is_err());
        // A working directory whose name is not UTF-8 is searched as it is.
        // Linux only: macOS file systems refuse such names.
        #[cfg(target_os = "linux")]
        {
            let odd =
                dir.join(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(b"odd\xff"));
            let tool = binary(&odd.join("bin"), "fmt");
            assert_eq!(find_on_path("fmt", Some("bin"), None, &odd).unwrap(), tool);
        }
        // A real binary resolves to itself.
        let real = binary(&dir.join("real"), "fmt");
        assert_eq!(
            resolve_tool("fmt", Some(&dir.join("real").to_string_lossy()), None, dir).unwrap(),
            real.canonicalize().unwrap()
        );
        // And a check keyed on a missing tool is never cached.
        let files: [PathBuf; 0] = [];
        let tools = ["absent".to_string()];
        let path = dir.to_string_lossy().into_owned();
        assert!(
            key(&Inputs {
                tools: &tools,
                path: Some(&path),
                ..inputs("absent", &files)
            })
            .is_none()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_mise_shim_is_not_followed() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        // mise's shims are symlinks to mise itself, wherever they live.
        let mise = binary(&dir.join("bin"), "mise");
        let links = dir.join("links");
        std::fs::create_dir_all(&links).unwrap();
        std::os::unix::fs::symlink(&mise, links.join("fmt")).unwrap();
        let err = resolve_tool("fmt", Some(&links.to_string_lossy()), None, dir).unwrap_err();
        assert!(format!("{err}").contains("shim"), "{err}");
        // mise itself is a tool like any other.
        assert!(resolve_tool("mise", Some(&dir.join("bin").to_string_lossy()), None, dir).is_ok());
    }

    #[test]
    fn key_follows_config_files_above_the_files() {
        let tmp = tempfile::tempdir().unwrap();
        let sub = tmp.path().join("a").join("b");
        std::fs::create_dir_all(&sub).unwrap();
        let f = sub.join("x.sh");
        std::fs::write(&f, "x").unwrap();
        let files = [f];
        let config = [".editorconfig".to_string()];
        let key_now = || {
            key(&Inputs {
                config: &config,
                ..inputs("fmt", &files)
            })
            .unwrap()
        };
        let k1 = key_now();
        // A config file appearing in a parent directory.
        let parent = tmp.path().join("a").join(".editorconfig");
        std::fs::write(&parent, "[*]\nindent_size = 2\n").unwrap();
        let k2 = key_now();
        assert_ne!(k1, k2);
        // Its contents changing.
        std::fs::write(&parent, "[*]\nindent_size = 4\n").unwrap();
        let k3 = key_now();
        assert_ne!(k2, k3);
        // One beside the file, which a tool may read first.
        std::fs::write(sub.join(".editorconfig"), "root = true\n").unwrap();
        let k4 = key_now();
        assert_ne!(k3, k4);
        // One in a directory that is not above any file changes nothing.
        std::fs::create_dir_all(tmp.path().join("other")).unwrap();
        std::fs::write(tmp.path().join("other").join(".editorconfig"), "x").unwrap();
        assert_eq!(k4, key_now());
        // Without `cache_config` the key ignores them.
        assert_eq!(k1, key(&inputs("fmt", &files)).unwrap());
    }

    #[test]
    fn unreadable_file_is_not_cached() {
        let files = [PathBuf::from("/nonexistent/hk-result-cache")];
        assert!(key(&inputs("lint", &files)).is_none());
    }

    #[test]
    fn prune_drops_the_oldest_beyond_the_limit() {
        let tmp = tempfile::tempdir().unwrap();
        for i in 0..5 {
            let p = tmp.path().join(format!("k{i}"));
            std::fs::write(&p, "").unwrap();
            let f = std::fs::File::options().write(true).open(&p).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(100 - i))
                .unwrap();
        }
        prune(tmp.path(), 3, MAX_AGE);
        let mut left: Vec<_> = std::fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["k2", "k3", "k4"]);
    }
}
