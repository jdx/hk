//! What the wrappers for a secret scanner's `scan = "commits"` mode share; the
//! range is also used by `no-fixup-commits`. They
//! resolve the range with git, so that a ref that names no commit is handled
//! alike for every scanner. Some scanners also exit 0 when they could not read
//! the commits they were given, so the wrappers watch for their error.

use crate::Result;
use crate::git::{is_zero_sha, resolve_commit};
use crate::step::argv_std_command;
use std::io::{self, BufRead, BufReader, Write};
use std::process::Stdio;

/// The commits to scan, as commit ids
pub struct CommitRange {
    /// Start of the range. `None` scans all of the history of `to`.
    pub from: Option<String>,
    /// End of the range
    pub to: String,
}

impl CommitRange {
    /// `None` if there is nothing to scan: an all-zero `to_ref` is a deleted
    /// remote branch. Fails if `to_ref` names no commit.
    pub fn resolve(from_ref: &str, to_ref: &str) -> Result<Option<Self>> {
        // Only a full id means a deleted branch: `0` can be a branch name.
        if matches!(to_ref.len(), 40 | 64) && is_zero_sha(to_ref) {
            return Ok(None);
        }
        let Some(to) = resolve_commit(to_ref)? else {
            jdx_err::bail!("--to-ref '{to_ref}' names no commit");
        };
        let from = resolve_commit(from_ref)?;
        // As when hk selects files: a first push has no base to start from.
        if from.is_none() {
            eprintln!(
                "--from-ref '{from_ref}' names no commit, scanning all history of '{to_ref}'"
            );
        }
        Ok(Some(Self { from, to }))
    }
}

/// Run a scanner, passing its output through. Exits with its exit code if that
/// is not 0, or 127 if it is not installed, and fails if its stderr contains
/// `read_error`, which is for scanners that exit 0 when they could not read.
pub fn run_scanner(argv: &[String], stdin: Stdio, read_error: Option<&str>) -> Result<()> {
    let program = argv.first().expect("command is required");
    let cwd = std::env::current_dir()?;
    let spawned = argv_std_command(argv, &cwd)
        .and_then(|mut command| Ok(command.stdin(stdin).stderr(Stdio::piped()).spawn()?));
    let mut child = match spawned {
        Ok(child) => child,
        // Fail as a shell would, so hk suggests how to install the tool.
        Err(err)
            if err
                .downcast_ref::<io::Error>()
                .is_some_and(|err| err.kind() == io::ErrorKind::NotFound) =>
        {
            eprintln!("{program}: command not found; is it installed and on PATH?");
            std::process::exit(127);
        }
        Err(err) => return Err(jdx_err::err!("{program}: {err}")),
    };

    let mut stderr = BufReader::new(child.stderr.take().expect("stderr is piped"));
    let mut unread = false;
    let mut line = Vec::new();
    while stderr.read_until(b'\n', &mut line)? > 0 {
        unread |= read_error.is_some_and(|error| {
            line.windows(error.len())
                .any(|window| window == error.as_bytes())
        });
        let _ = io::stderr().write_all(&line);
        line.clear();
    }

    let status = child.wait()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    if unread {
        jdx_err::bail!("{program} could not read the commits, so they were not scanned");
    }
    Ok(())
}
