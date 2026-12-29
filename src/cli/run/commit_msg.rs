use std::path::PathBuf;
use std::process::Command;

use crate::Result;
use crate::config::Config;
use crate::git_util;
use crate::hook_options::HookOptions;
use crate::settings::Settings;
use crate::structured_output::OutputFormat;

/// Run the commit-msg hook
///
/// Pass the path of a commit message file, as Git does. Or pass `--from-ref`
/// (or `--pr`; optionally `--to-ref`, default `HEAD`) instead of a file to run
/// the hook once for the message of every commit in `from-ref..to-ref`, oldest
/// first, stopping at the first commit that fails. Use it to validate the
/// commits of a pull request in CI. Report files and structured output are not
/// supported in this mode.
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
                if self.hook.from_ref.is_some() || self.hook.to_ref.is_some() || self.hook.pr {
                    return Err(jdx_err::err!(
                        "`--from-ref`, `--to-ref` and `--pr` run the hook for each commit in a range and cannot be combined with a commit message file"
                    ));
                }
                run_for_file(self.hook, &file).await
            }
            None => self.run_range().await,
        }
    }

    async fn run_range(self) -> Result<()> {
        let hook = &self.hook;
        hook.validate_json()?;
        if hook.from_ref.is_none() && !hook.pr {
            return Err(jdx_err::err!(
                "pass a commit message file, or `--from-ref` or `--pr` to run the hook for each commit in a range"
            ));
        }
        // Each run rewrites reports and output logs, and structured output is
        // one document per run, so a range could not keep them coherent.
        if hook.sarif.is_some()
            || hook.junit_xml.is_some()
            || hook.gitlab_code_quality.is_some()
            || hook.format.is_some()
            || (hook.json && (hook.plan || hook.why.is_some()))
            || Settings::cli_output_format() != OutputFormat::Human
        {
            return Err(jdx_err::err!(
                "`--sarif`, `--junit-xml`, `--gitlab-code-quality`, `--format` and `--json` are not supported when running commit-msg for a ref range"
            ));
        }
        // An unset CI variable expands to an empty ref, which Git reads as
        // `HEAD` and would report an empty range as success.
        if hook
            .from_ref
            .as_deref()
            .is_some_and(|r| r.trim().is_empty())
            || hook.to_ref.as_deref().is_some_and(|r| r.trim().is_empty())
        {
            return Err(jdx_err::err!(
                "`--from-ref` and `--to-ref` must not be empty"
            ));
        }
        let from = match &hook.from_ref {
            Some(from) => from.clone(),
            None => {
                let config = Config::get()?;
                let base = HookOptions::pr_base_ref(&config)?;
                let known = config
                    .default_branch
                    .as_deref()
                    .is_some_and(|b| !b.trim().is_empty())
                    || git(&["symbolic-ref", "refs/remotes/origin/HEAD"]).is_ok();
                // Without `origin/HEAD` or a configured `default_branch`, the
                // resolver can pick this branch's own remote counterpart, which
                // would skip every pushed commit.
                let current = git(&["rev-parse", "--abbrev-ref", "HEAD"])?;
                if !known && base == format!("origin/{}", current.trim()) {
                    return Err(jdx_err::err!(
                        "cannot tell which branch `--pr` should compare against (it resolved to `{base}`, the current branch); pass `--from-ref` or set `default_branch` in hk.pkl"
                    ));
                }
                base
            }
        };
        let to = hook.to_ref.clone().unwrap_or_else(|| "HEAD".into());
        let commits = commits_in_range(&from, &to)?;
        if commits.is_empty() {
            eprintln!("no commits in {from}..{to}");
            return Ok(());
        }
        let dir = tempfile::tempdir()?;
        for (i, sha) in commits.iter().enumerate() {
            let file = dir.path().join(format!("COMMIT_EDITMSG-{i}"));
            std::fs::write(&file, commit_message(sha)?)?;
            let mut hook = self.hook.clone();
            hook.from_ref = None;
            hook.to_ref = None;
            hook.pr = false;
            // Stop at the first failing commit: the output log of a run is
            // replaced by the next run, so continuing would let a later
            // passing commit hide the failure.
            if let Err(err) = run_for_file(hook, &file).await {
                eprintln!(
                    "commit {} ({} of {} in {from}..{to}) failed the commit-msg hook",
                    &sha[..sha.len().min(12)],
                    i + 1,
                    commits.len()
                );
                return Err(err);
            }
        }
        Ok(())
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
        return Err(jdx_err::err!(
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
fn commit_message(sha: &str) -> Result<Vec<u8>> {
    // Raw bytes: a message that is not valid UTF-8 must reach the hook as Git
    // stores it, not with replacement characters.
    let out = Command::new("git")
        .args([
            "show",
            "-s",
            "--no-show-signature",
            "--encoding=UTF-8",
            "--format=format:%B",
            sha,
        ])
        .output()?;
    if !out.status.success() {
        return Err(jdx_err::err!(
            "git show failed for {sha}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}
