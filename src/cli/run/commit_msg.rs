use std::path::PathBuf;
use std::process::Command;

use crate::Result;
use crate::git_util;
use crate::hook_options::HookOptions;

/// Run the commit-msg hook
///
/// Pass the path of a commit message file, as Git does. Or pass `--from-ref`
/// (and optionally `--to-ref`, default `HEAD`) instead of a file to run the
/// hook once for the message of every commit in `from-ref..to-ref`, for
/// example to validate the commits of a pull request in CI.
#[derive(usage_rs::Args)]
pub struct CommitMsg {
    /// The path to the file that contains the commit message
    commit_msg_file: Option<PathBuf>,
    #[usage(flatten)]
    pub(super) hook: HookOptions,
}

impl CommitMsg {
    pub async fn run(mut self) -> Result<()> {
        match self.commit_msg_file.take() {
            Some(file) => {
                if self.hook.from_ref.is_some() || self.hook.to_ref.is_some() {
                    return Err(eyre::eyre!(
                        "`--from-ref` and `--to-ref` run the hook for each commit in a range and cannot be combined with a commit message file"
                    ));
                }
                run_for_file(self.hook, &file).await
            }
            None => self.run_range().await,
        }
    }

    async fn run_range(self) -> Result<()> {
        let Some(from) = self.hook.from_ref.clone() else {
            return Err(eyre::eyre!(
                "pass a commit message file, or `--from-ref` to run the hook for each commit in a range"
            ));
        };
        let to = self.hook.to_ref.clone().unwrap_or_else(|| "HEAD".into());
        let commits = commits_in_range(&from, &to)?;
        if commits.is_empty() {
            eprintln!("no commits in {from}..{to}");
            return Ok(());
        }
        let dir = tempfile::tempdir()?;
        let mut failed = vec![];
        for (i, sha) in commits.iter().enumerate() {
            let file = dir.path().join(format!("COMMIT_EDITMSG-{i}"));
            std::fs::write(&file, commit_message(sha)?)?;
            let mut hook = self.hook.clone();
            hook.from_ref = None;
            hook.to_ref = None;
            if let Err(err) = run_for_file(hook, &file).await {
                eprintln!("commit {sha} failed the commit-msg hook: {err}");
                failed.push(sha.clone());
            }
        }
        if failed.is_empty() {
            Ok(())
        } else {
            Err(eyre::eyre!(
                "{} of {} commits in {from}..{to} failed the commit-msg hook: {}",
                failed.len(),
                commits.len(),
                failed
                    .iter()
                    .map(|s| &s[..s.len().min(12)])
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        }
    }
}

async fn run_for_file(mut hook: HookOptions, file: &std::path::Path) -> Result<()> {
    let resolved = git_util::resolve_git_relative_path(file)?;
    hook.insert_hook_var("commit_msg_file", &resolved.to_string_lossy());
    hook.insert_hook_var("hook_args", &resolved.to_string_lossy());
    hook.run("commit-msg").await
}

fn git(args: &[&str]) -> Result<String> {
    let out = Command::new("git").args(args).output()?;
    if !out.status.success() {
        return Err(eyre::eyre!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Commits reachable from `to` but not `from`, oldest first.
fn commits_in_range(from: &str, to: &str) -> Result<Vec<String>> {
    let range = format!("{from}..{to}");
    Ok(git(&["rev-list", "--reverse", "--end-of-options", &range])?
        .lines()
        .map(str::to_string)
        .collect())
}

/// The raw message of a commit, as it would be in `COMMIT_EDITMSG`.
fn commit_message(sha: &str) -> Result<String> {
    git(&["show", "-s", "--format=%B", sha])
}
