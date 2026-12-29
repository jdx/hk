use similar::TextDiff;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HunkSource {
    Fixer,
    Worktree,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub start: usize, // inclusive line index in base
    pub end: usize,   // exclusive line index in base
    pub lines: Vec<String>,
    pub source: HunkSource,
}

/// Compute line-based diff hunks of `other` relative to `base` using LCS.
pub fn diff_hunks(base: &str, other: &str, source: HunkSource) -> Vec<Hunk> {
    if base == other {
        return vec![];
    }
    let a: Vec<&str> = base.split_inclusive('\n').collect();
    let b: Vec<&str> = other.split_inclusive('\n').collect();
    let n = a.len();
    let m = b.len();
    // LCS DP
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    // Walk to build change regions
    let mut i = 0usize;
    let mut j = 0usize;
    let mut hunks: Vec<Hunk> = vec![];
    let mut cur_start: Option<usize> = None;
    let mut cur_lines: Vec<String> = vec![];
    while i < n && j < m {
        if a[i] == b[j] {
            if let Some(start) = cur_start.take() {
                hunks.push(Hunk {
                    start,
                    end: i,
                    lines: cur_lines.clone(),
                    source,
                });
                cur_lines.clear();
            }
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            // deletion in other -> part of changed region
            if cur_start.is_none() {
                cur_start = Some(i);
            }
            i += 1;
        } else {
            // insertion from other
            if cur_start.is_none() {
                cur_start = Some(i);
            }
            cur_lines.push(b[j].to_string());
            j += 1;
        }
    }
    if let Some(start) = cur_start.take() {
        // consume remaining insertions
        while j < m {
            cur_lines.push(b[j].to_string());
            j += 1;
        }
        hunks.push(Hunk {
            start,
            end: i,
            lines: cur_lines,
            source,
        });
    } else if j < m {
        // pure tail insertion at end
        hunks.push(Hunk {
            start: n,
            end: n,
            lines: b[j..].iter().map(|s| (*s).to_string()).collect(),
            source,
        });
    } else if i < n {
        // pure tail deletion: other is shorter than base, loop exited with j == m
        // after a matching line reset cur_start to None
        hunks.push(Hunk {
            start: i,
            end: n,
            lines: vec![],
            source,
        });
    }
    hunks
}

/// Whether `fixer` and `worktree` change the same lines of `base`, or insert
/// lines at the same place, so that [`three_way_merge_hunks`] would drop one
/// of the changes.
pub fn hunks_overlap(base: &str, fixer: &str, worktree: &str) -> bool {
    let fixer_hunks = diff_hunks(base, fixer, HunkSource::Fixer);
    let work_hunks = diff_hunks(base, worktree, HunkSource::Worktree);
    fixer_hunks.iter().any(|f| {
        work_hunks
            .iter()
            .any(|w| f.start == w.start || (f.start < w.end && w.start < f.end))
    })
}

/// Whether two lines are equal, whatever ends them: the last line of a file
/// may have no newline.
fn same_line(a: &str, b: &str) -> bool {
    fn text(line: &str) -> &str {
        line.strip_suffix("\r\n")
            .or_else(|| line.strip_suffix('\n'))
            .unwrap_or(line)
    }
    text(a) == text(b)
}

fn same_lines(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_line(a, b))
}

fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
        .collect()
}

fn has_words(line: &str) -> bool {
    !words(line).is_empty()
}

