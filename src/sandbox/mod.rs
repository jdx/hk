//! Experimental OS enforcement of a command's declared `read` effect.
//!
//! With `--sandbox` (or `HK_SANDBOX=1`), every step command declared
//! `effect = "read"` runs under an OS sandbox that refuses writes anywhere
//! but a private temp directory and the step's `sandbox_writable` paths, and
//! refuses network access unless the step sets `sandbox_network`. Commands
//! declared `write` or `destructive`, and commands with no declared effect,
//! run as before.
//!
//! - Linux: Landlock plus a seccomp filter, applied by `hk __sandbox-exec`, a
//!   hidden mode in which hk restricts itself and then executes the command.
//!   ensembler, which spawns step commands, has no pre-exec hook, so hk
//!   starts itself as the launcher instead.
//! - macOS: a Seatbelt profile applied with `/usr/bin/sandbox-exec`.
//! - Elsewhere the sandbox is unavailable and hk refuses to run.
//!
//! See `docs/security.md` for exactly what is and is not enforced.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::Result;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

/// The hidden subcommand that applies the Linux sandbox and executes a command.
pub(crate) const LAUNCHER_ARG: &str = "__sandbox-exec";

/// Run the launcher if hk was started as one. Returns only when it was not.
pub(crate) fn maybe_exec_launcher() {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_none_or(|arg| arg != LAUNCHER_ARG) {
        return;
    }
    #[cfg(target_os = "linux")]
    linux::exec_main(&args.collect::<Vec<_>>());
    #[cfg(not(target_os = "linux"))]
    {
        drop(args);
        eprintln!("hk: sandbox: {LAUNCHER_ARG} is only used on Linux");
        std::process::exit(126);
    }
}

/// Whether this system can enforce the sandbox: a description of the
/// mechanism, or why it cannot.
pub(crate) fn support() -> std::result::Result<String, String> {
    #[cfg(target_os = "linux")]
    return linux::support();
    #[cfg(target_os = "macos")]
    return macos::support();
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    return Err(format!(
        "the sandbox supports Linux and macOS, not {}",
        std::env::consts::OS
    ));
}

/// Fail before any step starts when the sandbox was requested and this
/// system cannot enforce it.
pub(crate) fn preflight() -> Result<()> {
    // TMPDIR first: the Linux probe creates hk's cache directory, which could
    // otherwise create a missing TMPDIR above it.
    match check_temp_root().and_then(|()| support()) {
        Ok(mechanism) => {
            debug!("sandbox: enforcing read effects with {mechanism}");
            Ok(())
        }
        Err(reason) => Err(jdx_err::err!(
            "--sandbox: cannot enforce read-only commands on this system: {reason}\n\
             hk refused to run any step. To run them unsandboxed, drop --sandbox, unset HK_SANDBOX, \
             and unset hk.sandbox (git config --unset hk.sandbox, with --global or --system where it is set)."
        )),
    }
}

/// Each sandboxed command gets a temp directory under `TMPDIR`, so check now
/// that one can be made there, outside the work tree, rather than fail at the
/// first read command after stashing. Nothing is created if it is missing.
fn check_temp_root() -> std::result::Result<(), String> {
    let temp = std::env::temp_dir();
    let temp = temp.canonicalize().map_err(|err| {
        format!(
            "the temp directory {} (TMPDIR) is unusable: {err}",
            temp.display()
        )
    })?;
    // The work tree root, not just the current directory: run from a
    // subdirectory, hk moves to the root before the first step.
    let protected: Vec<PathBuf> = [
        std::env::current_dir().ok(),
        Some(crate::git_util::find_work_tree_root()),
    ]
    .into_iter()
    .flatten()
    .filter_map(|path| path.canonicalize().ok())
    .chain(git_dirs())
    .collect();
    check_protected(&temp, &protected)?;
    tempfile::Builder::new()
        .prefix("hk-sandbox-")
        .tempdir_in(&temp)
        .map(drop)
        .map_err(|err| {
            format!(
                "cannot create a temp directory in {} (TMPDIR): {err}",
                temp.display()
            )
        })
}

