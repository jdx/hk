use crate::Result;
use regex::bytes::Regex;
use std::fs;
use std::path::PathBuf;
use std::sync::LazyLock;

/// Check for GitHub links to a line on a branch instead of a permalink
///
/// Such a link can point at a different line once the branch moves. A link is
/// reported when it names a line (`#L12`) and its ref isn't a commit hash.
/// Refs containing a dot, such as the tag `v1.2.0`, are taken for release tags and
/// allowed. Only the part between `/blob/` and the next slash is read as the ref, since a
/// URL doesn't say where a ref like `feature/x` ends. Press `y` on the GitHub page to
/// turn its address into a permalink.
#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct CheckVcsPermalinks {
    /// GitHub Enterprise domain to check in addition to github.com. Repeatable.
    #[usage(long, value_name = "DOMAIN", delimiter = ',')]
    pub additional_github_domain: Option<Vec<String>>,

    /// Files to check
    #[usage(arg, required)]
    pub files: Vec<PathBuf>,
}

impl CheckVcsPermalinks {
    pub async fn run(&self) -> Result<()> {
        let pattern = link_pattern(self.additional_github_domain.as_deref().unwrap_or_default())?;
        let mut found = false;

        for path in &self.files {
            for link in find_moving_links(&pattern, &fs::read(path)?) {
                println!(
                    "{}:{}:{}: link to a line on a branch, not a permalink: {}",
                    path.display(),
                    link.line,
                    link.column,
                    link.url
                );
                found = true;
            }
        }

        if found {
            return Err(jdx_err::err!(
                "Non-permanent GitHub links found. Press y on the GitHub page to get a permalink"
            ));
        }

        Ok(())
    }
}

/// A link whose target line can change
#[derive(Debug, PartialEq)]
struct MovingLink {
    line: usize,
    column: usize,
    url: String,
}

/// Matches links to a line of a file, capturing the ref. This is pre-commit-hooks'
/// pattern without its lookahead for commit hashes, which `is_commit_hash` covers.
fn link_pattern(additional_domains: &[String]) -> Result<Regex> {
    let domains = std::iter::once("github.com")
        .chain(additional_domains.iter().map(String::as_str))
        .map(regex::escape)
        .collect::<Vec<_>>()
        .join("|");
    // `(?-u)` matches bytes, so a file doesn't have to be valid UTF-8. Quotes and angle
    // brackets can't appear in a URL, so they end it.
    Ok(Regex::new(&format!(
        r#"(?-u)^(?i:https://(?:{domains}))/[^/\s]+/[^/\s]+/blob/([^/.\s]+)/[^#\s"<>]+#L\d+(?:-L\d+)?"#
    ))?)
}

/// Whether a ref is a full or abbreviated commit hash
fn is_commit_hash(git_ref: &[u8]) -> bool {
    (4..=64).contains(&git_ref.len()) && git_ref.iter().all(u8::is_ascii_hexdigit)
}

/// Cuts a link before a closing bracket that it didn't open. In `[a](https://..)[b](#L1)`,
/// that `)` ends the first link, so the fragment isn't part of it. Brackets that pair up,
/// as in `app/[id]/(group)/page.tsx`, belong to the path.
fn until_unopened_bracket(link: &[u8]) -> &[u8] {
    let (mut round, mut square) = (0_usize, 0_usize);
    for (index, byte) in link.iter().enumerate() {
        let open = match byte {
            b'(' | b')' => &mut round,
            b'[' | b']' => &mut square,
            _ => continue,
        };
        if matches!(byte, b'(' | b'[') {
            *open += 1;
        } else if *open == 0 {
            return &link[..index];
        } else {
            *open -= 1;
        }
    }
    link
}