/// Whether a hunk that changes the lines `replaced` into `edited` and `added`
/// edits the first and adds the second. Nothing in a hunk says which of its
/// lines are which, so this needs evidence, and is false when it is not clear:
///
/// - `edited` must look like `replaced`, and more so than `added` does.
/// - No text of `added` may come from `replaced`, as when a formatter splits
///   `f() {}` into `f() {` and `}`. Only the words of a line count here, since
///   a formatter may also add punctuation, unless it has none. It may change
///   the case of words too.
fn is_addition(replaced: &[&str], edited: &[String], added: &[String]) -> bool {
    // Comparing long texts by character is slow
    const MAX_COMPARED: usize = 10_000;
    let squash = |text: &str| -> String { text.split_whitespace().collect() };
    let replaced = replaced.concat().to_lowercase();
    let replaced_words = words(&replaced);
    let replaced = squash(&replaced);
    let from_replaced = |line: &String| {
        let line = &line.to_lowercase();
        let words = words(line);
        if words.is_empty() {
            let line = squash(line);
            !line.is_empty() && replaced.contains(&line)
        } else {
            replaced_words.windows(words.len()).any(|w| w == words)
        }
    };
    if !added.iter().any(|line| has_words(line)) || added.iter().any(from_replaced) {
        return false;
    }
    let (edited, added) = (squash(&edited.concat()), squash(&added.concat()));
    if replaced.len() + edited.len() + added.len() > MAX_COMPARED {
        return false;
    }
    let likeness =
        |text: &str| TextDiff::from_chars(replaced.as_str(), text.to_lowercase().as_str()).ratio();
    let edited = likeness(&edited);
    edited >= 0.5 && edited > likeness(&added)
}

/// Whether every line of `lines` is in `other`, in the same order, so that
/// `other` already makes the addition `lines` makes. Blank lines and brackets
/// alone match almost any text, so they only count at the start of `other`.
fn contains_addition(other: &[String], lines: &[String]) -> bool {
    if !lines.iter().any(|line| has_words(line)) {
        return other
            .get(..lines.len())
            .is_some_and(|start| same_lines(start, lines));
    }
    let mut rest = other.iter();
    lines.iter().all(|line| rest.any(|o| same_line(o, line)))
}

/// Keeps one copy when the lines `edit` adds after the lines it replaces and
/// those of `insertion`, right after them, are the same addition: one of them
/// contains the other. Additions that only share some lines are left alone.
/// The caller must apply both, `edit` first.
fn share_addition_after(base: &[&str], edit: &mut Hunk, insertion: &mut Hunk) {
    let replaced = edit.end - edit.start;
    if edit.lines.len() <= replaced {
        return;
    }
    let (edited, added) = edit.lines.split_at(replaced);
    if !is_addition(&base[edit.start..edit.end], edited, added) {
        return;
    }
    if contains_addition(&insertion.lines, added) {
        edit.lines.truncate(replaced);
    } else if insertion.lines.iter().any(|line| has_words(line))
        && contains_addition(added, &insertion.lines)
    {
        insertion.lines.clear();
    }
}

/// Like [`share_addition_after`], for lines added before the lines `edit`
/// replaces. The caller must apply both, `insertion` first. Returns whether it
/// is clear which lines `edit` adds.
fn share_addition_before(base: &[&str], insertion: &mut Hunk, edit: &mut Hunk) -> bool {
    let replaced = edit.end - edit.start;
    let count = edit.lines.len().saturating_sub(replaced);
    let (added, edited) = edit.lines.split_at(count);
    if !is_addition(&base[edit.start..edit.end], edited, added) {
        return false;
    }
    if contains_addition(&insertion.lines, added) {
        edit.lines.drain(..count);
    } else if insertion.lines.iter().any(|line| has_words(line))
        && contains_addition(added, &insertion.lines)
    {
        insertion.lines.clear();
    }
    true
}

/// Keeps one copy of an addition both sides made when one of them also
/// changed the line next to it, which puts the addition in the same hunk.
fn share_additions_next_to_edits(base: &[&str], fixer_hunks: &mut [Hunk], work_hunks: &mut [Hunk]) {
    let inserts = |h: &Hunk| h.start == h.end;
    for f in fixer_hunks {
        // The merge drops a fixer hunk that overlaps a worktree one, so lines
        // must not be left to it.
        if !inserts(f)
            && work_hunks
                .iter()
                .any(|w| f.start < w.end && w.start < f.end)
        {
            continue;
        }
        for w in work_hunks.iter_mut() {
            match (inserts(f), inserts(w)) {
                (false, true) if w.start == f.end => share_addition_after(base, f, w),
                (false, true) if w.start == f.start => {
                    share_addition_before(base, w, f);
                }
                // When both have a line, and it is not clear that both added
                // it, applying both could repeat it: the worktree wins.
                (true, false)
                    if f.start == w.start
                        && !share_addition_before(base, f, w)
                        && f.lines
                            .iter()
                            .any(|l| w.lines.iter().any(|o| same_line(l, o))) =>
                {
                    f.lines.clear();
                }
                (true, false) if f.start == w.end => share_addition_after(base, w, f),
                _ => {}
            }
        }
    }
}