/// The repository's git directory and, for a linked worktree, its common
/// directory, canonical. They hold hooks and config, and may be outside the
/// work tree (`git worktree`, `--separate-git-dir`, `GIT_DIR`).
fn git_dirs() -> Vec<PathBuf> {
    let Some(git_dir) = crate::git_util::find_git_path()
        .and_then(|path| crate::git_util::resolve_git_dir(&path))
        .ok()
    else {
        return Vec::new();
    };
    let common = crate::git_util::resolve_common_git_dir(&git_dir).ok();
    std::iter::once(git_dir)
        .chain(common)
        .chain(std::env::var_os("GIT_COMMON_DIR").map(PathBuf::from))
        .filter_map(|path| path.canonicalize().ok())
        .collect()
}

/// Directories every sandboxed command may write to besides its own temp
/// directory and `sandbox_writable`: `/dev/shm` on Linux.
fn always_writable() -> Vec<PathBuf> {
    #[cfg(target_os = "linux")]
    {
        let shm = Path::new(linux::SHM);
        vec![shm.canonicalize().unwrap_or_else(|_| shm.to_path_buf())]
    }
    #[cfg(not(target_os = "linux"))]
    {
        Vec::new()
    }
}

/// Refuses a layout where a sandboxed command could write to one of the
/// canonical `protected` directories: a `temp` root inside one, or one inside a
/// directory the sandbox always allows.
fn check_protected(temp: &Path, protected: &[PathBuf]) -> std::result::Result<(), String> {
    if let Some(root) = protected.iter().find(|root| temp.starts_with(root)) {
        return Err(format!(
            "the temp directory {} is inside the work tree or git directory {}, so a \
             sandboxed command could write to it; set TMPDIR to a directory outside it",
            temp.display(),
            root.display()
        ));
    }
    for dir in always_writable() {
        if let Some(root) = protected.iter().find(|root| root.starts_with(&dir)) {
            return Err(format!(
                "the work tree or git directory {} is inside {}, which every sandboxed \
                 command can write to; move the repository out of it",
                root.display(),
                dir.display()
            ));
        }
    }
    Ok(())
}

/// The sandbox one command runs in. Dropping it removes its temp directory.
pub(crate) struct CommandSandbox {
    tmp: Option<tempfile::TempDir>,
    /// The temp directory's path: the canonical temp root and the name
    /// `mkdir` created, fixed when it was created. It is never resolved
    /// again: a command that can write to the temp root may since have
    /// replaced it with a symlink, and the sandbox must name the directory hk
    /// created, not wherever a symlink now leads.
    tmp_path: PathBuf,
    /// The temp directory, opened when it was created, for cleanup.
    #[cfg(unix)]
    tmp_fd: Option<std::os::fd::OwnedFd>,
    writable: Vec<PathBuf>,
    // Read only by the Linux and macOS launchers.
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(dead_code))]
    network: bool,
}

impl CommandSandbox {
    /// A sandbox for a command run from `cwd`, which may also write to
    /// `writable` (relative to `cwd`, absolute, or `~/`-prefixed).
    ///
    /// A writable path that does not exist is created as a directory. A path
    /// that is one of the `protected` directories (the work tree) or one of
    /// their parents is refused: it would make the whole work tree writable.
    /// So is a parent of the git directory; naming the git directory itself,
    /// or a path inside it, is an explicit choice and is allowed. A `TMPDIR`
    /// inside any of them, where the command's temp directory would be, is
    /// refused.
    pub(crate) fn new(
        cwd: &Path,
        protected: &[&Path],
        writable: &[String],
        network: bool,
    ) -> Result<Self> {
        Self::new_in(&std::env::temp_dir(), cwd, protected, writable, network)
    }

