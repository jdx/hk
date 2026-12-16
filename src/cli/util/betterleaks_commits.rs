use super::commit_scan::{CommitRange, run_scanner};
use crate::Result;
use std::process::Stdio;

/// Run betterleaks 2 on the commits in a ref range, for its `scan = "commits"` mode
///
/// Resolves both refs to commit ids with git, then runs COMMAND with
/// `--revision` added. If `--from-ref` names no commit, all of the history of
/// `--to-ref` is scanned. An all-zero `--to-ref`, a deleted remote branch, has
/// nothing to scan.
///
/// A COMMAND that fails keeps its exit code, and one that is not installed exits
/// 127. Otherwise the exit code is 1 if `--to-ref` names no commit.
///
/// Example: `hk util betterleaks-commits --from-ref main --to-ref HEAD -- betterleaks git`
#[derive(Debug, usage_rs::Args)]
pub struct BetterleaksCommits {
    /// Start of the range; its commits and their ancestors are not scanned
    #[usage(long, value_name = "REF")]
    pub from_ref: String,

    /// End of the range
    #[usage(long, value_name = "REF")]
    pub to_ref: String,

    /// The `betterleaks git` command, without `--revision`
    #[usage(arg, required, double_dash = "required")]
    pub command: Vec<String>,
}

impl BetterleaksCommits {
    pub async fn run(&self) -> Result<()> {
        let Some(CommitRange { from, to }) = CommitRange::resolve(&self.from_ref, &self.to_ref)?
        else {
            return Ok(());
        };
        let mut command = self.command.clone();
        command.push(match from {
            Some(from) => format!("--revision={from}..{to}"),
            None => format!("--revision={to}"),
        });
        // betterleaks 2 exits non-zero when it cannot read the history.
        run_scanner(&command, Stdio::null(), None)
    }
}
