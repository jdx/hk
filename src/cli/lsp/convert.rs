//! Conversions between hk's results and LSP values: positions in the client's
//! encoding, diagnostics, and text edits.

use std::path::Path;

use serde_json::{Value, json};

/// The unit LSP positions count characters in, negotiated at `initialize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Encoding {
    Utf8,
    Utf16,
    Utf32,
}

impl Encoding {
    /// The client's preferred encoding among those it lists in
    /// `general.positionEncodings`, or UTF-16, which every client supports.
    pub(super) fn negotiate(initialize_params: &Value) -> Self {
        let offered = initialize_params["capabilities"]["general"]["positionEncodings"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        offered
            .iter()
            .filter_map(Value::as_str)
            .find_map(|name| match name {
                "utf-8" => Some(Encoding::Utf8),
                "utf-32" => Some(Encoding::Utf32),
                "utf-16" => Some(Encoding::Utf16),
                _ => None,
            })
            .unwrap_or(Encoding::Utf16)
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Encoding::Utf8 => "utf-8",
            Encoding::Utf16 => "utf-16",
            Encoding::Utf32 => "utf-32",
        }
    }

    fn width(self, text: &str) -> usize {
        match self {
            Encoding::Utf8 => text.len(),
            Encoding::Utf16 => text.chars().map(char::len_utf16).sum(),
            Encoding::Utf32 => text.chars().count(),
        }
    }
}

/// The lines of `text` without their terminators. A text that ends with a
/// newline has an empty last line, as LSP counts lines.
fn lines(text: &str) -> Vec<&str> {
    text.split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect()
}

/// The LSP position of byte `offset` in `text`.
#[cfg(test)]
fn position_at(text: &str, offset: usize, encoding: Encoding) -> Value {
    let offset = offset.min(text.len());
    let before = &text[..offset];
    let line = before.matches('\n').count();
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let character = encoding.width(&text[line_start..offset]);
    json!({"line": line, "character": character})
}

/// The LSP position of a 1-based `line` and `column` that a tool reported,
/// counting the column in characters. Column 0 (or none) is the line's start.
/// Positions past the end of the file or line are clamped to it.
fn reported_position(lines: &[&str], line: u64, column: u64, encoding: Encoding) -> (usize, usize) {
    let last = lines.len().saturating_sub(1);
    let line = (line.saturating_sub(1) as usize).min(last);
    let text = lines.get(line).copied().unwrap_or_default();
    let prefix: String = text
        .chars()
        .take(column.saturating_sub(1) as usize)
        .collect();
    (line, encoding.width(&prefix))
}

fn line_end(lines: &[&str], line: usize, encoding: Encoding) -> usize {
    encoding.width(lines.get(line).copied().unwrap_or_default())
}

/// LSP severity: 1 error, 2 warning, 3 information, 4 hint.
fn severity(severity: &str) -> u8 {
    match severity {
        "error" => 1,
        "warning" => 2,
        "note" => 3,
        _ => 4,
    }
}

/// An hk diagnostic (as in `--format json` output) as an LSP diagnostic,
/// with positions in `text`, the file's saved contents.
pub(super) fn diagnostic(diagnostic: &Value, text: &str, encoding: Encoding) -> Value {
    let lines = lines(text);
    let start = &diagnostic["range"]["start"];
    let end = &diagnostic["range"]["end"];
    let (range_start, range_end) = match start["line"].as_u64() {
        None => ((0, 0), (0, line_end(&lines, 0, encoding))),
        Some(line) => {
            let column = start["column"].as_u64().unwrap_or(0);
            let start = reported_position(&lines, line, column, encoding);
            let end = match end["line"].as_u64() {
                Some(end_line) => reported_position(
                    &lines,
                    end_line,
                    end["column"].as_u64().unwrap_or(0),
                    encoding,
                ),
                // Without a column the finding is about the whole line.
                None if column == 0 => (start.0, line_end(&lines, start.0, encoding)),
                None => start,
            };
            (start, end.max(start))
        }
    };
    let mut lsp = json!({
        "range": {
            "start": {"line": range_start.0, "character": range_start.1},
            "end": {"line": range_end.0, "character": range_end.1},
        },
        "severity": severity(diagnostic["severity"].as_str().unwrap_or("error")),
        "source": diagnostic["tool"].as_str().unwrap_or("hk"),
        "message": diagnostic["message"].as_str().unwrap_or_default(),
    });
    if let Some(rule) = diagnostic["rule"].as_str() {
        lsp["code"] = json!(rule);
        if let Some(url) = diagnostic["help_url"].as_str() {
            lsp["codeDescription"] = json!({"href": url});
        }
    }
    lsp
}

/// Most characters of a failed step's output carried in its diagnostic.
const MAX_FAILURE_MESSAGE_CHARS: usize = 4000;