    /// `new` with the temp directory under `temp_root` rather than `TMPDIR`.
    fn new_in(
        temp_root: &Path,
        cwd: &Path,
        protected: &[&Path],
        writable: &[String],
        network: bool,
    ) -> Result<Self> {
        let cwd = cwd.canonicalize()?;
        let roots = protected
            .iter()
            .map(|path| path.canonicalize())
            .collect::<std::io::Result<Vec<_>>>()?;
        let git = git_dirs();
        let temp_root = temp_root.canonicalize().map_err(|err| {
            jdx_err::err!(
                "the temp directory {} (TMPDIR) is unusable: {err}",
                temp_root.display()
            )
        })?;
        let all: Vec<PathBuf> = roots.iter().chain(&git).cloned().collect();
        check_protected(&temp_root, &all).map_err(|err| jdx_err::err!(err))?;
        let mut builder = tempfile::Builder::new();
        builder.prefix("hk-sandbox-");
        // Private from the start: other users must not read a tool's scratch files.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(std::fs::Permissions::from_mode(0o700));
        }
        let tmp = builder.tempdir_in(&temp_root)?;
        // Opened before the command runs, so cleanup reaches this directory
        // even if a command that may write to its parent (a
        // `sandbox_writable` entry covering `TMPDIR`) renames it or leaves a
        // symlink in its place.
        #[cfg(unix)]
        let tmp_fd = {
            use std::os::unix::ffi::OsStrExt;
            let path = std::ffi::CString::new(tmp.path().as_os_str().as_bytes())?;
            open_dir_at(libc::AT_FDCWD, &path).ok_or_else(std::io::Error::last_os_error)?
        };
        // The temp root could have been swapped for a symlink since it was
        // resolved, putting the new directory somewhere else.
        let tmp_path = temp_root.join(tmp.path().file_name().expect("a temp directory has a name"));
        if tmp.path().canonicalize()? != tmp_path {
            jdx_err::bail!(
                "the temp directory {} moved while hk created a directory in it",
                temp_root.display()
            );
        }
        let refuse = |entry: &str, path: &Path| -> Result<()> {
            let contained = roots
                .iter()
                .find(|root| root.starts_with(path))
                // A parent of a git directory, unless it is one itself (a
                // linked worktree's common directory contains its own).
                .or_else(|| {
                    git.iter()
                        .find(|dir| dir.starts_with(path) && !git.iter().any(|d| d == path))
                });
            if let Some(root) = contained {
                jdx_err::bail!(
                    "sandbox_writable entry {entry:?} ({}) contains the work tree or git \
                     directory {}; list the directories inside it the command writes to",
                    path.display(),
                    root.display()
                );
            }
            Ok(())
        };
        let mut paths = Vec::with_capacity(writable.len());
        for entry in writable {
            // Checked before anything is created, so a refused entry leaves
            // no directories behind.
            let path = resolve_missing(&resolve(&cwd, entry))
                .map_err(|err| jdx_err::err!("sandbox_writable entry {entry:?}: {err}"))?;
            refuse(entry, &path)?;
            if !path.exists() {
                std::fs::create_dir_all(&path)?;
            }
            let path = path.canonicalize()?;
            refuse(entry, &path)?;
            paths.push(path);
        }
        Ok(Self {
            tmp: Some(tmp),
            tmp_path,
            #[cfg(unix)]
            tmp_fd: Some(tmp_fd),
            writable: paths,
            network,
        })
    }

    /// The temp directory the command gets as `TMPDIR`. It is resolved
    /// (`/private/var/...` on macOS), as Seatbelt matches resolved paths.
    fn tmp(&self) -> PathBuf {
        self.tmp_path.clone()
    }

    /// The program and arguments that run `program` with `args` inside this
    /// sandbox.
    #[allow(unused_variables)]
    pub(crate) fn wrap(
        &self,
        program: OsString,
        args: Vec<OsString>,
    ) -> Result<(OsString, Vec<OsString>)> {
        #[cfg(target_os = "linux")]
        {
            let hk = std::env::current_exe()?;
            let mut argv: Vec<OsString> = vec![LAUNCHER_ARG.into()];
            for path in std::iter::once(self.tmp()).chain(self.writable.iter().cloned()) {
                argv.push("--write".into());
                argv.push(path.into_os_string());
            }
            if self.network {
                argv.push("--network".into());
            }
            argv.push("--".into());
            argv.push(program);
            argv.extend(args);
            Ok((hk.into_os_string(), argv))
        }
        #[cfg(target_os = "macos")]
        {
            let argv = macos::argv(&self.tmp(), &self.writable, self.network, &program, &args);
            Ok((macos::SANDBOX_EXEC.into(), argv))
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        Err(jdx_err::err!(support().unwrap_err()))
    }

    /// Environment the sandboxed command gets: its own temp directory, and no
    /// optional git locks (`git status` would otherwise try to refresh the
    /// index, which is outside the sandbox).
    pub(crate) fn env(&self) -> Vec<(&'static str, OsString)> {
        let tmp = self.tmp().into_os_string();
        vec![
            ("TMPDIR", tmp.clone()),
            ("TMP", tmp.clone()),
            ("TEMP", tmp),
            ("GIT_OPTIONAL_LOCKS", "0".into()),
        ]
    }
}