/// Merge fixer and worktree hunks with preference to Worktree on overlap.
///
/// Lines both insert at the same place are kept from both, except when one
/// insertion contains the other: then only the longer one is applied, since
/// both made the same addition. At the end of the file the fixer's lines come
/// first, so that lines appended in the worktree stay last.
pub fn three_way_merge_hunks(base: &str, fixer: Option<&str>, worktree: Option<&str>) -> String {
    match (fixer, worktree) {
        (None, None) => base.to_string(),
        (Some(f), None) => f.to_string(),
        (None, Some(w)) => w.to_string(),
        (Some(f), Some(w)) => {
            // If worktree hasn't changed relative to base, prefer fixer entirely
            if w == base {
                return f.to_string();
            }
            let a: Vec<&str> = base.split_inclusive('\n').collect();
            let mut result: Vec<String> = Vec::new();
            let mut idx = 0usize;
            let mut fi = 0usize;
            let mut wi = 0usize;
            let mut fixer_hunks = diff_hunks(base, f, HunkSource::Fixer);
            let mut work_hunks = diff_hunks(base, w, HunkSource::Worktree);
            share_additions_next_to_edits(&a, &mut fixer_hunks, &mut work_hunks);

            while fi < fixer_hunks.len() || wi < work_hunks.len() {
                while fi < fixer_hunks.len() && fixer_hunks[fi].start < idx {
                    // A worktree hunk may consume only the front of a fixer
                    // deletion. Keep the unconsumed tail deletion instead of
                    // dropping the whole hunk.
                    if fixer_hunks[fi].lines.is_empty() && fixer_hunks[fi].end > idx {
                        fixer_hunks[fi].start = idx;
                        break;
                    }
                    fi += 1;
                }
                while wi < work_hunks.len() && work_hunks[wi].start < idx {
                    wi += 1;
                }
                if fi >= fixer_hunks.len() && wi >= work_hunks.len() {
                    break;
                }

                let fh = fixer_hunks.get(fi);
                let wh = work_hunks.get(wi);

                let both_insert = matches!((fh, wh), (Some(fh), Some(wh))
                    if fh.start == wh.start && fh.start == fh.end && wh.start == wh.end);
                if both_insert && let (Some(fh), Some(wh)) = (fh, wh) {
                    if contains_addition(&wh.lines, &fh.lines) {
                        fi += 1;
                        continue;
                    }
                    if contains_addition(&fh.lines, &wh.lines) {
                        wi += 1;
                        continue;
                    }
                }

                // Choose next hunk to apply; if overlapping, prefer worktree
                let take_worktree = match (fh, wh) {
                    (Some(fh), Some(_)) if both_insert && fh.start == a.len() => false,
                    // Lines inserted before a line the worktree edited do not
                    // overlap the edit. If the worktree deleted the line, what
                    // the fixer put before it may belong to it, so they do.
                    (Some(fh), Some(wh))
                        if fh.start == fh.end
                            && fh.start == wh.start
                            && wh.start < wh.end
                            && !wh.lines.is_empty() =>
                    {
                        false
                    }
                    (Some(fh), Some(wh)) => {
                        wh.start < fh.end && fh.start < wh.end || wh.start <= fh.start
                    }
                    (None, Some(_)) => true,
                    (Some(_), None) => false,
                    (None, None) => false,
                };
                let (start, end, lines) = if take_worktree {
                    let h = wh.unwrap();
                    (h.start, h.end, h.lines.clone())
                } else {
                    let h = fh.unwrap();
                    (h.start, h.end, h.lines.clone())
                };

                // Append unchanged region up to start
                if idx < start {
                    result.extend(a[idx..start].iter().map(|s| (*s).to_string()));
                }
                // Apply chosen hunk
                result.extend(lines);
                idx = end;

                // Advance consumed hunk indices. If overlapping, skip any hunks fully covered by idx.
                if take_worktree {
                    wi += 1;
                } else {
                    fi += 1;
                }
            }
            // Tail unchanged
            if idx < a.len() {
                result.extend(a[idx..].iter().map(|s| (*s).to_string()));
            }
            // A last line without a newline may now have lines after it
            let newline = match result.iter().find(|line| line.ends_with('\n')) {
                Some(line) if line.ends_with("\r\n") => "\r\n",
                _ => "\n",
            };
            if let Some((_, before_last)) = result.split_last_mut() {
                for line in before_last.iter_mut().filter(|l| !l.ends_with('\n')) {
                    line.push_str(newline);
                }
            }
            result.concat()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{HunkSource, diff_hunks, hunks_overlap, three_way_merge_hunks};

    #[test]
    fn overlap_is_detected_only_on_the_same_lines() {
        let base = "a\nb\nc\n";
        assert!(!hunks_overlap(base, "A\nb\nc\n", "a\nb\nC\n"));
        assert!(hunks_overlap(base, "a\nB\nc\n", "a\nb2\nc\n"));
        // Insertions at the same place
        assert!(hunks_overlap(base, "a\nx\nb\nc\n", "a\ny\nb\nc\n"));
        assert!(!hunks_overlap(base, base, "a\nb\nC\n"));
    }

    #[test]
    fn merge_applies_an_addition_both_sides_made_once() {
        // (name, base, fixer, worktree, merged)
        let cases = [
            (
                "at the end",
                "a\nb\n",
                "a\nb\nc\n",
                "a\nb\nc\nd\n",
                "a\nb\nc\nd\n",
            ),
            (
                "mid-file",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nc\nd\nb\n",
                "a\nc\nd\nb\n",
            ),
            (
                "not first",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nx\nc\nd\nb\n",
                "a\nx\nc\nd\nb\n",
            ),
            (
                "interleaved",
                "a\n",
                "a\nc\ne\n",
                "a\nc\nd\ne\n",
                "a\nc\nd\ne\n",
            ),
            (
                "fixer adds more",
                "a\nb\n",
                "a\nc\nd\nb\n",
                "a\nc\nb\n",
                "a\nc\nd\nb\n",
            ),
            ("identical", "a\nb\n", "a\nc\nb\n", "a\nc\nb\n", "a\nc\nb\n"),
            ("empty base", "", "c\n", "c\nd\n", "c\nd\n"),
            (
                "with another fixer change",
                "a\nb\n",
                "A\nb\nc\n",
                "a\nb\nc\nd\n",
                "A\nb\nc\nd\n",
            ),
        ];
        for (name, base, fixer, work, merged) in cases {
            assert_eq!(
                three_way_merge_hunks(base, Some(fixer), Some(work)),
                merged,
                "{name}"
            );
        }
    }

    #[test]
    fn merge_shares_an_addition_next_to_an_edited_line() {
        // (name, base, fixer, worktree, merged)
        let cases = [
            (
                "fixer edits before",
                "a\nb\n",
                "a\nB\nc\n",
                "a\nb\nc\nd\n",
                "a\nB\nc\nd\n",
            ),
            (
                "fixer adds more",
                "a\nb\n",
                "a\nB\nc\nd\n",
                "a\nb\nc\n",
                "a\nB\nc\nd\n",
            ),
            // Neither addition contains the other, so both stay whole
            (
                "partly shared after",
                "a\nb\n",
                "a\nB\nc\nx\n",
                "a\nb\nx\nd\n",
                "a\nB\nc\nx\nx\nd\n",
            ),
            (
                "partly shared before",
                "a\nb\n",
                "a\nx\nc\nB\n",
                "a\nd\nx\nb\n",
                "a\nd\nx\nx\nc\nB\n",
            ),
            (
                "fixer edits after",
                "a\nb\n",
                "a\nc\nB\n",
                "a\nd\nc\nb\n",
                "a\nd\nc\nB\n",
            ),
            (
                "worktree edits before",
                "a\nb\n",
                "a\nb\nc\n",
                "a\nb!\nc\nd\n",
                "a\nb!\nc\nd\n",
            ),
            (
                "worktree edits after",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nc\nb!\n",
                "a\nc\nb!\n",
            ),
            // Either of the fixer's lines may be the edited one
            (
                "the last line is the edit",
                "a\nb;;\n",
                "a\nc\nb;\n",
                "a\nb;;\nb;\n",
                "a\nc\nb;\nb;\n",
            ),
            (
                "the first line is the edit",
                "a\nb;;\n",
                "a\nb;\nc\n",
                "a\nb;\nb;;\n",
                "a\nb;\nb;\nc\n",
            ),
            (
                "neither line looks like the replaced one",
                "a\nold\n",
                "a\nc\nx\n",
                "a\nold\nx\n",
                "a\nc\nx\nx\n",
            ),
            (
                "a likely edit and a likely addition",
                "a\nversion = 1\n",
                "a\nversion = 2\nimport c\n",
                "a\nversion = 1\nimport c\nimport d\n",
                "a\nversion = 2\nimport c\nimport d\n",
            ),
            (
                "an addition that is only part of a replaced word",
                "a\nuser_name = 1\n",
                "a\nuser_name = 2\nname();\n",
                "a\nuser_name = 1\nname();\nd\n",
                "a\nuser_name = 2\nname();\nd\n",
            ),
            // Not an addition by the fixer: the worktree's line stays
            (
                "only an edit",
                "a\nb;;\n",
                "a\nb;\n",
                "a\nb;;\nb;\n",
                "a\nb;\nb;\n",
            ),
            (
                "different additions",
                "a\nb\n",
                "a\nB\nf {\n}\n",
                "a\nb\ng {\n}\n",
                "a\nB\nf {\n}\ng {\n}\n",
            ),
            // The fixer hunk overlaps a worktree edit and is dropped
            (
                "dropped fixer hunk",
                "a\nb\nx\n",
                "a\nB\nX\nc\n",
                "a\nW\nx\nc\n",
                "a\nW\nx\nc\n",
            ),
        ];
        for (name, base, fixer, work, merged) in cases {
            assert_eq!(
                three_way_merge_hunks(base, Some(fixer), Some(work)),
                merged,
                "{name}"
            );
        }
    }

    #[test]
    fn merge_keeps_every_line_when_an_edit_splits_a_line() {
        // (name, base, fixer, worktree, merged)
        let cases = [
            (
                "the fixer's bracket stays",
                "f() {}\n",
                "f() {\n}\n",
                "f() {}\ng() {\n}\n",
                "f() {\n}\ng() {\n}\n",
            ),
            (
                "the worktree's bracket stays",
                "f(x)\n",
                "f(\n  x,\n)\n",
                "f(x)\n)\n",
                "f(\n  x,\n)\n)\n",
            ),
            (
                "the worktree's statement stays",
                "a; b;\n",
                "a;\nb;\n",
                "a; b;\nb;\n",
                "a;\nb;\nb;\n",
            ),
            (
                "the worktree splits",
                "a; b;\n",
                "a; b;\nb;\n",
                "a;\nb;\n",
                "a;\nb;\nb;\n",
            ),
            (
                "the fixer splits and adds punctuation",
                "long_statement(); b()\n",
                "long_statement();\nb();\n",
                "long_statement(); b()\nb();\n",
                "long_statement();\nb();\nb();\n",
            ),
            (
                "the worktree splits and adds punctuation",
                "long_statement(); b()\n",
                "long_statement(); b()\nb();\n",
                "long_statement();\nb();\n",
                "long_statement();\nb();\nb();\n",
            ),
            (
                "the fixer splits and adds a statement",
                "f() {}\n",
                "f() {\n}\nfoo();\n",
                "f() {}\ng() {\n}\nfoo();\n",
                "f() {\n}\nfoo();\ng() {\n}\nfoo();\n",
            ),
            (
                "the fixer splits and changes case",
                "SELECT long_column FROM t; insert into u values (1)\n",
                "SELECT long_column FROM t;\nINSERT INTO u VALUES (1);\n",
                "SELECT long_column FROM t; insert into u values (1)\nINSERT INTO u VALUES (1);\n",
                "SELECT long_column FROM t;\nINSERT INTO u VALUES (1);\nINSERT INTO u VALUES (1);\n",
            ),
            (
                "the worktree splits and changes case",
                "SELECT long_column FROM t; insert into u values (1)\n",
                "SELECT long_column FROM t; insert into u values (1)\nINSERT INTO u VALUES (1);\n",
                "SELECT long_column FROM t;\nINSERT INTO u VALUES (1);\n",
                "SELECT long_column FROM t;\nINSERT INTO u VALUES (1);\nINSERT INTO u VALUES (1);\n",
            ),
            (
                "added brackets",
                "if (x) y\n",
                "if (x) {\n  y\n}\n",
                "if (x) y\n}\n",
                "if (x) {\n  y\n}\n}\n",
            ),
            (
                "inserted before",
                "a; b;\n",
                "a;\nb;\n",
                "a;\na; b;\n",
                "a;\na;\nb;\n",
            ),
        ];
        for (name, base, fixer, work, merged) in cases {
            assert_eq!(
                three_way_merge_hunks(base, Some(fixer), Some(work)),
                merged,
                "{name}"
            );
        }
    }

    #[test]
    fn merge_keeps_fixer_lines_inserted_before_a_worktree_edit() {
        // (name, base, fixer, worktree, merged)
        let cases = [
            (
                "only an edit",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nb!\n",
                "a\nc\nb!\n",
            ),
            (
                "the fixer adds more",
                "a\nb\n",
                "a\nc\nd\nb\n",
                "a\nc\nb!\n",
                "a\nc\nd\nb!\n",
            ),
            (
                "the worktree adds more",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nc\nd\nb!\n",
                "a\nc\nd\nb!\n",
            ),
            (
                "different additions",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nd\nb!\n",
                "a\nc\nd\nb!\n",
            ),
            // Unclear which line the worktree edited: its lines win
            (
                "unclear edit",
                "a\nold\n",
                "a\nc\nold\n",
                "a\nc\nx\n",
                "a\nc\nx\n",
            ),
            (
                "edited to the same line",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nc\n",
                "a\nc\n",
            ),
            ("deleted line", "a\nb\n", "a\n# about b\nb\n", "a\n", "a\n"),
        ];
        for (name, base, fixer, work, merged) in cases {
            assert_eq!(
                three_way_merge_hunks(base, Some(fixer), Some(work)),
                merged,
                "{name}"
            );
        }
    }

    #[test]
    fn merge_keeps_crlf_line_endings() {
        let base = "a\r\n";
        for (fixer, work, merged) in [
            ("a\r\nc", "a\r\nd\r\n", "a\r\nc\r\nd\r\n"),
            ("a\r\nc", "a\r\nc\r\nd\r\n", "a\r\nc\r\nd\r\n"),
        ] {
            assert_eq!(three_way_merge_hunks(base, Some(fixer), Some(work)), merged);
        }
    }

    #[test]
    fn merge_does_not_join_lines_without_a_final_newline() {
        // (name, base, fixer, worktree, merged)
        let cases = [
            ("different additions", "a\n", "a\nc", "a\nd\n", "a\nc\nd\n"),
            ("shared addition", "a\n", "a\nc", "a\nc\nd\n", "a\nc\nd\n"),
            ("fixer removes the newline", "a\n", "a", "a\nd\n", "a\nd\n"),
            ("no newline at the end", "a\n", "a\nc\n", "a\nd", "a\nc\nd"),
        ];
        for (name, base, fixer, work, merged) in cases {
            assert_eq!(
                three_way_merge_hunks(base, Some(fixer), Some(work)),
                merged,
                "{name}"
            );
        }
    }

    #[test]
    fn merge_keeps_different_additions_from_both_sides() {
        // (name, base, fixer, worktree, merged)
        let cases = [
            ("at the end", "a\n", "a\nc\n", "a\nd\n", "a\nc\nd\n"),
            (
                "mid-file",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nd\nb\n",
                "a\nd\nc\nb\n",
            ),
            (
                "sharing only some lines",
                "a\n",
                "a\nf {\n}\n",
                "a\ng {\n}\n",
                "a\nf {\n}\ng {\n}\n",
            ),
            (
                "a blank line inside the other addition",
                "a\nb\n",
                "a\n\nb\n",
                "a\nc\n\nd\nb\n",
                "a\nc\n\nd\n\nb\n",
            ),
        ];
        for (name, base, fixer, work, merged) in cases {
            assert_eq!(
                three_way_merge_hunks(base, Some(fixer), Some(work)),
                merged,
                "{name}"
            );
        }
    }

    #[test]
    fn prefer_worktree_when_conflict() {
        let base = "fn f() { 1 }\n";
        let fixer = Some("fn f() { 1; }\n");
        let work = Some("fn f(){return 2}\n");
        let merged = three_way_merge_hunks(base, fixer, work);
        assert!(merged.contains("return 2"));
    }

    #[test]
    fn take_fixer_when_no_worktree_change() {
        let base = "a\n";
        let fixer = Some("a;\n");
        let work = Some("a\n");
        let merged = three_way_merge_hunks(base, fixer, work);
        assert_eq!(merged, "a;\n");
    }

    #[test]
    fn diff_produces_hunks() {
        let base = "a\nb\nc\n";
        let other = "a\nB\nc\nd\n";
        let hunks = diff_hunks(base, other, HunkSource::Fixer);
        assert_eq!(hunks.len(), 2);
        assert_eq!(hunks[0].start, 1);
        assert!(hunks[0].lines.join("").contains("B"));
    }

    #[test]
    fn diff_emits_pure_tail_deletion_hunk() {
        // Regression test for issue #929: trailing-line removals were lost when the
        // LCS walk consumed `other` entirely and exited with cur_start == None.
        let base = "a\nb\nc\nd\n";
        let other = "a\nb\n";
        let hunks = diff_hunks(base, other, HunkSource::Fixer);
        assert_eq!(hunks.len(), 1);
        assert_eq!(hunks[0].start, 2);
        assert_eq!(hunks[0].end, 4);
        assert!(hunks[0].lines.is_empty());
    }

    #[test]
    fn diff_handles_tail_deletion_following_mismatch() {
        // Regression guard for issue #929: when the only non-LCS region is a
        // mismatch-then-tail-deletion, the existing `cur_start == Some` branch
        // already captures the deletion because the loop exits with `i == n`.
        // (`j` can only reach `m` via match, which resets cur_start to None;
        // inserts cannot advance `j` from `m-1` to `m`.)
        let base = "a\nb\nc\nd\n";
        let other = "a\nX\n";
        let hunks = diff_hunks(base, other, HunkSource::Fixer);
        assert_eq!(hunks.len(), 1);
        assert_eq!(hunks[0].start, 1);
        assert_eq!(hunks[0].end, 4);
        assert_eq!(hunks[0].lines, vec!["X\n".to_string()]);
    }

    #[test]
    fn merge_preserves_fixer_tail_deletion_with_middle_worktree_change() {
        // Regression test for issue #929: fixer removes trailing blank lines while
        // the worktree has an unrelated change in the middle. The fixer's tail
        // deletion must survive the three-way merge.
        let base = "name: my-app\nversion: 1.0\ndeps:\n  flask\n\n\n";
        let fixer = Some("name: my-app\nversion: 1.0\ndeps:\n  flask\n");
        let work = Some("name: my-app\nversion: 2.0\ndeps:\n  flask\n\n\n");
        let merged = three_way_merge_hunks(base, fixer, work);
        assert_eq!(merged, "name: my-app\nversion: 2.0\ndeps:\n  flask\n");
    }

    #[test]
    fn merge_preserves_fixer_tail_deletion_when_worktree_overlaps_start() {
        // Regression test for discussion #988: the worktree edit overlaps the
        // start of a fixer tail deletion, but the rest of the deletion still
        // needs to be applied.
        let base = "l1 STAGED\nl2\nl3\nl4\nl5\n";
        let fixer = Some("l1 STAGED\nl2\n");
        let work = Some("l1 STAGED\nl2\nl3 UNSTAGED\nl4\nl5\n");
        let merged = three_way_merge_hunks(base, fixer, work);
        assert_eq!(merged, "l1 STAGED\nl2\nl3 UNSTAGED\n");
    }
}
