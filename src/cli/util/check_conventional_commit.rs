use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::string::ToString;

use crate::Result;

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct CheckConventionalCommit {
    /// Commit message file to check
    #[usage(arg)]
    pub commit_msg_file: PathBuf,

    /// Comma-separated list of commit types to accept
    #[usage(
        long,
        default = "build,chore,ci,docs,feat,fix,perf,refactor,revert,style,test",
        delimiter = ','
    )]
    pub allowed_types: Vec<String>,

    /// Comma-separated list of scopes to accept; unscoped commits are always allowed
    ///
    /// By default, any scope is accepted. An empty list allows only unscoped commits.
    #[usage(long, delimiter = ',')]
    pub allowed_scopes: Option<Vec<String>>,

    /// Maximum header length in characters, counting the whole first line (type and scope included)
    ///
    /// By default, the header length is not limited.
    #[usage(long)]
    pub max_header_length: Option<usize>,
}

impl CheckConventionalCommit {
    pub async fn run(&self) -> Result<()> {
        check_conventional_commit(
            &self.commit_msg_file,
            &self.allowed_types,
            self.allowed_scopes.as_deref(),
            self.max_header_length,
            &git_comment_prefix(),
        )
    }
}

fn check_conventional_commit(
    path: &PathBuf,
    allowed_types: &[String],
    allowed_scopes: Option<&[String]>,
    max_header_length: Option<usize>,
    comment: &str,
) -> Result<()> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    // Read lossily so a line that is not valid UTF-8 still reaches the checks below.
    let raw_lines = std::iter::from_fn(move || {
        let mut buf = Vec::new();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                while matches!(buf.last(), Some(b'\n' | b'\r')) {
                    buf.pop();
                }
                Some(String::from_utf8_lossy(&buf).into_owned())
            }
        }
    });
    // `git commit --verbose` appends a diff below a scissors line; git drops all of it.
    let scissors = format!("{comment} ------------------------ >8 ------------------------");
    let mut lines = raw_lines.take_while(|line| line.trim_end() != scissors);

    // The title is the first line that is not a template comment. A line that parses as a
    // title is never treated as a comment, so a marker such as `core.commentChar=f` or
    // `core.commentString=fix:` cannot swallow `fix: title`.
    let title = lines.by_ref().find(|line| {
        !is_comment_line(line, comment)
            || parse_commit_title(line, allowed_types, allowed_scopes).is_ok()
    });
    let Some(title) = title else {
        return Err(jdx_err::err!("Empty commit message"));
    };
    let mut lines = lines.filter(|line| !is_comment_line(line, comment));

    let skipped = parse_commit_title(&title, allowed_types, allowed_scopes)?;
    if skipped {
        return Ok(());
    }

    if let Some(max) = max_header_length {
        let len = title.chars().count();
        if len > max {
            return Err(jdx_err::err!(
                "Header is too long: {len} characters, but the maximum is {max}"
            ));
        }
    }

    // Per conventional commit spec: "The body MUST begin one blank line after the description."
    if lines.next().is_some_and(|line| !line.trim().is_empty()) {
        return Err(jdx_err::err!(
            "The body must begin one blank line after the description"
        ));
    }

    Ok(())
}