fn resolve(root: &Path, entry: &str) -> PathBuf {
    if let Some(rest) = entry.strip_prefix("~/") {
        return crate::env::HOME_DIR.join(rest);
    }
    let path = Path::new(entry);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// `path` with its longest existing ancestor resolved and the missing
/// components after it appended, without creating anything. A missing
/// component that is not a plain name (`..`) is an error: where it leads is
/// only known once the directories before it exist.
fn resolve_missing(path: &Path) -> std::io::Result<PathBuf> {
    let mut existing = path.to_path_buf();
    let mut missing = Vec::new();
    while !existing.exists() {
        match existing.components().next_back() {
            Some(std::path::Component::Normal(name)) => missing.push(name.to_owned()),
            _ => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "it has `..` after a directory that does not exist",
                ));
            }
        }
        existing.pop();
    }
    let mut path = existing.canonicalize()?;
    path.extend(missing.iter().rev());
    Ok(path)
}

impl Drop for CommandSandbox {
    /// Removes the temp directory, and says so if a command left something
    /// there that could not be removed.
    fn drop(&mut self) {
        let Some(tmp) = self.tmp.take() else {
            return;
        };
        let path = tmp.path().to_path_buf();
        if tmp.close().is_ok() {
            return;
        }
        // A command may have left a directory without write or search
        // permission; restore them and try again.
        #[cfg(unix)]
        if let Some(fd) = self.tmp_fd.take() {
            make_removable(&fd);
        }
        if let Err(err) = std::fs::remove_dir_all(&path)
            && path.exists()
        {
            log::warn!(
                "could not remove the sandbox temp directory {}: {err}",
                path.display()
            );
        }
    }
}

/// Gives the owner full access to `dir`, hk's temp directory for one command
/// opened when it was created, and each directory below it.
///
/// A process the command left running can still change what is in `dir`, and
/// may be able to rename `dir` itself, so nothing is reached by path: `dir` is
/// the descriptor hk opened before the command ran, and each directory below
/// it is opened relative to its parent's descriptor with
/// `O_NOFOLLOW | O_DIRECTORY` and changed through its own descriptor. A
/// directory swapped for a symlink is skipped, never followed.
#[cfg(unix)]
fn make_removable(dir: &std::os::fd::OwnedFd) {
    use std::os::fd::AsRawFd;
    // SAFETY: `dir` is an open directory descriptor.
    unsafe { libc::fchmod(dir.as_raw_fd(), 0o700) };
    make_children_removable(dir, 0);
}

/// Opens the directory `name` relative to `parent` without following a
/// symlink, or `None` if it is not a directory or cannot be opened.
#[cfg(unix)]
fn open_dir_at(parent: std::os::fd::RawFd, name: &std::ffi::CStr) -> Option<std::os::fd::OwnedFd> {
    use std::os::fd::FromRawFd;
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: `name` is a valid C string and `parent` a directory descriptor
    // or AT_FDCWD; a descriptor `openat` returns is owned by no one else.
    let fd = unsafe { libc::openat(parent, name.as_ptr(), flags) };
    (fd >= 0).then(|| unsafe { std::os::fd::OwnedFd::from_raw_fd(fd) })
}

/// The entry names in the directory open as `dir`, other than `.` and `..`.
#[cfg(unix)]
fn dir_entries(dir: &std::os::fd::OwnedFd) -> Vec<std::ffi::CString> {
    use std::os::fd::AsRawFd;
    let mut names = Vec::new();
    // SAFETY: `fdopendir` takes ownership of the duplicate, which `closedir`
    // closes; each entry's name is a C string valid until the next `readdir`.
    unsafe {
        let dup = libc::dup(dir.as_raw_fd());
        if dup < 0 {
            return names;
        }
        let stream = libc::fdopendir(dup);
        if stream.is_null() {
            libc::close(dup);
            return names;
        }
        loop {
            let entry = libc::readdir(stream);
            if entry.is_null() {
                break;
            }
            let name = std::ffi::CStr::from_ptr((*entry).d_name.as_ptr());
            if name != c"." && name != c".." {
                names.push(name.to_owned());
            }
        }
        libc::closedir(stream);
    }
    names
}

