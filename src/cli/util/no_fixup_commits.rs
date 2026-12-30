use super::commit_scan::CommitRange;
use crate::Result;
use crate::git::git_command;
use std::process::Output;

/// The prefixes `git rebase --autosquash` acts on
const PREFIXES: [&str; 3] = ["fixup! ", "squash! ", "amend! "];

/// Check that no commit in a ref range is a leftover fixup commit
///
/// Fails if the title of a commit in the range starts with `fixup! `, `squash! `,
/// or `amend! `, and lists those commits. `git commit --fixup` and `--squash`
/// create them for `git rebase --autosquash` to fold into earlier commits.
///
/// If `--from-ref` names no commit, all of the history of `--to-ref` is checked.
/// A `--to-ref` of 40 or 64 zeros, a deleted remote branch, has nothing to check.
/// Also fails if `--to-ref` names no commit, or if a shallow clone lacks some of
/// the commits in the range.
///
/// Example: `hk util no-fixup-commits --from-ref origin/main`
#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct NoFixupCommits {
    /// Start of the range; its commits and their ancestors are not checked
    #[usage(long, value_name = "REF")]
    pub from_ref: String,

    /// End of the range
    #[usage(long, value_name = "REF", default = "HEAD")]
    pub to_ref: String,
}

impl NoFixupCommits {
    pub async fn run(&self) -> Result<()> {
        let Some(range) = CommitRange::resolve(&self.from_ref, &self.to_ref)? else {
            return Ok(());
        };
        let Some(commits) = commits_in(&range)? else {
            jdx_err::bail!(
                "this shallow clone lacks some of the commits between '{}' and '{}'; fetch more history, for example with `git fetch --unshallow`",
                self.from_ref,
                self.to_ref
            );
        };
        let fixups = commits
            .iter()
            .filter(|(_, title)| is_fixup(title))
            .collect::<Vec<_>>();
        if fixups.is_empty() {
            return Ok(());
        }
        for (id, title) in &fixups {
            println!("{} {title}", &id[..id.len().min(12)]);
        }
        // Commits missing from the history of `from` can hide that a listed
        // commit is part of it. The range is then too large, never too small.
        if let Some(from) = &range.from
            && is_shallow()?
            && !log(&[from])?.status.success()
        {
            jdx_err::bail!(
                "found {} fixup commit(s), but this shallow clone lacks some of the history of '{}', which may already contain them; fetch more history, for example with `git fetch --unshallow`",
                fixups.len(),
                self.from_ref
            );
        }
        jdx_err::bail!(
            "{} fixup commit(s) in the range; squash them with `git rebase -i --autosquash`",
            fixups.len()
        );
    }
}

fn is_fixup(title: &str) -> bool {
    PREFIXES.iter().any(|prefix| title.starts_with(prefix))
}

/// The id and title of each commit in the range, newest first. `None` if a
/// shallow clone lacks some of them.
fn commits_in(range: &CommitRange) -> Result<Option<Vec<(String, String)>>> {
    let output = match &range.from {
        Some(from) => log(&[&range.to, &format!("^{from}")])?,
        None => log(&[&range.to])?,
    };
    if !output.status.success() {
        if is_shallow()? {
            return Ok(None);
        }
        jdx_err::bail!(
            "git log failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(Some(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(id, title)| (id.to_string(), title.to_string()))
            .collect(),
    ))
}

/// `git log` that follows the parents recorded in each commit. By default git
/// takes the commits at the boundary of a shallow clone to have no parents, so
/// it leaves out missing commits without an error, and can miss that a commit
/// is an ancestor of another. An empty `--shallow-file` turns that off, and git
/// then fails if it needs a commit that is missing.
fn log(revisions: &[&str]) -> Result<Output> {
    Ok(git_command()
        .args(["--shallow-file", "", "log"])
        .args(["--no-show-signature", "--no-color", "--encoding=UTF-8"])
        .arg("--format=%H %s")
        .args(revisions)
        .arg("--")
        .output()?)
}

fn is_shallow() -> Result<bool> {
    let output = git_command()
        .args(["rev-parse", "--is-shallow-repository"])
        .output()?;
    Ok(output.status.success() && output.stdout.starts_with(b"true"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_fixup() {
        for title in ["fixup! feat: a", "squash! a", "amend! a", "fixup! fixup! a"] {
            assert!(is_fixup(title), "{title}");
        }
        for title in ["fix: fixup! a", "fixup a", "fixup!", "feat: squash! a", ""] {
            assert!(!is_fixup(title), "{title}");
        }
    }
}
