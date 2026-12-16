use super::commit_scan::{CommitRange, run_scanner};
use crate::Result;
use std::process::Command;

/// What kingfisher logs when it cannot read the repository or a ref. It exits 0
/// all the same.
const ENUMERATION_ERROR: &str = "Error enumerating input";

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
        let Some(CommitRange { from, to }) = CommitRange::resolve(&self.from_ref, &self.to_ref)?
        else {
            return Ok(());
        };
        let (program, args) = self.command.split_first().expect("command is required");
        let mut command = Command::new(program);
        command.args(args);
        if let Some(from) = from {
            command.arg("--since-commit").arg(from);
        }
        command.arg("--branch").arg(to);
        run_scanner(command, ENUMERATION_ERROR)
    }
}