/// Gives the owner full access to each directory below the one open as
/// `dir`, through descriptors only.
#[cfg(unix)]
fn make_children_removable(dir: &std::os::fd::OwnedFd, depth: usize) {
    use std::os::fd::AsRawFd;
    // Deeper than any tool's scratch files; the removal that follows reports
    // what is left.
    if depth >= 256 {
        return;
    }
    for name in dir_entries(dir) {
        let child = match open_dir_at(dir.as_raw_fd(), &name) {
            Some(child) => child,
            // A directory without read permission cannot be opened. Change
            // its mode by name without following a symlink, then open it.
            None if std::io::Error::last_os_error().raw_os_error() == Some(libc::EACCES) => {
                // SAFETY: `name` is a valid C string and `dir` an open directory.
                unsafe {
                    libc::fchmodat(
                        dir.as_raw_fd(),
                        name.as_ptr(),
                        0o700,
                        libc::AT_SYMLINK_NOFOLLOW,
                    )
                };
                match open_dir_at(dir.as_raw_fd(), &name) {
                    Some(child) => child,
                    None => continue,
                }
            }
            // Not a directory, or a symlink.
            None => continue,
        };
        // SAFETY: `child` is an open directory descriptor.
        unsafe { libc::fchmod(child.as_raw_fd(), 0o700) };
        make_children_removable(&child, depth + 1);
    }
}

/// Whether a sandboxed command failed because its program was not found.
/// hk's Linux launcher exits 127 with "not found", as a shell does, which
/// the caller already recognizes; macOS's `sandbox-exec` exits 71 (EX_OSERR).
pub(crate) fn program_not_found(code: Option<i32>, output: &str) -> bool {
    code == Some(71)
        && output.contains("sandbox-exec: execvp() of")
        && output.contains("No such file or directory")
}