/// A diagnostic on the first line for a step that failed without reporting
/// a finding in this file, carrying the step's output.
pub(super) fn failed_step(step: &Value, text: &str, encoding: Encoding) -> Value {
    let name = step["name"].as_str().unwrap_or("step");
    let output = step["output"].as_str().unwrap_or_default().trim();
    let mut message = format!("hk: step `{name}` failed");
    if !output.is_empty() {
        message.push_str(":\n");
        message.extend(output.chars().take(MAX_FAILURE_MESSAGE_CHARS));
        if output.chars().count() > MAX_FAILURE_MESSAGE_CHARS {
            message.push_str("\n…");
        }
    }
    let allowed = step["failure_allowed"].as_bool().unwrap_or(false);
    let lines = lines(text);
    json!({
        "range": {
            "start": {"line": 0, "character": 0},
            "end": {"line": 0, "character": line_end(&lines, 0, encoding)},
        },
        "severity": if allowed { 2 } else { 1 },
        "source": "hk",
        "code": name,
        "message": message,
    })
}

/// Whether a diagnostic's `path` (relative to `base`, the directory hk ran
/// in, or absolute) names `file`. A diagnostic without a path is about the
/// file that was checked.
pub(super) fn names_file(diagnostic: &Value, base: &Path, file: &Path) -> bool {
    let Some(path) = diagnostic["path"].as_str() else {
        return true;
    };
    let path = Path::new(path);
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    path == file || path.canonicalize().is_ok_and(|path| path == file)
}