fn find_moving_links(pattern: &Regex, content: &[u8]) -> Vec<MovingLink> {
    static SCHEME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?-u)(?i:https://)").expect("valid regex"));
    let mut links = Vec::new();
    for (index, line) in content.split(|&b| b == b'\n').enumerate() {
        // Links can touch, as in `[a](https://..)[b](https://..)`. Matching each one on
        // its own keeps a match from running from one link into the next.
        let mut starts: Vec<_> = SCHEME.find_iter(line).map(|m| m.start()).collect();
        starts.push(line.len());
        // Characters counted so far, so a line full of links is only decoded once.
        let (mut counted, mut chars) = (0, 0);
        for range in starts.windows(2) {
            let start = range[0];
            let Some(captures) = pattern.captures(until_unopened_bracket(&line[start..range[1]]))
            else {
                continue;
            };
            if is_commit_hash(&captures[1]) {
                continue;
            }
            chars += String::from_utf8_lossy(&line[counted..start])
                .chars()
                .count();
            counted = start;
            links.push(MovingLink {
                line: index + 1,
                column: chars + 1,
                url: String::from_utf8_lossy(&captures[0]).into_owned(),
            });
        }
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;

    fn links(content: &[u8]) -> Vec<MovingLink> {
        find_moving_links(&link_pattern(&[]).unwrap(), content)
    }

    #[test]
    fn test_reports_line_links_on_a_branch() {
        assert_eq!(
            links(b"intro\nsee https://github.com/asottile/test/blob/main/foo%20bar#L1.\n"),
            [MovingLink {
                line: 2,
                column: 5,
                url: "https://github.com/asottile/test/blob/main/foo%20bar#L1".into(),
            }]
        );
    }

    #[test]
    fn test_reports_every_link_on_a_line() {
        let found = links(
            b"[a](https://github.com/o/r/blob/main/a.rs#L1-L9) [b](https://github.com/o/r/blob/dev/b.rs#L2)",
        );
        let urls: Vec<_> = found.iter().map(|l| l.url.as_str()).collect();
        assert_eq!(
            urls,
            [
                "https://github.com/o/r/blob/main/a.rs#L1-L9",
                "https://github.com/o/r/blob/dev/b.rs#L2",
            ]
        );
    }

    #[test]
    fn test_reports_a_link_touching_one_that_does_not_move() {
        let found = links(
            b"[a](https://github.com/o/r/blob/1234/a.rs)[b](https://github.com/o/r/blob/main/b.rs#L1)",
        );
        assert_eq!(
            found,
            [MovingLink {
                line: 1,
                column: 47,
                url: "https://github.com/o/r/blob/main/b.rs#L1".into(),
            }]
        );
        // The first link names no line, so only the second would be at fault.
        assert_eq!(
            links(
                b"https://github.com/o/r/blob/main/a.rs,https://github.com/o/r/blob/1234/b.rs#L1"
            ),
            []
        );
    }

    #[test]
    fn test_does_not_borrow_the_fragment_of_what_follows() {
        for ok in [
            "[a](https://github.com/o/r/blob/main/a.rs)[b](#L1)",
            "[a](https://github.com/o/r/blob/main/[id]/a.rs)[b](#L1)",
            "[https://github.com/o/r/blob/main/a.rs](#L1)",
            r##"{"a":"https://github.com/o/r/blob/main/a.rs","b":"#L1"}"##,
            "<https://github.com/o/r/blob/main/a.rs>#L1",
        ] {
            assert_eq!(links(ok.as_bytes()), [], "{ok}");
        }
        // Brackets and parentheses in a path are part of the link.
        for path in ["app/(group)/[id]/page.tsx", "notes[old](draft).md"] {
            let url = format!("https://github.com/o/r/blob/main/{path}#L1");
            assert_eq!(links(url.as_bytes())[0].url, url);
            assert_eq!(links(format!("[a]({url})").as_bytes())[0].url, url);
        }
    }

    #[test]
    fn test_ignores_the_case_of_the_scheme_and_host() {
        let found = links(b"HTTPS://GitHub.com/o/r/blob/main/a.rs#L1");
        assert_eq!(found[0].url, "HTTPS://GitHub.com/o/r/blob/main/a.rs#L1");
        let pattern = link_pattern(&["GIT.Example.com".to_string()]).unwrap();
        let content = b"https://git.example.com/o/r/blob/main/a.rs#L1";
        assert_eq!(find_moving_links(&pattern, content).len(), 1);
    }

    #[test]
    fn test_counts_columns_in_characters_across_links() {
        let link = "https://github.com/o/r/blob/main/a.rs#L1";
        let found = links(format!("\u{e9} {link} \u{e9} {link}").as_bytes());
        let columns: Vec<_> = found.iter().map(|l| l.column).collect();
        assert_eq!(columns, [3, 3 + link.len() + 3]);
    }

    #[test]
    fn test_reports_branches_with_slashes_and_hex_like_names() {
        assert_eq!(
            links(b"https://github.com/o/r/blob/feature/x/a.rs#L1").len(),
            1
        );
        // Three characters are too few for an abbreviated hash.
        assert_eq!(links(b"https://github.com/o/r/blob/abc/a.rs#L1").len(), 1);
    }

    #[test]
    fn test_allows_links_that_do_not_move() {
        for ok in [
            // commit hashes, full and abbreviated
            "https://github.com/o/r/blob/1234567890123456789012345678901234567890/a.rs#L1",
            "https://github.com/o/r/blob/1234/a.rs#L1",
            "https://github.com/o/r/blob/ABCDEF0/a.rs#L1",
            // tags
            "https://github.com/o/r/blob/v1.0.0/a.rs#L1",
            // no line number
            "https://github.com/o/r/blob/main/a.rs",
            "https://github.com/o/r/blob/main/README.md#usage",
            // not a link
            "https://github.com/ yes / no ? /blob/main/foo#L1",
            // other hosts, including one that only a `.` wildcard would match
            "https://example.com/o/r/blob/main/a.rs#L1",
            "https://githubxcom/o/r/blob/main/a.rs#L1",
        ] {
            assert_eq!(links(ok.as_bytes()), [], "{ok}");
        }
    }

    #[test]
    fn test_additional_domains() {
        let content = b"https://git.example.com/o/r/blob/main/a.rs#L1\nhttps://github.com/o/r/blob/main/a.rs#L1\n";
        assert_eq!(links(content).len(), 1);
        let pattern = link_pattern(&["git.example.com".to_string()]).unwrap();
        assert_eq!(find_moving_links(&pattern, content).len(), 2);
    }

    #[test]
    fn test_handles_files_that_are_not_utf8() {
        let found = links(b"\xff\xfe https://github.com/o/r/blob/main/\xffa.rs#L1\r\n");
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].line, found[0].column), (1, 4));
    }
}