/// Words in a failed command's output that suggest the sandbox refused
/// something. hk cannot see the denial itself, so the hint says "may".
pub(crate) fn looks_denied(output: &str) -> bool {
    const SIGNS: &[&str] = &[
        "Permission denied",
        "Operation not permitted",
        "permission denied",
        "operation not permitted",
        "EACCES",
        "EPERM",
        "Read-only file system",
    ];
    SIGNS.iter().any(|sign| output.contains(sign))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_writable_path_that_contains_the_work_tree() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        std::fs::create_dir_all(&root).unwrap();
        for entry in [".", "..", root.to_str().unwrap()] {
            let err = CommandSandbox::new(&root, &[&root], &[entry.to_string()], false)
                .err()
                .unwrap_or_else(|| panic!("{entry} was accepted"));
            assert!(err.to_string().contains("contains the work tree"), "{err}");
        }
    }

    #[test]
    fn creates_a_missing_writable_directory() {
        let dir = tempfile::tempdir().unwrap();
        let sandbox = CommandSandbox::new(
            dir.path(),
            &[dir.path()],
            &[".cache/tool".to_string()],
            false,
        )
        .unwrap();
        assert!(dir.path().join(".cache/tool").is_dir());
        assert_eq!(
            sandbox.writable,
            vec![dir.path().join(".cache/tool").canonicalize().unwrap()]
        );
    }

    #[test]
    fn refuses_before_creating_anything() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("repo");
        std::fs::create_dir_all(&root).unwrap();
        // `scratch` is missing, so `scratch/../..` would create it before
        // reaching the repository's parent.
        let err = CommandSandbox::new(&root, &[&root], &["scratch/../..".to_string()], false)
            .err()
            .expect("scratch/../.. was accepted");
        // Windows resolves `..` before `scratch` exists, so it sees the
        // repository's parent and refuses that instead.
        let err = err.to_string();
        assert!(
            err.contains("does not exist") || err.contains("contains the work tree"),
            "{err}"
        );
        assert!(!root.join("scratch").exists());
        // An entry inside the work tree is still created.
        assert!(CommandSandbox::new(&root, &[&root], &[".cache/tool".to_string()], false).is_ok());
        assert!(root.join(".cache/tool").is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn the_temp_directory_is_private_and_removed() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let sandbox = CommandSandbox::new(dir.path(), &[dir.path()], &[], false).unwrap();
        let tmp = sandbox.tmp();
        let mode = std::fs::metadata(&tmp).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        // A directory a command left without permissions is removed too.
        let locked = tmp.join("locked");
        std::fs::create_dir_all(locked.join("inner")).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        drop(sandbox);
        assert!(!tmp.exists());
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_does_not_follow_a_symlink_out_of_the_temp_directory() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let outside = dir.path().join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o755)).unwrap();
        let sandbox = CommandSandbox::new(dir.path(), &[dir.path()], &[], false).unwrap();
        let tmp = sandbox.tmp();
        // A directory without permissions forces the fallback that changes
        // modes; the symlinks beside and below it lead outside.
        let locked = tmp.join("locked");
        std::fs::create_dir_all(locked.join("inner")).unwrap();
        std::os::unix::fs::symlink(&outside, tmp.join("link")).unwrap();
        std::os::unix::fs::symlink(&outside, locked.join("link")).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        drop(sandbox);
        assert!(!tmp.exists());
        let mode = std::fs::metadata(&outside).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_follows_the_temp_directory_it_opened_not_its_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let (tmp, moved, outside) = (
            dir.path().join("tmp"),
            dir.path().join("moved"),
            dir.path().join("outside"),
        );
        std::fs::create_dir(&tmp).unwrap();
        std::fs::create_dir(&outside).unwrap();
        std::fs::set_permissions(&outside, std::fs::Permissions::from_mode(0o755)).unwrap();
        let path = std::ffi::CString::new(tmp.to_str().unwrap()).unwrap();
        let fd = open_dir_at(libc::AT_FDCWD, &path).unwrap();
        // A command that can write to the temp directory's parent renames it,
        // leaves a symlink to somewhere else under its name, and locks it.
        std::fs::rename(&tmp, &moved).unwrap();
        std::os::unix::fs::symlink(&outside, &tmp).unwrap();
        std::fs::set_permissions(&moved, std::fs::Permissions::from_mode(0o000)).unwrap();
        make_removable(&fd);
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&outside), 0o755);
        assert_eq!(mode(&moved), 0o700);
    }

    #[cfg(unix)]
    #[test]
    fn a_temp_directory_swapped_for_a_symlink_never_names_its_target() {
        let dir = tempfile::tempdir().unwrap();
        let (repo, temp_root) = (dir.path().join("repo"), dir.path().join("tmp"));
        std::fs::create_dir(&repo).unwrap();
        std::fs::create_dir(&temp_root).unwrap();
        let sandbox = CommandSandbox::new_in(&temp_root, &repo, &[&repo], &[], false).unwrap();
        let tmp = sandbox.tmp();
        // A process that can write to the temp root (one left by a command
        // whose `sandbox_writable` covers it, or any command when it is
        // /dev/shm) swaps the directory for a symlink to the work tree.
        std::fs::rename(&tmp, dir.path().join("moved")).unwrap();
        std::os::unix::fs::symlink(&repo, &tmp).unwrap();
        let repo = repo.canonicalize().unwrap();
        let names_repo = |arg: &OsString| arg.to_string_lossy().contains(repo.to_str().unwrap());
        let (_, args) = sandbox.wrap("true".into(), vec![]).unwrap();
        assert!(!args.iter().any(names_repo), "{args:?}");
        let env = sandbox.env();
        assert!(!env.iter().any(|(_, value)| names_repo(value)), "{env:?}");
        assert!(
            env.iter()
                .any(|(key, value)| *key == "TMPDIR" && Path::new(value) == tmp)
        );
        drop(sandbox);
        assert!(repo.is_dir());
    }

    #[test]
    fn protects_every_given_root() {
        // `hk test` runs in a fixture directory but protects the repository too.
        let dir = tempfile::tempdir().unwrap();
        let (fixture, repo) = (dir.path().join("fixture"), dir.path().join("repo"));
        std::fs::create_dir_all(&fixture).unwrap();
        std::fs::create_dir_all(&repo).unwrap();
        let repo_entry = repo.to_str().unwrap().to_string();
        let entries = std::slice::from_ref(&repo_entry);
        assert!(CommandSandbox::new(&fixture, &[&fixture], entries, false).is_ok());
        let err = CommandSandbox::new(&fixture, &[&fixture, &repo], &[repo_entry], false)
            .err()
            .expect("the repository was accepted");
        assert!(err.to_string().contains("contains the work tree"), "{err}");
    }

    #[test]
    fn recognizes_sandbox_exec_not_finding_the_program() {
        let output = "sandbox-exec: execvp() of 'ruff' failed: No such file or directory";
        assert!(program_not_found(Some(71), output));
        assert!(!program_not_found(Some(1), output));
        assert!(!program_not_found(Some(71), "ruff: error"));
    }

    #[test]
    fn recognizes_denials() {
        assert!(looks_denied("touch: cannot touch 'a': Permission denied"));
        assert!(looks_denied("Error: EACCES: permission denied, open 'x'"));
        assert!(!looks_denied("1 file would be reformatted"));
    }
}
