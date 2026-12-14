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
    match support() {
        Ok(mechanism) => {
            debug!("sandbox: enforcing read effects with {mechanism}");
            Ok(())
        }
        Err(reason) => Err(eyre::eyre!(
            "--sandbox: cannot enforce read-only commands on this system: {reason}\n\
             hk refused to run any step. Run without --sandbox (or HK_SANDBOX) to run them unsandboxed."
        )),
    }
}

/// The sandbox one command runs in. Dropping it removes its temp directory.
pub(crate) struct CommandSandbox {
    tmp: tempfile::TempDir,
    writable: Vec<PathBuf>,
    network: bool,
}

impl CommandSandbox {
    /// A sandbox for a command run from the work tree `root`, which may also
    /// write to `writable` (relative to `root`, absolute, or `~/`-prefixed).
    ///
    /// A writable path that does not exist is created as a directory. A path
    /// that is `root` or one of its parents is refused: it would make the
    /// whole work tree writable.
    pub(crate) fn new(root: &Path, writable: &[String], network: bool) -> Result<Self> {
        let tmp = tempfile::Builder::new().prefix("hk-sandbox-").tempdir()?;
        let root = root.canonicalize()?;
        let mut paths = Vec::with_capacity(writable.len());
        for entry in writable {
            let path = resolve(&root, entry);
            if !path.exists() {
                std::fs::create_dir_all(&path)?;
            }
            let path = path.canonicalize()?;
            if root.starts_with(&path) {
                eyre::bail!(
                    "sandbox_writable entry {entry:?} ({}) contains the work tree {}; \
                     list the directories inside it the command writes to",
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
            let err = CommandSandbox::new(&root, &[entry.to_string()], false)
                .err()
                .unwrap_or_else(|| panic!("{entry} was accepted"));
            assert!(err.to_string().contains("contains the work tree"), "{err}");
        }
    }

    #[test]
    fn creates_a_missing_writable_directory() {
        let dir = tempfile::tempdir().unwrap();
        let sandbox = CommandSandbox::new(dir.path(), &[".cache/tool".to_string()], false).unwrap();
        assert!(dir.path().join(".cache/tool").is_dir());
        assert_eq!(
            sandbox.writable,
            vec![dir.path().join(".cache/tool").canonicalize().unwrap()]
        );
    }

    #[test]
    fn recognizes_denials() {
        assert!(looks_denied("touch: cannot touch 'a': Permission denied"));
        assert!(looks_denied("Error: EACCES: permission denied, open 'x'"));
        assert!(!looks_denied("1 file would be reformatted"));
    }
}
