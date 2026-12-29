use std::io::IsTerminal;
use std::io::Read;

use crate::hook_options::HookOptions;
use crate::{
    Result,
    git::{Git, is_zero_sha},
};

/// Run the pre-push hook
#[derive(usage_rs::Args)]
pub struct PrePush {
    /// Remote name
    remote: Option<String>,
    /// Remote URL
    url: Option<String>,
    #[usage(flatten)]
    pub(super) hook: HookOptions,
}

#[derive(Debug)]
struct PrePushRefs {
    to: (String, String),
    from: (String, String),
}

impl From<&str> for PrePushRefs {
    fn from(line: &str) -> Self {
        let parts: Vec<&str> = line.split_whitespace().collect();
        PrePushRefs {
            to: (parts[0].to_string(), parts[1].to_string()),
            from: (parts[2].to_string(), parts[3].to_string()),
        }
    }
}

/// Message reminding users of proper stdin format to print if a stdin line is invalid.
const STDIN_FORMAT_REMINDER: &str = concat!(
    "Pre-push stdin, if provided, must be lines in format `<local ref> <local SHA> <remote ref> <remote SHA>`.\n",
    "SHAs must be full-length (40 lowercase hexits for SHA-1, 64 for SHA-256)."
);

/// Check that a string is a valid Git commit long hash (40 or 64 lowercase hexits).
/// This function is only called against the second and fourth parts of an input line,
/// which must be full-length hashes (the first and third can be any commit-like expressions).
fn is_valid_commit_hash(s: &str) -> bool {
    let length_is_valid = s.len() == 40 || s.len() == 64;
    let is_all_lowercase_hexits = s
        .chars()
        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
    length_is_valid && is_all_lowercase_hexits
}

#[derive(Debug, Eq, PartialEq)]
enum RejectionReason {
    Empty,
    NotFourParts,
    FirstHashInvalid,
    SecondHashInvalid,
    BothHashesInvalid,
}

/// Print to stderr a message explaining why a stdin line has been filtered out.
fn print_stdin_rejection_warning(line: &str, reason: RejectionReason) {
    let prefix = format!("Ignoring malformed stdin line \"{line}\"");
    match reason {
        RejectionReason::Empty => eprintln!("Ignoring empty stdin line"),
        RejectionReason::NotFourParts => {
            eprintln!("{prefix}: must be four whitespace-separated parts")
        }
        RejectionReason::FirstHashInvalid => {
            eprintln!("{prefix}: second part must be 40 or 64 lowercase hexits")
        }
        RejectionReason::SecondHashInvalid => {
            eprintln!("{prefix}: fourth part must be 40 or 64 lowercase hexits")
        }
        RejectionReason::BothHashesInvalid => {
            eprintln!("{prefix}: second and fourth parts must be 40 or 64 lowercase hexits")
        }
    }
}

/// Check that a string is a valid four-part stdin line. Return Ok(()) for a pass, Err(RejectionReason)
/// with an error message for a failure.
fn validate_input_line(line: &str) -> Result<(), RejectionReason> {
    let line = line.trim();
    if line.is_empty() {
        return Err(RejectionReason::Empty);
    }
    // Check that the line splits into four parts of which the second and fourth are commit hashes.
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(RejectionReason::NotFourParts);
    }
    let first_hash_is_valid = is_valid_commit_hash(parts[1]);
    let second_hash_is_valid = is_valid_commit_hash(parts[3]);
    if first_hash_is_valid {
        if second_hash_is_valid {
            Ok(())
        } else {
            Err(RejectionReason::SecondHashInvalid)
        }
    } else {
        if second_hash_is_valid {
            Err(RejectionReason::FirstHashInvalid)
        } else {
            Err(RejectionReason::BothHashesInvalid)
        }
    }
}

impl PrePush {
    pub async fn run(mut self) -> Result<()> {
        if self.hook.reads_file_list_from_stdin() {
            return Err(jdx_err::err!(
                "--files0-from - cannot be used with pre-push because the hook reads refs from stdin"
            ));
        }
        self.hook.insert_hook_var(
            "hook_args",
            &format!(
                "{} {}",
                self.remote.as_deref().unwrap_or(""),
                self.url.as_deref().unwrap_or("")
            ),
        );
        // git's ref lines are only used to fill in refs the user did not give.
        // When both are given, don't read stdin: a pipe that stays open (an
        // editor or agent shell, a CI step, a wrapper script) would block the
        // run until it closes.
        let refs_given = self.hook.from_ref.is_some() && self.hook.to_ref.is_some();
        let to_be_updated_refs = if refs_given || std::io::stdin().is_terminal() {
            self.hook.insert_hook_var("hook_stdin", "");
            vec![]
        } else {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input)?;
            self.hook.insert_hook_var("hook_stdin", &input);
            let mut some_line_is_malformed = false;
            // Note: we deliberately keep deletions (local sha all-zeros) in
            // the list. The downstream EMPTY_REF guard in hook.rs detects
            // `to_ref` of all-zeros and short-circuits to an empty file set
            // — dropping deletions here would route them through
            // `files_between_refs(default_branch, "HEAD")` and lint
            // unrelated files.
            let filtered_input = input
                .lines()
                .filter(|line| {
                    let result = validate_input_line(line);
                    match result {
                        Ok(()) => true,
                        Err(reason) => {
                            some_line_is_malformed = true;
                            print_stdin_rejection_warning(line, reason);
                            false
                        }
                    }
                })
                .map(PrePushRefs::from)
                .collect::<Vec<_>>();
            if some_line_is_malformed {
                eprintln!("{STDIN_FORMAT_REMINDER}");
            }
            filtered_input
        };
        trace!("to_be_updated_refs: {to_be_updated_refs:?}");

