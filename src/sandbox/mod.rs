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
        Err(reason) => Err(eyre::eyre!(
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
    tmp: tempfile::TempDir,
    writable: Vec<PathBuf>,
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
        let cwd = cwd.canonicalize()?;
        let roots = protected
            .iter()
            .map(|path| path.canonicalize())
            .collect::<std::io::Result<Vec<_>>>()?;
        let git = git_dirs();
        let temp_root = std::env::temp_dir();
        let temp_root = temp_root.canonicalize().unwrap_or(temp_root);
        let all: Vec<PathBuf> = roots.iter().chain(&git).cloned().collect();
        check_protected(&temp_root, &all).map_err(|err| eyre::eyre!(err))?;
        let tmp = tempfile::Builder::new().prefix("hk-sandbox-").tempdir()?;
        let mut paths = Vec::with_capacity(writable.len());
        for entry in writable {
            let path = resolve(&cwd, entry);
            if !path.exists() {
                std::fs::create_dir_all(&path)?;
            }
            let path = path.canonicalize()?;
            let contained = roots
                .iter()
                .find(|root| root.starts_with(&path))
                // A parent of a git directory, unless it is one itself (a
                // linked worktree's common directory contains its own).
                .or_else(|| {
                    git.iter()
                        .find(|dir| dir.starts_with(&path) && !git.contains(&path))
                });
            if let Some(root) = contained {
                eyre::bail!(
                    "sandbox_writable entry {entry:?} ({}) contains the work tree or git \
                     directory {}; list the directories inside it the command writes to",
                    path.display(),
                    root.display()
                );
            }
            paths.push(path);
        }
        Ok(Self {
            tmp,
            writable: paths,
            network,
        })
    }

    /// The temp directory the command gets as `TMPDIR`.
    fn tmp(&self) -> PathBuf {
        // macOS's Seatbelt matches resolved paths (`/private/var/...`).
        self.tmp
            .path()
            .canonicalize()
            .unwrap_or_else(|_| self.tmp.path().to_path_buf())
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
        Err(eyre::eyre!(support().unwrap_err()))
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
