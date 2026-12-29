//! Remembers that a check passed, so the same check is not run again on
//! exactly the same file contents.
//!
//! A step opts in with `cache = true`. Only a check that exited successfully
//! is recorded, and only a check is ever skipped: a fixer always runs.
//!
//! An entry is an empty file named after a key. The key is a SHA-256 over the
//! hk version, the step's rendered command, working directory, environment,
//! shell and stdin, and the content (not the mtime) of the files the check
//! reads: the job's files, or, when the step sets `cache_inputs`, the files
//! those globs match. With `cache_scope = "repository"` the directories are
//! keyed relative to the worktree, so linked worktrees share entries. Entries are renamed into place, so concurrent hk
//! processes never see a partial entry, and the directory is pruned to
//! [`MAX_ENTRIES`] on write.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::{Result, env, glob};

/// Most entries kept; the oldest are deleted beyond it.
const MAX_ENTRIES: usize = 2000;
/// Entries not used for this long are deleted.
const MAX_AGE: Duration = Duration::from_secs(14 * 24 * 60 * 60);

/// The repository a `cache_scope = "repository"` step shares its passes in.
pub struct Repository {
    /// The git directory shared by the repository's linked worktrees.
    common_dir: PathBuf,
    /// The root of the current worktree.
    root: PathBuf,
}

impl Repository {
    /// `None` when either directory cannot be resolved; the pass is then keyed
    /// on absolute directories, as with the default scope.
    pub fn new(common_dir: &Path, root: &Path) -> Option<Self> {
        Some(Self {
            common_dir: common_dir.canonicalize().ok()?,
            root: root.canonicalize().ok()?,
        })
    }

    /// `dir` relative to the worktree. A directory outside the worktree stays
    /// absolute: `../x` is a different directory in each worktree. Resolving
    /// symlinks and `..` first keeps such a directory from looking inside.
    fn relative(&self, dir: &Path) -> PathBuf {
        let dir = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        match dir.strip_prefix(&self.root) {
            Ok(relative) => relative.to_path_buf(),
            Err(_) => dir,
        }
    }
}

/// What a check's result is keyed on, besides the contents of its files.
pub struct Inputs<'a> {
    pub step: &'a str,
    pub command: &'a str,
    /// Set to share the pass between the repository's linked worktrees.
    pub repository: Option<&'a Repository>,
    pub dir: &'a Path,
    /// The directory the mise environment came from, under `HK_MISE`.
    pub mise_dir: Option<&'a Path>,
    pub env: &'a [(String, String)],
    pub clean_git_env: bool,
    pub shell: Option<String>,
    pub stdin: Option<&'a str>,
    /// Files the check reads when the step lists no `cache_inputs`.
    pub files: &'a [PathBuf],
    /// Globs of files the whole check depends on, replacing `files`.
    pub cache_inputs: Option<&'a [String]>,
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
        jdx_err::bail!("git ls-files failed");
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
    let mut buf = Vec::new();
    add(&mut buf, "hk", env!("CARGO_PKG_VERSION").as_bytes());
    add(&mut buf, "step", inputs.step.as_bytes());
    add(&mut buf, "command", inputs.command.as_bytes());
    let keyed_dir = |dir: &Path| match inputs.repository {
        Some(repository) => repository.relative(dir),
        None => dir.to_path_buf(),
    };
    if let Some(repository) = inputs.repository {
        add(
            &mut buf,
            "repository",
            repository.common_dir.to_string_lossy().as_bytes(),
        );
    }
    add(
        &mut buf,
        "dir",
        keyed_dir(inputs.dir).to_string_lossy().as_bytes(),
    );
    if let Some(mise_dir) = inputs.mise_dir {
        add(
            &mut buf,
            "mise_dir",
            keyed_dir(mise_dir).to_string_lossy().as_bytes(),
        );
    }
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
        jdx_err::bail!("cache_inputs matched no files");
    }
    if files.is_empty() {
        // A step without file filters also runs when nothing is selected. That
        // key would hold no contents, so any later state would count as passed.
        jdx_err::bail!("no files to key the result on");
    }
    files.sort();
    files.dedup();
    for file in &files {
        add_file(&mut buf, file)?;
    }
    Ok(xx::hash::sha256(&buf))
}

/// Whether a check with this key already passed. A hit refreshes the entry's
/// age so a check that keeps being skipped is not pruned.
pub fn hit(key: &str) -> bool {
    if !*env::HK_CACHE {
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
    if !*env::HK_CACHE {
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
            repository: None,
            dir: Path::new("/repo"),
            mise_dir: None,
            env: &[],
            clean_git_env: false,
            shell: None,
            stdin: None,
            files,
            cache_inputs: None,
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

    #[test]
    fn repository_scope_keys_directories_relative_to_the_worktree() {
        let tmp = tempfile::tempdir().unwrap();
        let mkdir = |path: &str| {
            let dir = tmp.path().join(path);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        };
        let (git, other_git) = (mkdir("git"), mkdir("other-git"));
        let (a, b) = (mkdir("a"), mkdir("b"));
        for dir in ["a/pkg", "b/pkg", "b/lib", "outside"] {
            mkdir(dir);
        }
        let file = tmp.path().join("f.txt");
        std::fs::write(&file, "one").unwrap();
        let files = [file];
        let key_in = |common_dir: &Path, root: &Path, dir: PathBuf, mise_dir: Option<&Path>| {
            let repository = Repository::new(common_dir, root).unwrap();
            key(&Inputs {
                repository: Some(&repository),
                dir: &dir,
                mise_dir,
                ..inputs("lint", &files)
            })
            .unwrap()
        };
        let in_a = key_in(&git, &a, a.join("pkg"), None);
        assert_eq!(in_a, key_in(&git, &b, b.join("pkg"), None));
        assert_ne!(in_a, key_in(&git, &b, b.join("lib"), None));
        assert_ne!(in_a, key_in(&other_git, &b, b.join("pkg"), None));

        let mise_a = key_in(&git, &a, a.clone(), Some(&a.join("pkg")));
        assert_eq!(mise_a, key_in(&git, &b, b.clone(), Some(&b.join("pkg"))));
        assert_ne!(mise_a, key_in(&git, &b, b.clone(), Some(&b.join("lib"))));

        // Outside the worktree, the directory itself is the identity.
        let repository = Repository::new(&git, &a).unwrap();
        assert_eq!(
            repository.relative(&a.join("../outside")),
            tmp.path().join("outside").canonicalize().unwrap()
        );
    }

    #[test]
    fn a_check_with_no_files_is_not_cached() {
        assert!(key(&inputs("lint", &[])).is_none());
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
