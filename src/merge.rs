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
    a.strip_suffix('\n').unwrap_or(a) == b.strip_suffix('\n').unwrap_or(b)
}

fn same_lines(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_line(a, b))
}

/// Whether every line of `lines` is in `other`, in the same order, so that
/// `other` already makes the addition `lines` makes. Blank lines alone match
/// almost any text, so they only count at the start of `other`.
fn contains_addition(other: &[String], lines: &[String]) -> bool {
    if lines.iter().all(|line| line.trim().is_empty()) {
        return other
            .get(..lines.len())
            .is_some_and(|start| same_lines(start, lines));
    }
    let mut rest = other.iter();
    lines.iter().all(|line| rest.any(|o| same_line(o, line)))
}

/// Removes lines that `edit` adds after the lines it replaces when `insertion`,
/// which inserts right after them, adds them too. One of the two keeps them.
/// The caller must apply both, `edit` first.
fn share_addition_after(edit: &mut Hunk, insertion: &mut Hunk) {
    let replaced = edit.end - edit.start;
    let Some(added) = edit.lines.get(replaced..).filter(|added| !added.is_empty()) else {
        return;
    };
    if contains_addition(&insertion.lines, added) {
        edit.lines.truncate(replaced);
    } else if contains_addition(added, &insertion.lines) {
        insertion.lines.clear();
    } else if let Some(shared) = (1..=added.len().min(insertion.lines.len()))
        .rev()
        .find(|n| same_lines(&added[added.len() - n..], &insertion.lines[..*n]))
    {
        edit.lines.truncate(edit.lines.len() - shared);
    }
}

/// Like [`share_addition_after`], for lines added before the lines `edit`
/// replaces. The caller must apply both, `insertion` first.
fn share_addition_before(insertion: &mut Hunk, edit: &mut Hunk) {
    let replaced = edit.end - edit.start;
    let count = edit.lines.len().saturating_sub(replaced);
    if count == 0 {
        return;
    }
    let added = &edit.lines[..count];
    if contains_addition(&insertion.lines, added) {
        edit.lines.drain(..count);
    } else if contains_addition(added, &insertion.lines) {
        insertion.lines.clear();
    } else if let Some(shared) = (1..=count.min(insertion.lines.len()))
        .rev()
        .find(|n| same_lines(&insertion.lines[insertion.lines.len() - n..], &added[..*n]))
    {
        edit.lines.drain(..shared);
    }
}

/// Keeps one copy of an addition both sides made when one of them also
/// changed the line next to it, which puts the addition in the same hunk.
fn share_additions_next_to_edits(fixer_hunks: &mut [Hunk], work_hunks: &mut [Hunk]) {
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
                (false, true) if w.start == f.end => share_addition_after(f, w),
                (false, true) if w.start == f.start => share_addition_before(w, f),
                (true, false) if f.start == w.end => share_addition_after(w, f),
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
            share_additions_next_to_edits(&mut fixer_hunks, &mut work_hunks);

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
            if let Some((_, before_last)) = result.split_last_mut() {
                for line in before_last.iter_mut().filter(|l| !l.ends_with('\n')) {
                    line.push('\n');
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
            (
                "fixer splits the line",
                "a\nb\n",
                "a\nB\nB2\nc\n",
                "a\nb\nc\nd\n",
                "a\nB\nB2\nc\nd\n",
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
                "a\nW\nc\nd\n",
                "a\nW\nc\nd\n",
            ),
            (
                "worktree edits after",
                "a\nb\n",
                "a\nc\nb\n",
                "a\nc\nW\n",
                "a\nc\nW\n",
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
