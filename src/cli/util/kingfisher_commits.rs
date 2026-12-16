use crate::Result;
use crate::git::{is_zero_sha, resolve_commit};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// What kingfisher logs when it cannot read the repository or a ref. It exits 0
/// all the same.
const ENUMERATION_ERROR: &[u8] = b"Error enumerating input";

/// Run kingfisher on the commits in a ref range, for its `scan = "commits"` mode
///
/// Resolves both refs to commit ids with git, so kingfisher can also scan
/// repositories whose refs it cannot read, then runs COMMAND with
/// `--since-commit` and `--branch` added. If `--from-ref` names no commit, all
/// of the history of `--to-ref` is scanned. An all-zero `--to-ref`, a deleted
/// remote branch, has nothing to scan.
///
/// A COMMAND that fails keeps its exit code, and one that is not installed exits
/// 127. Otherwise the exit code is 1 if `--to-ref` names no commit, or if
/// COMMAND succeeded but kingfisher reported that it could not read the commits.
///
/// Example: `hk util kingfisher-commits --from-ref main --to-ref HEAD -- kingfisher scan .`
#[derive(Debug, usage_rs::Args)]
pub struct KingfisherCommits {
    /// Start of the range; its commits and their ancestors are not scanned
    #[usage(long, value_name = "REF")]
    pub from_ref: String,

    /// End of the range
    #[usage(long, value_name = "REF")]
    pub to_ref: String,

    /// The `kingfisher scan` command, without `--since-commit` or `--branch`
    #[usage(arg, required, double_dash = "required")]
    pub command: Vec<String>,
}

impl KingfisherCommits {
    pub async fn run(&self) -> Result<()> {
        // Only a full id means a deleted branch: `0` can be a branch name.
        if matches!(self.to_ref.len(), 40 | 64) && is_zero_sha(&self.to_ref) {
            return Ok(());
        }
        let Some(to) = resolve_commit(&self.to_ref)? else {
            eyre::bail!("--to-ref '{}' names no commit", self.to_ref);
        };
        let (program, args) = self.command.split_first().expect("command is required");
        let mut command = Command::new(program);
        command.args(args);
        match resolve_commit(&self.from_ref)? {
            Some(from) => {
                command.arg("--since-commit").arg(from);
            }
            // As when hk selects files: a first push has no base to start from.
            None => eprintln!(
                "--from-ref '{}' names no commit, scanning all history of '{}'",
                self.from_ref, self.to_ref
            ),
        }
        let spawned = command
            .arg("--branch")
            .arg(to)
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            // Fail as a shell would, so hk suggests how to install the tool.
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                eprintln!("{program}: command not found; is it installed and on PATH?");
                std::process::exit(127);
            }
            Err(err) => return Err(eyre::eyre!("{program}: {err}")),
        };

        let mut stderr = BufReader::new(child.stderr.take().expect("stderr is piped"));
        let mut unread = false;
        let mut line = Vec::new();
        while stderr.read_until(b'\n', &mut line)? > 0 {
            unread |= line
                .windows(ENUMERATION_ERROR.len())
                .any(|window| window == ENUMERATION_ERROR);
            let _ = io::stderr().write_all(&line);
            line.clear();
        }

        let status = child.wait()?;
        if !status.success() {
            std::process::exit(status.code().unwrap_or(1));
        }
        if unread {
            eyre::bail!("{program} could not read the commits, so they were not scanned");
        }
        Ok(())
    }
}
