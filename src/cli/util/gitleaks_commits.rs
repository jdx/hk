use super::commit_scan::{CommitRange, run_scanner};
use crate::Result;
use std::process::Command;

/// What gitleaks logs when the `git log` it runs writes to stderr, as it does
/// when it fails. It exits 0 all the same.
const GIT_ERROR: &str = "stderr is not empty";

/// Run gitleaks on the commits in a ref range, for its `scan = "commits"` mode
///
/// Resolves both refs to commit ids with git, then runs COMMAND with
/// `--log-opts` added. If `--from-ref` names no commit, all of the history of
/// `--to-ref` is scanned. An all-zero `--to-ref`, a deleted remote branch, has
/// nothing to scan.
///
/// A COMMAND that fails keeps its exit code, and one that is not installed exits
/// 127. Otherwise the exit code is 1 if `--to-ref` names no commit, or if
/// COMMAND succeeded but gitleaks reported that git failed.
///
/// Example: `hk util gitleaks-commits --from-ref main --to-ref HEAD -- gitleaks git`
#[derive(Debug, usage_rs::Args)]
pub struct GitleaksCommits {
    /// Start of the range; its commits and their ancestors are not scanned
    #[usage(long, value_name = "REF")]
    pub from_ref: String,

    /// End of the range
    #[usage(long, value_name = "REF")]
    pub to_ref: String,

    /// The `gitleaks git` command, without `--log-opts`
    #[usage(arg, required, double_dash = "required")]
    pub command: Vec<String>,
}

impl GitleaksCommits {
    pub async fn run(&self) -> Result<()> {
        let Some(CommitRange { from, to }) = CommitRange::resolve(&self.from_ref, &self.to_ref)?
        else {
            return Ok(());
        };
        let (program, args) = self.command.split_first().expect("command is required");
        let mut command = Command::new(program);
        command.args(args).arg(match from {
            Some(from) => format!("--log-opts={from}..{to}"),
            None => format!("--log-opts={to}"),
        });
        run_scanner(command, GIT_ERROR)
    }
}