        let remote = self.remote.as_deref().unwrap_or("origin");
        // Deletions (local sha all-zeros) have nothing to check. Every other
        // ref line is a range of its own, and all of them must be checked.
        let updates = to_be_updated_refs
            .iter()
            .filter(|refs| !is_zero_sha(&refs.to.1))
            .collect::<Vec<_>>();
        let mut fallback = None;
        if self.hook.from_ref.is_none() && self.hook.to_ref.is_none() && updates.len() > 1 {
            let mut ranges = Vec::with_capacity(updates.len());
            for refs in updates {
                ranges.push((range_start(refs, remote, &mut fallback)?, refs.to.1.clone()));
            }
            self.hook.from_ref = Some(ranges[0].0.clone());
            self.hook.to_ref = Some(ranges[0].1.clone());
            self.hook.ref_ranges = ranges;
        } else {
            // A push of deletions only keeps its first line, so the zero
            // `to_ref` short-circuits to an empty file set in hook.rs rather
            // than diffing the default branch against HEAD.
            let primary = updates.first().copied().or(to_be_updated_refs.first());
            if self.hook.from_ref.is_none() {
                self.hook.from_ref = Some(match primary {
                    Some(refs) => range_start(refs, remote, &mut fallback)?,
                    None => fallback_base(remote)?,
                });
            }
            if self.hook.to_ref.is_none() {
                self.hook.to_ref = Some(
                    primary
                        .map(|refs| refs.to.1.clone())
                        .unwrap_or("HEAD".to_string()),
                );
            }
        }
        debug!(
            "from_ref: {}, to_ref: {}, ref_ranges: {:?}",
            self.hook.from_ref.as_ref().unwrap(),
            self.hook.to_ref.as_ref().unwrap(),
            self.hook.ref_ranges
        );

        self.hook.run("pre-push").await
    }
}

/// The start of the range a pushed ref adds to the remote: the remote's
/// current sha, or for a new remote ref, a base from `fallback_base`.
fn range_start(refs: &PrePushRefs, remote: &str, fallback: &mut Option<String>) -> Result<String> {
    if !is_zero_sha(&refs.from.1) {
        return Ok(refs.from.1.clone());
    }
    if fallback.is_none() {
        *fallback = Some(fallback_base(remote)?);
    }
    Ok(fallback.clone().unwrap())
}