/// The lines of `text` with their terminators: `\r\n`, `\n` and `\r` each end
/// a line, as in LSP.
fn lsp_lines(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        let end = match bytes[i] {
            b'\r' if bytes.get(i + 1) == Some(&b'\n') => i + 2,
            b'\r' | b'\n' => i + 1,
            _ => {
                i += 1;
                continue;
            }
        };
        lines.push(&text[start..end]);
        start = end;
        i = end;
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// The text edits that turn `old` into `new`, each replacing whole lines.
pub(super) fn text_edits(old: &str, new: &str, encoding: Encoding) -> Vec<Value> {
    // Lines with their terminators, split as LSP counts lines, and diffed as
    // they are, so diff ranges and positions agree.
    let old_lines = lsp_lines(old);
    let new_lines = lsp_lines(new);
    let ops = similar::capture_diff_slices(similar::Algorithm::Myers, &old_lines, &new_lines);
    // The position where line `line` of `old` starts. Past the last line of
    // a text that does not end with a newline, that is the end of the text.
    let line_start = |line: usize| -> Value {
        match line.checked_sub(1).map(|last| old_lines[last]) {
            Some(last) if line == old_lines.len() && !last.ends_with(['\n', '\r']) => {
                json!({"line": line - 1, "character": encoding.width(last)})
            }
            _ => json!({"line": line, "character": 0}),
        }
    };
    // Adjacent changed hunks become one edit, so no two edits touch.
    let mut changes: Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> = Vec::new();
    for op in &ops {
        if matches!(op.tag(), similar::DiffTag::Equal) {
            continue;
        }
        let (old_range, new_range) = (op.old_range(), op.new_range());
        match changes.last_mut() {
            Some((old, new)) if old.end == old_range.start && new.end == new_range.start => {
                old.end = old_range.end;
                new.end = new_range.end;
            }
            _ => changes.push((old_range, new_range)),
        }
    }
    changes
        .into_iter()
        .map(|(old_range, new_range)| {
            json!({
                "range": {
                    "start": line_start(old_range.start),
                    "end": line_start(old_range.end),
                },
                "newText": new_lines[new_range].concat(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` with `edits` applied, as a client would, assuming UTF-8 positions.
    fn apply(text: &str, edits: &[Value]) -> String {
        let offset = |position: &Value| {
            let line = position["line"].as_u64().unwrap() as usize;
            let character = position["character"].as_u64().unwrap() as usize;
            let start: usize = text.split_inclusive('\n').take(line).map(str::len).sum();
            start + character
        };
        let mut result = text.to_string();
        for edit in edits.iter().rev() {
            let start = offset(&edit["range"]["start"]);
            let end = offset(&edit["range"]["end"]);
            result.replace_range(start..end, edit["newText"].as_str().unwrap());
        }
        result
    }

    #[test]
    fn negotiates_the_first_supported_encoding_or_utf16() {
        let params =
            json!({"capabilities": {"general": {"positionEncodings": ["utf-32", "utf-8"]}}});
        assert_eq!(Encoding::negotiate(&params), Encoding::Utf32);
        assert_eq!(Encoding::negotiate(&json!({})), Encoding::Utf16);
    }

    #[test]
    fn positions_count_in_the_negotiated_unit() {
        let text = "a\n😀b";
        let offset = text.find('b').unwrap();
        assert_eq!(
            position_at(text, offset, Encoding::Utf8),
            json!({"line": 1, "character": 4})
        );
        assert_eq!(
            position_at(text, offset, Encoding::Utf16),
            json!({"line": 1, "character": 2})
        );
        assert_eq!(
            position_at(text, offset, Encoding::Utf32),
            json!({"line": 1, "character": 1})
        );
    }

    #[test]
    fn edits_replace_only_changed_lines() {
        for (old, new) in [
            ("a\nb\nc\n", "a\nB\nc\n"),
            ("a\nb\nc\n", "a\nc\n"),
            ("a\nb", "a\nb\n"),
            ("a\nb\n", "x\na\nb\ny\n"),
            ("one\r\ntwo\r\n", "one\r\n2\r\n"),
            ("", "new\n"),
            ("old\n", ""),
        ] {
            let edits = text_edits(old, new, Encoding::Utf8);
            assert_eq!(apply(old, &edits), new, "{old:?} -> {new:?}");
        }
        let edits = text_edits("a\nb\nc\n", "a\nB\nc\n", Encoding::Utf16);
        assert_eq!(
            edits,
            vec![json!({
                "range": {"start": {"line": 1, "character": 0}, "end": {"line": 2, "character": 0}},
                "newText": "B\n",
            })]
        );
        assert!(text_edits("same\n", "same\n", Encoding::Utf16).is_empty());
    }

    #[test]
    fn diagnostics_map_one_based_columns_in_characters() {
        let text = "fn é() {}\nlet x = 1;\n";
        let hk = json!({
            "step": "lint",
            "tool": "linter",
            "severity": "warning",
            "message": "bad",
            "path": "a.rs",
            "range": {"start": {"line": 1, "column": 5}},
            "rule": "R1",
            "help_url": "https://example.com/R1",
        });
        let lsp = diagnostic(&hk, text, Encoding::Utf8);
        assert_eq!(
            lsp,
            json!({
                "range": {
                    "start": {"line": 0, "character": 5},
                    "end": {"line": 0, "character": 5},
                },
                "severity": 2,
                "source": "linter",
                "message": "bad",
                "code": "R1",
                "codeDescription": {"href": "https://example.com/R1"},
            })
        );
    }

    #[test]
    fn diagnostics_without_a_column_cover_their_line() {
        let text = "first\nsecond line\n";
        let hk = json!({
            "tool": "t", "severity": "note", "message": "m",
            "range": {"start": {"line": 2, "column": 0}},
        });
        let lsp = diagnostic(&hk, text, Encoding::Utf16);
        assert_eq!(
            lsp["range"],
            json!({"start": {"line": 1, "character": 0}, "end": {"line": 1, "character": 11}})
        );
        assert_eq!(lsp["severity"], 3);
        // Past the end of the file: clamped to the last line.
        let hk = json!({"tool": "t", "severity": "help", "message": "m",
            "range": {"start": {"line": 99, "column": 99}}});
        let lsp = diagnostic(&hk, text, Encoding::Utf16);
        assert_eq!(lsp["range"]["start"], json!({"line": 2, "character": 0}));
        assert_eq!(lsp["severity"], 4);
    }

    #[test]
    fn a_failed_step_carries_its_output() {
        let step = json!({"name": "lint", "status": "failed", "output": "boom\n"});
        let lsp = failed_step(&step, "x\n", Encoding::Utf16);
        assert_eq!(lsp["message"], "hk: step `lint` failed:\nboom");
        assert_eq!(lsp["severity"], 1);
        assert_eq!(lsp["code"], "lint");
        let step = json!({"name": "lint", "status": "failed", "failure_allowed": true});
        let lsp = failed_step(&step, "", Encoding::Utf16);
        assert_eq!(lsp["message"], "hk: step `lint` failed");
        assert_eq!(lsp["severity"], 2);
    }

    #[test]
    fn diagnostic_paths_resolve_against_the_run_directory() {
        let base = Path::new("/repo");
        let file = Path::new("/repo/src/a.rs");
        assert!(names_file(&json!({"path": "src/a.rs"}), base, file));
        assert!(names_file(&json!({"path": "/repo/src/a.rs"}), base, file));
        assert!(names_file(&json!({}), base, file));
        assert!(!names_file(&json!({"path": "a.rs"}), base, file));
    }

    #[test]
    fn edits_at_the_end_of_text_without_a_final_newline_end_on_its_last_line() {
        let old = "a\n😀b";
        let edits = text_edits(old, "a\n😀c", Encoding::Utf16);
        assert_eq!(
            edits,
            [json!({
                "range": {
                    "start": {"line": 1, "character": 0},
                    "end": {"line": 1, "character": 3},
                },
                "newText": "😀c",
            })]
        );
        let edits = text_edits(old, "a\n😀c", Encoding::Utf8);
        assert_eq!(apply(old, &edits), "a\n😀c");
    }

    #[test]
    fn carriage_returns_end_lines_as_in_lsp() {
        assert_eq!(lsp_lines("a\rb\r\nc\nd"), ["a\r", "b\r\n", "c\n", "d"]);
        let edits = text_edits("a\rb\rc\n", "a\rB\rc\n", Encoding::Utf16);
        assert_eq!(
            edits,
            [json!({
                "range": {
                    "start": {"line": 1, "character": 0},
                    "end": {"line": 2, "character": 0},
                },
                "newText": "B\r",
            })]
        );
    }
}
