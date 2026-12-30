use super::commit_scan::CommitRange;
use crate::Result;
use crate::git::git_command;
use std::collections::HashSet;

/// The prefixes `git rebase --autosquash` acts on
const PREFIXES: [&str; 3] = ["fixup! ", "squash! ", "amend! "];

/// Check that no commit in a ref range is a leftover fixup commit
///
/// Fails if the title of a commit in the range starts with `fixup! `, `squash! `,
/// or `amend! `, and lists those commits. `git commit --fixup` and `--squash`
/// create them for `git rebase --autosquash` to fold into earlier commits.
///
/// If `--from-ref` names no commit, all of the history of `--to-ref` is checked.
/// An all-zero `--to-ref`, a deleted remote branch, has nothing to check. Also
/// fails if `--to-ref` names no commit, or if a shallow clone lacks some of the
/// commits in the range.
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
        let commits = commits_in(&range)?;
        let fixups = commits
            .iter()
            .filter(|(_, title)| is_fixup(title))
            .collect::<Vec<_>>();
        if !fixups.is_empty() {
            for (id, title) in &fixups {
                println!("{} {title}", &id[..id.len().min(12)]);
            }
            jdx_err::bail!(
                "{} fixup commit(s) in the range; squash them with `git rebase -i --autosquash`",
                fixups.len()
            );
        }
        // git ends the history at a shallow boundary without an error, so
        // the commits behind it would pass unchecked.
        let shallow = shallow_boundary()?;
        if commits.iter().any(|(id, _)| shallow.contains(id)) {
            jdx_err::bail!(
                "this shallow clone lacks some of the commits between '{}' and '{}'; fetch more history, for example with `git fetch --unshallow`",
                self.from_ref,
                self.to_ref
            );
        }
        Ok(())
    }
}

fn is_fixup(title: &str) -> bool {
    PREFIXES.iter().any(|prefix| title.starts_with(prefix))
}

/// The id and title of each commit in the range, newest first
fn commits_in(range: &CommitRange) -> Result<Vec<(String, String)>> {
    let revision = match &range.from {
        Some(from) => format!("{from}..{}", range.to),
        None => range.to.clone(),
    };
    let log = git(&[
        "log",
        "--no-show-signature",
        "--no-color",
        "--encoding=UTF-8",
        "--format=%H %s",
        &revision,
        "--",
    ])?;
    Ok(log
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(id, title)| (id.to_string(), title.to_string()))
        .collect())
}

/// The commits whose parents a shallow clone left out
fn shallow_boundary() -> Result<HashSet<String>> {
    let path = git(&["rev-parse", "--git-path", "shallow"])?;
    match std::fs::read_to_string(path.trim_end_matches(['\r', '\n'])) {
        Ok(ids) => Ok(ids.lines().map(str::to_string).collect()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(HashSet::new()),
        Err(err) => Err(err.into()),
    }
}

fn git(args: &[&str]) -> Result<String> {
    let output = git_command().args(args).output()?;
    if !output.status.success() {
        jdx_err::bail!(
            "git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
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
