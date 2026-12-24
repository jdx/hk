//! Reading `.gitattributes` through `git check-attr`.

use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{LazyLock, Mutex};

/// The value of one attribute for each file, in the order given: `set`,
/// `unset`, `unspecified` or the assigned value. `None` for a file git can't
/// answer for (no git, not in a repository).
///
/// git rejects the whole query if any path is outside the repository, so on
/// failure each file is asked about on its own.
pub(crate) fn check_attr(attr: &str, files: &[&Path]) -> Vec<Option<Vec<u8>>> {
    if files.is_empty() {
        return vec![];
    }
    if let Some(values) = check_attr_batch(attr, files) {
        return values.into_iter().map(Some).collect();
    }
    files
        .iter()
        .map(|f| check_attr_batch(attr, &[f]).and_then(|v| v.into_iter().next()))
        .collect()
}

fn check_attr_batch(attr: &str, files: &[&Path]) -> Option<Vec<Vec<u8>>> {
    let mut child = Command::new("git")
        .args(["check-attr", "-z", "--stdin", attr])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut input = Vec::new();
    for f in files {
        input.extend_from_slice(f.as_os_str().as_encoded_bytes());
        input.push(0);
    }
    // Write from a thread so a large output can't deadlock against the input.
    let mut stdin = child.stdin.take()?;
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let output = child.wait_with_output().ok()?;
    writer.join().ok()?.ok()?;
    if !output.status.success() {
        return None;
    }
    let values = parse_check_attr(&output.stdout);
    (values.len() == files.len()).then_some(values)
}

/// Parses `git check-attr -z` output (`<path> NUL <attr> NUL <value> NUL`
/// per file, in input order) into the values.
fn parse_check_attr(stdout: &[u8]) -> Vec<Vec<u8>> {
    let fields: Vec<&[u8]> = stdout.split(|&b| b == 0).collect();
    fields
        .as_chunks::<3>()
        .0
        .iter()
        .map(|[_, _, value]| value.to_vec())
        .collect()
}

/// Whether each file asked about so far is generated.
static GENERATED: LazyLock<Mutex<HashMap<PathBuf, bool>>> = LazyLock::new(Default::default);

/// Forget the memoized answers, for when `.gitattributes` may have changed on
/// disk: stashing swaps unstaged edits out of the working tree.
pub(crate) fn forget_generated() {
    GENERATED.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// Drop the files that `.gitattributes` marks `linguist-generated`. A file git
/// can't answer for is kept.
///
/// Answers are memoized, and the lock is held while asking git so that steps
/// filtering the same files at once share one query.
pub(crate) fn retain_not_generated(files: &mut Vec<PathBuf>) {
    let mut cache = GENERATED.lock().unwrap_or_else(|e| e.into_inner());
    let unknown: Vec<&Path> = files
        .iter()
        .filter(|f| !cache.contains_key(*f))
        .map(PathBuf::as_path)
        .collect();
    let values = check_attr("linguist-generated", &unknown);
    for (file, value) in unknown.into_iter().zip(values) {
        let generated = value.is_some_and(|v| v == b"set" || v == b"true");
        cache.insert(file.to_path_buf(), generated);
    }
    files.retain(|f| !cache.get(f).copied().unwrap_or(false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_values_in_order() {
        let out = b"a\0linguist-generated\0set\0b\0linguist-generated\0unspecified\0";
        assert_eq!(
            parse_check_attr(out),
            vec![b"set".to_vec(), b"unspecified".to_vec()]
        );
    }
}