/// The base for a ref the remote does not have yet, or for a run without
/// stdin refs: the remote-tracking branch if it exists, then the repository's
/// default branch on the target remote.
fn fallback_base(remote: &str) -> Result<String> {
    let repo = Git::new()?;
    if let Some(rb) = repo.matching_remote_branch(remote)? {
        Ok(rb)
    } else if remote == "origin" {
        Ok(repo.resolve_default_branch())
    } else {
        // resolve_default_branch is internally hardcoded to
        // origin, so for a non-origin remote strip the known
        // origin prefix and rebind onto the actual remote.
        // Use strip_prefix (not rsplit) so multi-segment branch
        // names like "release/v1" are preserved intact.
        let default = repo.resolve_default_branch();
        let bare = default
            .strip_prefix("refs/remotes/origin/")
            .or_else(|| default.strip_prefix("origin/"))
            .unwrap_or(&default);
        Ok(format!("refs/remotes/{remote}/{bare}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA1: &str = "0123456789abcdef0123456789abcdef01234567";
    const SHA1_WITH_UPPERCASE: &str = "A123456789abcdef0123456789abcdef01234567";
    // backtick and lowercase g bookend the range of ASCII lowercase letters a..f
    const SHA1_WITH_BACKTICK: &str = "`123456789abcdef0123456789abcdef01234567";
    const SHA1_WITH_G: &str = "g123456789abcdef0123456789abcdef01234567";
    // slash and colon bookend the range of ASCII digits
    const SHA1_WITH_SLASH: &str = "/123456789abcdef0123456789abcdef01234567";
    const SHA1_WITH_COLON: &str = ":123456789abcdef0123456789abcdef01234567";

    const SHA256: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    const ZERO_SHA1: &str = "0000000000000000000000000000000000000000";
    const OK: Result<(), RejectionReason> = Ok(());

    #[test]
    fn test_accepts_sha1_hash() {
        assert!(is_valid_commit_hash(SHA1));
    }

    #[test]
    fn test_rejects_sha1_hash_with_uppercase() {
        assert!(!is_valid_commit_hash(SHA1_WITH_UPPERCASE));
    }

    #[test]
    fn test_rejects_sha1_hash_with_backtick() {
        assert!(!is_valid_commit_hash(SHA1_WITH_BACKTICK));
    }

    #[test]
    fn test_rejects_sha1_hash_with_g() {
        assert!(!is_valid_commit_hash(SHA1_WITH_G));
    }

    #[test]
    fn test_rejects_sha1_hash_with_slash() {
        assert!(!is_valid_commit_hash(SHA1_WITH_SLASH));
    }

    #[test]
    fn test_rejects_sha1_hash_with_colon() {
        assert!(!is_valid_commit_hash(SHA1_WITH_COLON));
    }

    #[test]
    fn test_accepts_sha256_hash() {
        assert!(is_valid_commit_hash(SHA256));
    }

    #[test]
    fn test_accepts_zero_sha() {
        // Deletions and new branches arrive with an all-zeros sha. These must
        // survive the filter so the EMPTY_REF guard in hook.rs can
        // short-circuit them to an empty file set.
        assert!(is_valid_commit_hash(ZERO_SHA1));
    }

    #[test]
    fn test_rejects_abbreviated_hash() {
        assert!(!is_valid_commit_hash("abc1234"));
    }

    #[test]
    fn test_rejects_uppercase_hash() {
        assert!(!is_valid_commit_hash(&SHA1.to_uppercase()));
    }

    #[test]
    fn test_rejects_non_hex_hash() {
        // Right length, wrong alphabet.
        assert!(!is_valid_commit_hash(&"z".repeat(40)));
    }

    #[test]
    fn test_accepts_well_formed_line() {
        let line = format!("refs/heads/main {SHA1} refs/heads/main {SHA1}");
        assert_eq!(validate_input_line(&line), OK);
    }

    #[test]
    fn test_accepts_deletion_line() {
        // git sends the all-zeros local sha when deleting a remote branch.
        let line = format!("(delete) {ZERO_SHA1} refs/heads/gone {SHA1}");
        assert_eq!(validate_input_line(&line), OK);
    }

    #[test]
    fn test_rejects_line_with_too_few_fields() {
        // The crash case: PrePushRefs::from indexes parts[3] unconditionally,
        // so a short line used to panic instead of being skipped.
        assert_eq!(
            validate_input_line("refs/heads/main"),
            Err(RejectionReason::NotFourParts)
        );
        assert_eq!(
            validate_input_line(&format!("refs/heads/main {SHA1}")),
            Err(RejectionReason::NotFourParts)
        );
        assert_eq!(
            validate_input_line(&format!("refs/heads/main {SHA1} refs/heads/main")),
            Err(RejectionReason::NotFourParts)
        );
    }

    #[test]
    fn test_rejects_line_with_too_many_fields() {
        let line = format!("refs/heads/main {SHA1} refs/heads/main {SHA1} extra");
        assert_eq!(
            validate_input_line(&line),
            Err(RejectionReason::NotFourParts)
        );
    }

    #[test]
    fn test_rejects_line_with_abbreviated_hashes() {
        let first_invalid_line = format!("refs/heads/main abc refs/heads/main {SHA1}");
        let second_invalid_line = format!("refs/heads/main {SHA1} refs/heads/main def");
        let both_invalid_line = "refs/heads/main abc refs/heads/main def";
        assert_eq!(
            validate_input_line(&first_invalid_line),
            Err(RejectionReason::FirstHashInvalid)
        );
        assert_eq!(
            validate_input_line(&second_invalid_line),
            Err(RejectionReason::SecondHashInvalid)
        );
        assert_eq!(
            validate_input_line(both_invalid_line),
            Err(RejectionReason::BothHashesInvalid)
        );
    }

    #[test]
    fn test_rejects_blank_lines() {
        assert_eq!(validate_input_line(""), Err(RejectionReason::Empty));
        assert_eq!(validate_input_line("   "), Err(RejectionReason::Empty));
        assert_eq!(validate_input_line("\t"), Err(RejectionReason::Empty));
    }

    #[test]
    fn test_accepted_lines_are_safe_to_parse() {
        // The filter/map pairing in run() means anything validate_input_line
        // accepts is handed straight to PrePushRefs::from, which indexes
        // parts[0..=3] without bounds checks.
        let line = format!("refs/heads/main {SHA1} refs/heads/main {ZERO_SHA1}");
        assert_eq!(validate_input_line(&line), OK);
        let refs = PrePushRefs::from(line.as_str());
        assert_eq!(refs.to, ("refs/heads/main".to_string(), SHA1.to_string()));
        assert_eq!(
            refs.from,
            ("refs/heads/main".to_string(), ZERO_SHA1.to_string())
        );
    }
}