/// The string git uses to mark comment lines in commit message templates:
/// the last value set for `core.commentString` or `core.commentChar` (git treats them
/// as aliases and the last one in config order wins), else `#`. The `auto` value
/// picks a character git chooses per message, so it falls back to `#`.
fn git_comment_prefix() -> String {
    std::process::Command::new("git")
        .args(["config", "--get-regexp", "^core\\.comment(char|string)$"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .and_then(|out| {
            let last = out.lines().last()?;
            let (_, value) = last.split_once(' ')?;
            Some(value.to_string())
        })
        .filter(|v| !v.is_empty() && v != "auto")
        .unwrap_or_else(|| "#".to_string())
}

/// Whether `line` is a git template comment. An alphanumeric marker only counts when it
/// is followed by whitespace or ends the line, since git writes `<marker> text`.
fn is_comment_line(line: &str, comment: &str) -> bool {
    let Some(rest) = line.strip_prefix(comment) else {
        return false;
    };
    let marker_is_ambiguous = comment.starts_with(|c: char| c.is_alphanumeric());
    !marker_is_ambiguous || rest.chars().next().is_none_or(char::is_whitespace)
}

fn parse_commit_title(
    title: &str,
    allowed_types: &[String],
    allowed_scopes: Option<&[String]>,
) -> Result<bool> {
    // Returns true when the title was generated by git and skipped.
    //
    // Git generates some titles itself. They never follow the conventional format and
    // are not written by the user, so skip validation for them:
    //
    // - `git commit --fixup`/`--squash` and `rebase --autosquash` use `fixup! <msg>`,
    //   `squash! <msg>` and `amend! <msg>`; they are meant to be squashed away.
    // - `git merge` uses `Merge branch '<name>'`, `Merge remote-tracking branch '<name>'`,
    //   `Merge tag '<name>'`, `Merge commit '<sha>'` and, for octopus merges,
    //   `Merge branches '<a>' and '<b>'`, `Merge tags '<a>' and '<b>'`;
    //   all of them quote the ref, so the quote is part of the prefix and user-written
    //   titles such as `Merge branches together` are still validated;
    //   GitHub merge commits use `Merge pull request #<n> from <ref>`.
    // - `git revert` uses `Revert "<original title>"`, and `Reapply "<original title>"`
    //   when reverting a revert (Git 2.43+).
    //
    // Each prefix includes its trailing separator so lookalikes such as `Merged stuff`,
    // `Merge: x` or `Reverted` are still validated.
    if [
        "fixup! ",
        "squash! ",
        "amend! ",
        "Merge branch '",
        "Merge branches '",
        "Merge tag '",
        "Merge tags '",
        "Merge commit '",
        "Merge remote-tracking branch '",
        "Merge remote-tracking branches '",
        "Merge pull request ",
        "Revert \"",
        "Reapply \"",
    ]
    .iter()
    .any(|prefix| title.starts_with(prefix))
    {
        return Ok(true);
    }

    // Per conventional commit spec:
    //
    // 1. Commits MUST be prefixed with a type, which consists of a noun, feat, fix, etc.,
    // followed by the OPTIONAL scope, OPTIONAL !, and REQUIRED terminal colon and space.
    // ...
    // 5. A description MUST immediately follow the colon and space after the type/scope prefix.
    // The description is a short summary of the code changes, e.g.,
    // fix: array parsing issue when multiple spaces were contained in string.
    let mut parts = title.splitn(2, ":");

    // Ensure commit type is provided and isn't an empty string
    let Some(prefix) = parts.next() else {
        return Err(jdx_err::err!("Missing commit type"));
    };
    if prefix.is_empty() {
        return Err(jdx_err::err!("Missing commit type"));
    }

    let mut type_and_scope = prefix.trim_end_matches('!').splitn(2, '(');
    let Some(commit_type) = type_and_scope.next() else {
        return Err(jdx_err::err!("Missing commit type"));
    };

    if !check_commit_type(commit_type, allowed_types) {
        let allowed = allowed_types.join(", ");
        if !title.contains(':') {
            // No `<type>:` prefix at all, e.g. "wip stuff"; the whole title
            // was parsed as the type, so say what the format is.
            let example = if allowed_types.iter().any(|t| t == "fix") {
                "fix"
            } else {
                allowed_types.first().map_or("fix", String::as_str)
            };
            return Err(jdx_err::err!(
                "Invalid commit type: '{commit_type}'. Start the title with a type, as in '<type>(<scope>): <description>' (for example '{example}: handle empty input'). Allowed types: {allowed}"
            ));
        }
        return Err(jdx_err::err!(
            "Invalid commit type: '{commit_type}'. Allowed types: {allowed}"
        ));
    }

    if let Some(scope) = type_and_scope.next() {
        // Per the spec, a scope is "a noun ... surrounded by parenthesis", i.e. a
        // single `(<non-empty>)` pair. `scope` here is everything after the first
        // `(`, so it must end with `)`, be non-empty inside, and contain no further
        // parentheses.
        let Some(inner) = scope.strip_suffix(')') else {
            return Err(jdx_err::err!("Invalid scope, missing closing parentheses"));
        };
        if inner.is_empty() {
            return Err(jdx_err::err!("Invalid scope, empty scope"));
        }
        if inner.contains('(') || inner.contains(')') {
            return Err(jdx_err::err!(
                "Invalid scope, unexpected parentheses after closing parenthesis"
            ));
        }
        if let Some(allowed_scopes) = allowed_scopes
            && !allowed_scopes.iter().any(|scope| scope == inner)
        {
            return Err(jdx_err::err!(
                "Invalid commit scope: '{inner}'. Allowed scopes: {}. Commits without a scope are also allowed",
                allowed_scopes.join(", ")
            ));
        }
    }

    // Ensure description has been provided and isn't an empty string
    let Some(description) = parts.next() else {
        return Err(jdx_err::err!("Missing description"));
    };
    if description.strip_prefix(' ').unwrap_or_default().is_empty() {
        return Err(jdx_err::err!("Missing description"));
    }

    Ok(false)
}

fn check_commit_type(commit_type: &str, allowed_types: &[String]) -> bool {
    allowed_types.iter().any(|i| i == commit_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;

    #[test]
    fn test_allowed_scopes() {
        let types = ["fix".to_string(), "feat".to_string()];
        let scopes = ["web".to_string(), "api".to_string()];
        for title in [
            "fix(api): fix auth",
            "feat(web): add new dashboard",
            "fix(api)!: change auth",
            "fix: fix auth",
            "feat!: change dashboard",
            "fixup! fix(other): fix auth",
            "Merge branch 'main'",
            "Revert \"fix(other): fix auth\"",
        ] {
            assert!(
                parse_commit_title(title, &types, Some(&scopes)).is_ok(),
                "{title} should be accepted"
            );
        }
        for scope in ["other", "API", "api/web", "web,api", "web "] {
            let error =
                parse_commit_title(&format!("fix({scope}): fix auth"), &types, Some(&scopes))
                    .unwrap_err()
                    .to_string();
            assert_eq!(
                error,
                format!(
                    "Invalid commit scope: '{scope}'. Allowed scopes: web, api. Commits without a scope are also allowed"
                )
            );
        }
    }

    #[test]
    fn test_empty_allowed_scopes() {
        let types = ["fix".to_string()];
        assert!(parse_commit_title("fix: fix auth", &types, Some(&[])).is_ok());
        assert!(parse_commit_title("fix(api): fix auth", &types, Some(&[])).is_err());
    }

    #[test]
    fn test_empty_commit_message() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        let result = check_conventional_commit(&path, &[], None, None, "#");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "Empty commit message");
    }

    #[test]
    fn test_missing_commit_type() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b": test description").unwrap();

        let result = check_conventional_commit(&path, &[], None, None, "#");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "Missing commit type");
    }

    #[test]
    fn test_missing_description() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"test: ").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().to_string(), "Missing description");
    }

    #[test]
    fn test_invalid_commit_type() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"testing: test description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Invalid commit type: 'testing'. Allowed types: test"
        );
    }

    #[test]
    fn test_title_without_type_prefix_explains_the_format() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"wip stuff").unwrap();

        let message = check_conventional_commit(
            &path,
            &["fix".to_string(), "feat".to_string()],
            None,
            None,
            "#",
        )
        .unwrap_err()
        .to_string();
        assert!(message.starts_with("Invalid commit type: 'wip stuff'."));
        assert!(message.contains("<type>(<scope>): <description>"));
        assert!(message.contains("for example 'fix: handle empty input'"));
        assert!(message.ends_with("Allowed types: fix, feat"));
    }

    #[test]
    fn test_unenclosed_scope_parentheses() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"test(scope: test description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Invalid scope, missing closing parentheses"
        );
    }

    #[test]
    fn test_valid_commit_message() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"test(scope): test description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_ok());
    }

    #[test]
    fn test_empty_scope() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"test(): test description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Invalid scope, empty scope"
        );
    }

    #[test]
    fn test_junk_after_closing_paren() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"test(scope)(x): test description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err().to_string(),
            "Invalid scope, unexpected parentheses after closing parenthesis"
        );
    }

    #[test]
    fn test_valid_scope_with_bang() {
        // Regression guard: `!` is stripped before the scope split, so this must stay valid.
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"test(scope)!: test description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_ok());
    }

    #[test]
    fn test_fixup_commit_skipped() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"fixup! chore: some description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_ok());
    }

    #[test]
    fn test_squash_commit_skipped() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"squash! feat: something").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_ok());
    }

    #[test]
    fn test_amend_commit_skipped() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"amend! fix: something").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_ok());
    }

    #[test]
    fn test_nested_fixup_skipped() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"fixup! fixup! chore: deps").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_ok());
    }

    #[test]
    fn test_git_generated_titles_skipped() {
        for title in [
            "Merge branch 'main' into feature",
            "Merge branch 'main' of github.com:jdx/hk",
            "Merge remote-tracking branch 'origin/main'",
            "Merge tag 'v1.0.0'",
            "Merge commit 'abc1234'",
            "Merge branches 'a' and 'b'",
            "Merge branches 'a', 'b' and 'c' into main",
            "Merge tags 'v1' and 'v2' into main",
            "Merge remote-tracking branches 'origin/a' and 'origin/b'",
            "Merge commit 'abc1234'; commit 'def5678' into main",
            "Merge branch 'a', tag 'v1' into main",
            "Merge pull request #123 from jdx/feature",
            "Revert \"feat: add thing\"",
            "Reapply \"feat: add thing\"",
            "Revert \"Revert \"feat: add thing\"\"",
        ] {
            let f = NamedTempFile::new().unwrap();
            fs::write(f.path(), title).unwrap();
            let result = check_conventional_commit(
                &f.path().to_path_buf(),
                &["test".to_string()],
                None,
                None,
                "#",
            );
            assert!(result.is_ok(), "{title} should be skipped");
        }
    }

    #[test]
    fn test_git_generated_lookalikes_not_skipped() {
        for title in [
            "Merged stuff",
            "Merge stuff",
            "Merge branches together",
            "Merge branchesx 'a'",
            "Merge branch together",
            "Merge tag together",
            "Merge commit message",
            "Merge remote-tracking branch fixes",
            "Merge tags together",
            "Merge commits together",
            "Merge tag",
            "Merge: something",
            "Merge pull requests",
            "merge branch 'main'",
            "Reverted something",
            "Revert something",
            "Revert: something",
            "Reapply something",
            "reapply \"feat: x\"",
            "revert \"feat: x\"",
        ] {
            let f = NamedTempFile::new().unwrap();
            fs::write(f.path(), title).unwrap();
            let result = check_conventional_commit(
                &f.path().to_path_buf(),
                &["test".to_string()],
                None,
                None,
                "#",
            );
            assert!(result.is_err(), "{title} should be rejected");
        }
    }

    #[test]
    fn test_fixup_without_space_not_skipped() {
        let commit_msg_file = NamedTempFile::new().unwrap();
        let path = commit_msg_file.path().to_path_buf();
        fs::write(&path, b"fixup!chore: description").unwrap();

        let result = check_conventional_commit(&path, &["test".to_string()], None, None, "#");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("Invalid commit type")
        );
    }

    fn check(contents: &str, max_header_length: Option<usize>) -> Result<()> {
        let f = NamedTempFile::new().unwrap();
        fs::write(f.path(), contents).unwrap();
        check_conventional_commit(
            &f.path().to_path_buf(),
            &["fix".to_string()],
            None,
            max_header_length,
            "#",
        )
    }

    #[test]
    fn test_max_header_length() {
        // "fix: title" is 10 characters, counting the type.
        assert!(check("fix: title\n", Some(10)).is_ok());
        assert_eq!(
            check("fix: title\n", Some(9)).unwrap_err().to_string(),
            "Header is too long: 10 characters, but the maximum is 9"
        );
        assert!(check("fix: title\n", None).is_ok());
        // Characters, not bytes.
        assert!(check("fix: tïtle\n", Some(10)).is_ok());
        // Git-generated titles are not limited.
        assert!(check("Revert \"fix: a very long title indeed\"\n", Some(10)).is_ok());
    }

    #[test]
    fn test_comment_marker_edge_cases() {
        let f = |contents: &str, marker: &str| {
            let f = NamedTempFile::new().unwrap();
            fs::write(f.path(), contents).unwrap();
            check_conventional_commit(
                &f.path().to_path_buf(),
                &["fix".to_string()],
                None,
                None,
                marker,
            )
        };
        // `git commit --verbose` appends a diff below the scissors line.
        let scissors = "fix: title\n# ------------------------ >8 ------------------------\ndiff --git a/x b/x\n";
        assert!(f(scissors, "#").is_ok());
        // A letter as the marker must not swallow the title.
        assert!(f("fix: title\n", "f").is_ok());
        assert!(f("fix: title\n\nbody\n", "f").is_ok());
        assert!(f("fix: title\ncontext\n", "f").is_err());
        // A multi-character marker must not swallow a title that starts with it.
        assert!(f("fix: title\n", "fix:").is_ok());
        // Only the complete scissors line ends the message.
        assert!(f("fix: document ------------------------ >8 marker\n", "f").is_ok());
        assert!(
            f(
                "fix: title\n# note ------------------------ >8 example\ncontext\n",
                "#"
            )
            .is_err()
        );
        // A body line that is not valid UTF-8 is still a body.
        let f2 = NamedTempFile::new().unwrap();
        fs::write(f2.path(), b"fix: title\n\xff\xfe\n").unwrap();
        assert!(
            check_conventional_commit(
                &f2.path().to_path_buf(),
                &["fix".to_string()],
                None,
                None,
                "#"
            )
            .is_err()
        );
        assert!(f("fix: title\nf comment\n", "f").is_ok());
        // Template comments before the title are still skipped.
        assert!(f("x Write a title\nfix: title\n", "x").is_ok());
    }

    #[test]
    fn test_blank_line_before_body() {
        assert!(check("fix: title\n\nbody\n", None).is_ok());
        assert!(check("fix: title\n", None).is_ok());
        assert!(check("fix: title\n\n", None).is_ok());
        // Comment lines added by git are ignored.
        assert!(check("fix: title\n# Please enter the commit message\n", None).is_ok());
        assert_eq!(
            check("fix: title\ncontext\n", None)
                .unwrap_err()
                .to_string(),
            "The body must begin one blank line after the description"
        );
    }
}
