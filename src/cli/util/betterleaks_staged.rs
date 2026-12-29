use super::commit_scan::run_scanner;
use crate::Result;
use std::process::{Command, Stdio};

/// The patch of the staged changes in the working directory. The options
/// override git config that would change the patch into one betterleaks cannot
/// read, such as color, or into something other than what is committed, such as
/// textconv output.
const STAGED_DIFF: &[&str] = &[
    "diff",
    "--cached",
    "--unified=0",
    "--no-color",
    "--no-ext-diff",
    "--no-textconv",
    "--submodule=short",
    "--src-prefix=a/",
    "--dst-prefix=b/",
    "--",
    ".",
];

/// Run betterleaks 2 on the staged changes, for its `scan = "staged"` mode
///
/// betterleaks 2 does not run git, so this pipes `git diff --cached` of the
/// working directory into COMMAND.
///
/// A COMMAND that fails keeps its exit code, and one that is not installed exits
/// 127. Otherwise the exit code is 1 if `git diff` fails.
///
/// Example: `hk util betterleaks-staged -- betterleaks stdin --git-diff`
#[derive(Debug, usage_rs::Args)]
pub struct BetterleaksStaged {
    /// The `betterleaks stdin --git-diff` command
    #[usage(arg, required, double_dash = "required")]
    pub command: Vec<String>,
}

impl BetterleaksStaged {
    pub async fn run(&self) -> Result<()> {
        let mut git = Command::new("git")
            .args(STAGED_DIFF)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()?;
        let patch = git.stdout.take().expect("stdout is piped");
        run_scanner(&self.command, patch.into(), None)?;
        // betterleaks passes a patch that stops early, so check git too.
        if !git.wait()?.success() {
            jdx_err::bail!("git diff failed, so the staged changes were not all scanned");
        }
        Ok(())
    }
}
