use crate::{Result, step::DiagnosticFormat};
use indexmap::{IndexMap, IndexSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

mod text;
pub mod uri;

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Note,
    Help,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub line: u64,
    pub column: u64,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Range {
    pub start: Position,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Position>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DiagnosticFix {
    pub replacement: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct Diagnostic {
    pub step: String,
    pub tool: String,
    pub severity: Severity,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<Range>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help_url: Option<String>,
    /// The rule's short title, such as an advisory's summary, when the tool reports one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_title: Option<String>,
    /// A score from 0.0 to 10.0 (a CVSS base score, usually) that GitHub code scanning
    /// ranks a security finding by, kept as the decimal string the tool reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security_severity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<DiagnosticFix>,
}

#[derive(Debug, Default)]
pub struct ParseResult {
    pub diagnostics: Vec<Diagnostic>,
    pub warnings: Vec<String>,
}

#[cfg(test)]
pub fn parse(format: DiagnosticFormat, step: &str, tool: &str, output: &str) -> ParseResult {
    parse_with_default(format, step, tool, output, None)
}

/// Like [`parse`], but `default_severity` is used (instead of `error`) for `gcc` findings
/// whose line carries no severity word.
pub fn parse_with_default(
    format: DiagnosticFormat,
    step: &str,
    tool: &str,
    output: &str,
    default_severity: Option<Severity>,
) -> ParseResult {
    let mut result = parse_as_printed(format, step, tool, output, default_severity);
    relativize_paths(format, &mut result.diagnostics);
    dedup(&mut result.diagnostics);
    result
}

/// The text of a command's output to parse with `format`.
///
/// A SARIF log or an ESLint report is a single JSON document that a tool prints
/// on stdout, so anything it logs on stderr would make the combined output
/// invalid. Those formats read stdout alone when it holds a whole report, and
/// the combined output otherwise, as for a tool that prints its report on
/// stderr. Every other format reads the combined output.
pub fn parsed_text<'a>(format: DiagnosticFormat, stdout: &'a str, combined: &'a str) -> &'a str {
    if is_report(format, stdout) {
        stdout
    } else {
        combined
    }
}

/// Whether `text` is a whole report in a single-document `format`.
pub fn is_report(format: DiagnosticFormat, text: &str) -> bool {
    match format {
        DiagnosticFormat::Sarif => serde_json::from_str::<Value>(text)
            .is_ok_and(|log| log.get("runs").is_some_and(Value::is_array)),
        DiagnosticFormat::EslintJson => serde_json::from_str::<Vec<Value>>(text)
            .is_ok_and(|files| files.iter().all(|file| file.get("messages").is_some())),
        _ => false,
    }
}

/// Whether `text` is a whole report in a single-document `format` that also
/// says what the tool found, as a `check` that exits non-zero must print.
///
/// Stricter than [`is_report`], which only picks the stream to parse. A SARIF
/// run leaves `results` out, or null, when it carries no analysis results, so
/// every run must have a `results` array, and every ESLint file a `messages`
/// array. Anything else would parse to no findings without a warning.
pub fn reports_findings(format: DiagnosticFormat, text: &str) -> bool {
    let all_arrays = |items: &[Value], key: &str| {
        items
            .iter()
            .all(|item| item.get(key).is_some_and(Value::is_array))
    };
    match format {
        DiagnosticFormat::Sarif => serde_json::from_str::<Value>(text).is_ok_and(|log| {
            log.get("runs")
                .and_then(Value::as_array)
                .is_some_and(|runs| all_arrays(runs, "results"))
        }),
        DiagnosticFormat::EslintJson => serde_json::from_str::<Vec<Value>>(text)
            .is_ok_and(|files| all_arrays(&files, "messages")),
        _ => false,
    }
}

/// What a single-document `format` calls its report, or `None` for a format
/// read line by line.
///
/// A tool with such a format prints the document whether or not it has findings,
/// so one that exits non-zero without it did not finish, and its findings are
/// unknown. Line-based output has no such marker: a failure with nothing parsed
/// may be a finding the parser does not recognize.
pub fn single_document_name(format: DiagnosticFormat) -> Option<&'static str> {
    match format {
        DiagnosticFormat::Sarif => Some("a SARIF log"),
        DiagnosticFormat::EslintJson => Some("an ESLint JSON report"),
        _ => None,
    }
}

/// [`parse_with_default`] with paths as the tool printed them.
fn parse_as_printed(
    format: DiagnosticFormat,
    step: &str,
    tool: &str,
    output: &str,
    default_severity: Option<Severity>,
) -> ParseResult {
    // Text formats can arrive colored (cargo_check forces color when hk's output has it);
    // escapes would hide the shapes the parsers look for.
    let plain = console::strip_ansi_codes(output);
    let text = plain.as_ref();
    match format {
        DiagnosticFormat::Sarif => parse_sarif(step, tool, output),
        DiagnosticFormat::CargoJson => parse_cargo(step, tool, output),
        DiagnosticFormat::EslintJson => parse_eslint(step, tool, output),
        DiagnosticFormat::Gcc => parse_gcc(
            step,
            tool,
            output,
            default_severity.unwrap_or(Severity::Error),
            RuleStyle::Brackets,
        ),
        DiagnosticFormat::GccParen => parse_gcc(
            step,
            tool,
            text,
            default_severity.unwrap_or(Severity::Error),
            RuleStyle::Parentheses,
        ),
        DiagnosticFormat::Rustc => text::finish(text::parse_rustc(step, tool, text)),
        DiagnosticFormat::Rustfmt => text::finish(text::parse_rustfmt(step, tool, text)),
        DiagnosticFormat::Stylish => text::finish(text::parse_stylish(step, tool, text)),
        DiagnosticFormat::Tsc => text::finish(text::parse_tsc(step, tool, text)),
        DiagnosticFormat::Shellcheck => text::finish(text::parse_shellcheck(step, tool, text)),
        DiagnosticFormat::Pyright => text::finish(text::parse_pyright(step, tool, text)),
        DiagnosticFormat::Biome => text::finish(text::parse_biome(step, tool, text)),
    }
}

fn dedup(diagnostics: &mut Vec<Diagnostic>) {
    let mut seen = IndexSet::new();
    diagnostics.retain(|diagnostic| seen.insert(diagnostic.clone()));
}

/// Make the absolute paths of a SARIF log's findings, which tools often give as
/// `file:` URIs, relative to the repository root. Paths outside it stay
/// absolute. Runs after [`rebase_paths`], which leaves absolute paths alone, so
/// the step's directory is never prefixed to a path made relative here.
fn relativize_paths(format: DiagnosticFormat, diagnostics: &mut [Diagnostic]) {
    if format != DiagnosticFormat::Sarif {
        return;
    }
    for path in diagnostics.iter_mut().filter_map(|d| d.path.as_mut()) {
        if let Some(relative) = uri::repo_relative(Path::new(path.as_str())) {
            *path = relative.to_string_lossy().into_owned();
            if cfg!(windows) {
                *path = path.replace('\\', "/");
            }
        }
    }
}

/// Parse several commands' output, each run in its own directory, into one result.
///
/// Tools print paths relative to the directory they ran in, so each segment is
/// parsed on its own and its paths are rebased onto the repository root with
/// [`rebase_paths`].
pub fn parse_segments<'a>(
    format: DiagnosticFormat,
    step: &str,
    tool: &str,
    segments: impl IntoIterator<Item = (Option<&'a str>, &'a str)>,
    default_severity: Option<Severity>,
) -> ParseResult {
    let mut merged = ParseResult::default();
    for (dir, output) in segments {
        let mut parsed = parse_as_printed(format, step, tool, output, default_severity.clone());
        if let Some(dir) = dir {
            rebase_paths(format, &mut parsed.diagnostics, dir);
        }
        relativize_paths(format, &mut parsed.diagnostics);
        merged.diagnostics.append(&mut parsed.diagnostics);
        merged.warnings.append(&mut parsed.warnings);
    }
    dedup(&mut merged.diagnostics);
    merged
}

/// Escape control characters so tool-provided text cannot drive the terminal.
fn sanitize(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

/// Render diagnostics as `path:line:col: severity: message [rule]` lines for terminal output.
pub fn render_text(diagnostics: &[Diagnostic]) -> String {
    let mut out = String::new();
    for d in diagnostics {
        if let Some(path) = &d.path {
            out.push_str(&sanitize(path));
            if let Some(range) = &d.range {
                out.push_str(&format!(":{}:{}", range.start.line, range.start.column));
            }
            out.push_str(": ");
        }
        let severity = match d.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
            Severity::Help => "help",
        };
        out.push_str(severity);
        out.push_str(": ");
        out.push_str(&sanitize(
            &d.message.split_whitespace().collect::<Vec<_>>().join(" "),
        ));
        if let Some(rule) = &d.rule {
            out.push_str(&format!(" [{}]", sanitize(rule)));
        }
        out.push('\n');
    }
    out
}

/// Make diagnostic paths relative to the repository root.
///
/// `dir` is the directory, relative to the repository root, the tool ran in.
/// Relative paths are prefixed with it and lexically normalized (`./` and
/// `..` segments resolved, `\` treated as a separator). SARIF names files by
/// URI, so off Windows a `\` in its paths is part of a file name and is kept.
/// Absolute paths, Windows drive paths and URIs with a scheme are left alone.
pub fn rebase_paths(format: DiagnosticFormat, diagnostics: &mut [Diagnostic], dir: &str) {
    let backslash_separates = cfg!(windows) || format != DiagnosticFormat::Sarif;
    let dir = dir.replace('\\', "/");
    if Path::new(&dir).is_absolute() || dir.starts_with('/') {
        // The directory, which exists since the command ran in it, is
        // placed in the repository once (through a symlink, if need be).
        // A path that stays inside is rebased onto that as for a relative
        // `dir`, so `../shared/a.py` printed in `/repo/svc/api` names
        // `svc/shared/a.py`. Any other path is joined to the directory and
        // resolved, then made relative to the root when it lands inside
        // (`../repo/a.py` printed next to the repository); paths outside
        // the repository stay absolute.
        let dir_in_repo = uri::repo_relative(Path::new(&dir))
            .map(|relative| normalize(&relative.to_string_lossy().replace('\\', "/")));
        for path in diagnostics.iter_mut().flat_map(|diagnostic| {
            let fix = diagnostic.fix.as_mut().and_then(|fix| fix.path.as_mut());
            diagnostic.path.as_mut().into_iter().chain(fix)
        }) {
            if path.is_empty() || is_absolute_like(path, backslash_separates) {
                continue;
            }
            if let Some(dir_in_repo) = &dir_in_repo {
                let rebased = rebase(dir_in_repo, path, backslash_separates);
                if rebased != ".." && !rebased.starts_with("../") {
                    *path = rebased;
                    continue;
                }
            }
            let relative = if backslash_separates {
                path.replace('\\', "/")
            } else {
                path.clone()
            };
            let joined = resolve_absolute(&format!("{dir}/{relative}"));
            let joined = uri::repo_relative(&joined)
                .unwrap_or(joined)
                .to_string_lossy()
                .into_owned();
            // Only where `\` separates directories: in a SARIF path on
            // Unix it is part of a file name.
            *path = if backslash_separates {
                joined.replace('\\', "/")
            } else {
                joined
            };
        }
        return;
    }
    let dir = normalize(&dir);
    if dir.is_empty() {
        return;
    }
    for diagnostic in diagnostics {
        if let Some(path) = &mut diagnostic.path {
            *path = rebase(&dir, path, backslash_separates);
        }
        if let Some(path) = diagnostic.fix.as_mut().and_then(|fix| fix.path.as_mut()) {
            *path = rebase(&dir, path, backslash_separates);
        }
    }
}

fn is_absolute_like(path: &str, backslash_separates: bool) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/')
        || (backslash_separates && path.starts_with('\\'))
        // `C:\x` or `C:/x`
        || (bytes.len() > 1 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
            && matches!(bytes.get(2), Some(b'/' | b'\\')))
        // URIs such as `file:///x`
        || path.contains("://")
}

fn rebase(dir: &str, path: &str, backslash_separates: bool) -> String {
    if path.is_empty() || is_absolute_like(path, backslash_separates) {
        return path.to_string();
    }
    if backslash_separates {
        normalize(&format!("{dir}/{}", path.replace('\\', "/")))
    } else {
        normalize(&format!("{dir}/{path}"))
    }
}

/// Lexically resolve `.` and `..` in an absolute path; `..` at the root stays
/// at the root.
fn resolve_absolute(path: &str) -> std::path::PathBuf {
    let mut resolved = std::path::PathBuf::new();
    for component in Path::new(path).components() {
        match component {
            std::path::Component::ParentDir => {
                resolved.pop();
            }
            std::path::Component::CurDir => {}
            component => resolved.push(component),
        }
    }
    resolved
}

/// Lexically resolve `.` and `..`; a leading `..` that escapes the root is kept.
fn normalize(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|last| *last != "..") {
                    parts.pop();
                } else {
                    parts.push("..");
                }
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

fn severity(value: &str) -> Severity {
    match value.to_ascii_lowercase().as_str() {
        "warning" | "warn" | "1" => Severity::Warning,
        // cppcheck's `style`, `performance`, `portability` and `information` findings are
        // advice, not defects, so they rank below its `error` and `warning`.
        "note" | "info" | "information" | "style" | "performance" | "portability" | "3" => {
            Severity::Note
        }
        "help" | "4" => Severity::Help,
        _ => Severity::Error,
    }
}

fn position(line: Option<u64>, column: Option<u64>) -> Option<Position> {
    line.map(|line| Position {
        line,
        column: column.unwrap_or(1),
    })
}

fn parse_cargo(step: &str, tool: &str, output: &str) -> ParseResult {
    let mut parsed = ParseResult::default();
    for (index, line) in output.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(err) => {
                parsed
                    .warnings
                    .push(format!("line {} is not Cargo JSON: {err}", index + 1));
                continue;
            }
        };
        if value.get("reason").and_then(Value::as_str) != Some("compiler-message") {
            continue;
        }
        let Some(message) = value.get("message") else {
            continue;
        };
        let span = message
            .get("spans")
            .and_then(Value::as_array)
            .and_then(|spans| {
                spans
                    .iter()
                    .find(|span| span.get("is_primary").and_then(Value::as_bool) == Some(true))
                    .or_else(|| spans.first())
            });
        parsed.diagnostics.push(Diagnostic {
            step: step.to_string(),
            tool: tool.to_string(),
            severity: severity(
                message
                    .get("level")
                    .and_then(Value::as_str)
                    .unwrap_or("error"),
            ),
            message: message
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("compiler diagnostic")
                .to_string(),
            path: span
                .and_then(|span| span.get("file_name"))
                .and_then(Value::as_str)
                .map(str::to_string),
            range: span.and_then(|span| {
                Some(Range {
                    start: position(
                        span.get("line_start").and_then(Value::as_u64),
                        span.get("column_start").and_then(Value::as_u64),
                    )?,
                    end: position(
                        span.get("line_end").and_then(Value::as_u64),
                        span.get("column_end").and_then(Value::as_u64),
                    ),
                })
            }),
            rule: message
                .get("code")
                .and_then(|code| code.get("code"))
                .and_then(Value::as_str)
                .map(str::to_string),
            help_url: None,
            rule_title: None,
            security_severity: None,
            fix: None,
        });
    }
    parsed
}

fn parse_eslint(step: &str, tool: &str, output: &str) -> ParseResult {
    let mut parsed = ParseResult::default();
    let files: Vec<Value> = match serde_json::from_str(output) {
        Ok(files) => files,
        Err(err) => {
            parsed.warnings.push(format!("invalid ESLint JSON: {err}"));
            return parsed;
        }
    };
    for file in files {
        let path = file
            .get("filePath")
            .and_then(Value::as_str)
            .map(str::to_string);
        for message in file
            .get("messages")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            parsed.diagnostics.push(Diagnostic {
                step: step.to_string(),
                tool: tool.to_string(),
                severity: severity(
                    &message
                        .get("severity")
                        .and_then(Value::as_u64)
                        .unwrap_or(2)
                        .to_string(),
                ),
                message: message
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("ESLint diagnostic")
                    .to_string(),
                path: path.clone(),
                range: position(
                    message.get("line").and_then(Value::as_u64),
                    message.get("column").and_then(Value::as_u64),
                )
                .map(|start| Range {
                    start,
                    end: position(
                        message.get("endLine").and_then(Value::as_u64),
                        message.get("endColumn").and_then(Value::as_u64),
                    ),
                }),
                rule: message
                    .get("ruleId")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                help_url: None,
                rule_title: None,
                security_severity: None,
                fix: message.get("fix").map(|fix| DiagnosticFix {
                    replacement: fix
                        .get("text")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                    path: path.clone(),
                    range: None,
                }),
            });
        }
    }
    parsed
}

/// Where a `gcc`-style line puts its rule.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleStyle {
    /// `message [rule]`, as gcc, mypy and flake8 print.
    Brackets,
    /// `message (rule)`, as golangci-lint and staticcheck print. The lines below such a finding
    /// are a source excerpt, not more of the message, so they are not appended to it.
    Parentheses,
}

/// Parses `path:line[:column]: [severity:] message [rule]` lines.
///
/// Beyond the classic GCC shape, this is deliberately tolerant of the way other
/// tools print the same thing, without reading anything ambiguous:
///
/// - a line without a severity word is an `error`, except that a `rule-name: message` finding
///   gets `default_severity` when the step sets `diagnostic_severity`;
/// - the column is optional (`path:line: message`, as mypy and buildifier print);
/// - go vet's `vet: ` prefix is ignored, and `# package` header lines (also
///   `path:1: : # package`, as golangci-lint prints) are skipped, but not
///   preprocessor lines such as `#define X`;
/// - a message continues over the following lines only until a blank line or a
///   recognizable summary line, so trailing summaries never reach the last finding;
/// - with [`RuleStyle::Parentheses`], the rule is a trailing `(rule)` and following lines
///   never continue the message.
fn parse_gcc(
    step: &str,
    tool: &str,
    output: &str,
    default_severity: Severity,
    style: RuleStyle,
) -> ParseResult {
    let rule_pattern = match style {
        RuleStyle::Brackets => r"(?:\s+\[([^\]]+)\](?:\s+\[\d+\])?)?$",
        RuleStyle::Parentheses => r"(?:\s+\(([\w./:-]+)\))?$",
    };
    // cppcheck's `--template={severity}` also prints `style`, `performance`, `portability` and
    // `information`. They are read as severities only for cppcheck: from another tool,
    // `path:1: style: message` is a rule-prefixed finding whose rule stays in the message.
    let levels = if tool == "cppcheck" {
        "error|warning|note|help|style|performance|portability|information"
    } else {
        "error|warning|note|help"
    };
    let with_column = regex::Regex::new(&format!(
        r"^(.*?):(\d+):(\d+):\s*(?:({levels}):\s*)?(.*?){rule_pattern}"
    ))
    .expect("valid GCC diagnostic regex");
    // Without a column the finding is easy to confuse with source text that clang-format
    // and gcc print under a finding, so the path must be one token (no whitespace,
    // which also keeps indented sub-locations continuation lines), must not be a URL
    // (`http://x:80: y`), and must not start a comment (`//note:12: text`).
    let without_column = regex::Regex::new(&format!(
        r"^(\S+?):(\d+):\s+(?:({levels}):\s*)?([^\s:].*?){rule_pattern}"
    ))
    .expect("valid column-less diagnostic regex");
    // docutils (rstcheck) prints `path:line: (LEVEL/n) message` without quoting the path. The
    // level marker is distinctive enough to accept paths with spaces, which `without_column`
    // rejects.
    let docutils =
        regex::Regex::new(r"^(\S.*?):(\d+): (\((?:DEBUG|INFO|WARNING|ERROR|SEVERE)/\d\) .*)$")
            .expect("valid docutils diagnostic regex");
    // `diagnostic_severity` applies only to findings shaped `rule-name: message`; any other
    // line without a severity word (for example `syntax error`) stays an error.
    let rule_prefixed = regex::Regex::new(r"^[A-Za-z_][\w.-]*:\s").expect("valid rule regex");
    // Only go vet's prefix is stripped: any other `word: ` may be the start of a path.
    let tool_prefix = regex::Regex::new(r"^vet: (\S)").expect("valid prefix regex");
    // `# example.com/m`, `# [example.com/m]`, `# example.com/m [example.com/m.test]`
    let header = regex::Regex::new(r"^(?:\S+:\d+:\s*:\s*)?# \[?([\w.~/-]+)\]?(?: \[[\w.~/-]+\])?$")
        .expect("valid header regex");
    let is_header = |line: &str| {
        header.captures(line).is_some_and(|c| {
            !matches!(
                &c[1],
                "include"
                    | "include_next"
                    | "import"
                    | "define"
                    | "undef"
                    | "if"
                    | "ifdef"
                    | "ifndef"
                    | "elif"
                    | "else"
                    | "endif"
                    | "pragma"
                    | "error"
                    | "warning"
                    | "line"
            )
        })
    };
    let summary = regex::Regex::new(concat!(
        r"^(?:",
        // `Found 3 errors in 2 files`, `3 issues:`, `1 error generated.`
        r"(?:Found )?\d+ (?:errors?|issues?|warnings?|problems?)\b",
        // cpplint: `Done processing x.cc`, `Total errors found: 4`
        r"|Done processing\b|Total (?:errors?|issues?|warnings?)\b.*: \d+$",
        // sorbet: `Errors: 2`
        r"|Errors: \d+$",
        // rstcheck: `Error! Issues detected.`
        r"|Error! Issues detected\.$",
        // buildifier: `BUILD.bazel # reformat`
        r"|\S.* # reformat$",
        // timestamped log lines, such as ktlint's WARN line
        r"|\d{1,2}:\d{2}:\d{2}[.,]\d+\s",
        r")"
    ))
    .expect("valid summary regex");

    let locate = |line: &str| -> Option<Diagnostic> {
        let line = match tool_prefix.captures(line) {
            Some(prefix) => &line[prefix.get(1).map_or(0, |m| m.start())..],
            None => line,
        };
        let (path, row, column, level, message, rule) = if let Some(c) = with_column.captures(line)
        {
            (
                c[1].to_string(),
                c[2].to_string(),
                c[3].parse().unwrap_or(1),
                c.get(4),
                c[5].to_string(),
                c.get(6),
            )
        } else if let Some(c) = without_column.captures(line) {
            let path = &c[1];
            if path.contains("://") || path.starts_with("//") || path.starts_with("/*") {
                return None;
            }
            (
                c[1].to_string(),
                c[2].to_string(),
                1,
                c.get(3),
                c[4].to_string(),
                c.get(5),
            )
        } else {
            let c = docutils.captures(line)?;
            (
                c[1].to_string(),
                c[2].to_string(),
                1,
                None,
                c[3].to_string(),
                None,
            )
        };
        // `[*]` marks an auto-fixable finding (rumdl); it is not a rule name.
        let rule = rule
            .map(|value| value.as_str())
            .filter(|value| *value != "*")
            .map(str::to_string);
        Some(Diagnostic {
            step: step.to_string(),
            tool: tool.to_string(),
            severity: level.map_or_else(
                || {
                    if rule_prefixed.is_match(&message) {
                        default_severity.clone()
                    } else {
                        Severity::Error
                    }
                },
                |value| severity(value.as_str()),
            ),
            message,
            path: Some(path),
            range: Some(Range {
                start: Position {
                    // SARIF positions are 1-based; cpplint prints line 0 for file-level findings.
                    line: row.parse().unwrap_or(1).max(1),
                    column: u64::max(column, 1),
                },
                end: None,
            }),
            rule,
            help_url: None,
            rule_title: None,
            security_severity: None,
            fix: None,
        })
    };

    let mut parsed = ParseResult::default();
    // True while the last finding may still take continuation lines.
    let mut open = false;
    for line in output.lines() {
        if line.trim().is_empty() {
            open = false;
        } else if let Some(diagnostic) = locate(line) {
            parsed.diagnostics.push(diagnostic);
            open = true;
        } else if is_header(line) || summary.is_match(line) {
            open = false;
        } else if open && style == RuleStyle::Brackets {
            if let Some(previous) = parsed.diagnostics.last_mut() {
                previous.message.push('\n');
                previous.message.push_str(line);
            }
        } else if parsed.diagnostics.is_empty() {
            parsed
                .warnings
                .push(format!("unrecognized GCC diagnostic: {line}"));
        }
    }
    parsed
}

fn parse_sarif(step: &str, tool: &str, output: &str) -> ParseResult {
    let mut parsed = ParseResult::default();
    let value: Value = match serde_json::from_str(output) {
        Ok(value) => value,
        Err(err) => {
            parsed.warnings.push(format!("invalid SARIF: {err}"));
            return parsed;
        }
    };
    for run in value
        .get("runs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for result in run
            .get("results")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let physical = result.pointer("/locations/0/physicalLocation");
            let region = physical.and_then(|location| location.get("region"));
            let rule = sarif_rule(run, result);
            parsed.diagnostics.push(Diagnostic {
                step: step.to_string(),
                tool: tool.to_string(),
                severity: severity(
                    result
                        .get("level")
                        .and_then(Value::as_str)
                        .unwrap_or("error"),
                ),
                message: result
                    .pointer("/message/text")
                    .and_then(Value::as_str)
                    .unwrap_or("SARIF diagnostic")
                    .to_string(),
                path: physical.and_then(|location| {
                    uri::diagnostic_path(&location["artifactLocation"], &run["originalUriBaseIds"])
                }),
                range: region.and_then(|region| {
                    Some(Range {
                        start: position(
                            region.get("startLine").and_then(Value::as_u64),
                            region.get("startColumn").and_then(Value::as_u64),
                        )?,
                        end: position(
                            region.get("endLine").and_then(Value::as_u64),
                            region.get("endColumn").and_then(Value::as_u64),
                        ),
                    })
                }),
                rule: sarif_rule_id(result)
                    .or_else(|| rule.and_then(|rule| rule.get("id")?.as_str()))
                    .map(str::to_string),
                // `helpUri` belongs to the rule. Reports that hk 2.15 and earlier wrote have
                // it on the result, and hk's report keeps a rule-less result's link in its
                // properties.
                help_url: [Some(result), result.get("properties"), rule]
                    .into_iter()
                    .flatten()
                    .find_map(|value| non_empty(value.get("helpUri")?)),
                rule_title: rule
                    .and_then(|rule| non_empty(rule.pointer("/shortDescription/text")?)),
                security_severity: [Some(result), rule]
                    .into_iter()
                    .flatten()
                    .find_map(|value| security_severity(value.get("properties")?)),
                fix: None,
            });
        }
    }
    parsed
}

fn non_empty(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn sarif_rule_id(result: &Value) -> Option<&str> {
    result
        .get("ruleId")
        .or_else(|| result.pointer("/rule/id"))
        .and_then(Value::as_str)
}

/// Whether a result's rule id names the rule `rule_id`: the same id, or that id followed
/// by `/` and a sub-id.
fn names_rule(id: &str, rule_id: &str) -> bool {
    id == rule_id
        || id
            .strip_prefix(rule_id)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether a tool component or rule has this `guid`, which is written in either case.
fn same_guid(value: &Value, guid: &str) -> bool {
    value
        .get("guid")
        .and_then(Value::as_str)
        .is_some_and(|other| other.eq_ignore_ascii_case(guid))
}

/// The rule (`reportingDescriptor`) a SARIF result refers to, which is where a tool puts
/// what all of a rule's results share: its title, help link and security severity.
///
/// A result names its rule by index into a tool component's `rules`, by guid, by id, or by
/// several of them. The component is the driver unless `rule.toolComponent` names an
/// extension, by index or by guid. Tools write `-1` for an index they don't set.
fn sarif_rule<'a>(run: &'a Value, result: &Value) -> Option<&'a Value> {
    let tool = run.get("tool")?;
    let reference = &result["rule"];
    let id = sarif_rule_id(result);
    let all = || {
        std::iter::once(&tool["driver"]).chain(tool["extensions"].as_array().into_iter().flatten())
    };
    let component = &reference["toolComponent"];
    let components: Vec<&Value> =
        if let Some(index) = component.get("index").and_then(Value::as_u64) {
            vec![tool["extensions"].get(usize::try_from(index).ok()?)?]
        } else if let Some(guid) = component.get("guid").and_then(Value::as_str) {
            vec![all().find(|component| same_guid(component, guid))?]
        } else {
            all().collect()
        };
    fn rule_id(rule: &Value) -> Option<&str> {
        rule.get("id").and_then(Value::as_str)
    }
    let indexed = result
        .get("ruleIndex")
        .or_else(|| reference.get("index"))
        .and_then(Value::as_u64)
        .and_then(|index| components.first()?["rules"].get(usize::try_from(index).ok()?))
        // An index that points at some other rule is wrong, so the id decides.
        .filter(|rule| match (id, rule_id(rule)) {
            (Some(id), Some(rule_id)) => names_rule(id, rule_id),
            _ => true,
        });
    let rules = || {
        components
            .iter()
            .flat_map(|component| component["rules"].as_array().into_iter().flatten())
    };
    // Two rules may share an id, and a guid tells them apart.
    let by_guid = || {
        let guid = reference.get("guid")?.as_str()?;
        rules().find(|rule| same_guid(rule, guid))
    };
    indexed.or_else(by_guid).or_else(|| {
        let id = id?;
        // The rule with this very id, else the one it is a sub-id of: the longest match,
        // so `A/b/c` belongs to `A/b` before `A`.
        rules().find(|rule| rule_id(rule) == Some(id)).or_else(|| {
            rules()
                .filter(|rule| rule_id(rule).is_some_and(|rule_id| names_rule(id, rule_id)))
                .max_by_key(|rule| rule_id(rule).map(str::len))
        })
    })
}

/// A rule's or result's `security-severity` property: a score from 0.0 to 10.0, which
/// tools write as a string and some as a number. GitHub code scanning takes a value outside
/// that range as no score at all, so one is not kept, and a result with such a value falls
/// back to its rule's.
fn security_severity(properties: &Value) -> Option<String> {
    let score = match properties.get("security-severity")? {
        Value::String(score) => score.trim().to_string(),
        Value::Number(score) => score.to_string(),
        _ => return None,
    };
    score
        .parse::<f64>()
        .is_ok_and(|value| (0.0..=10.0).contains(&value))
        .then_some(score)
}

/// The rules of the report's one run, in order of first use: one per rule id that some
/// diagnostic has a title, help link or security severity for. SARIF keeps all three on the
/// rule, not the result, and GitHub code scanning reads them from there; a result alone
/// carries only its level.
///
/// Rules are keyed by id alone, as code scanning groups a tool's alerts, so two steps that
/// report the same rule id share one rule. Its title and help link come from the first
/// diagnostic that has one. Its score is the highest any of them has: code scanning rates
/// every alert of the rule by it, and a rating that depended on the order steps ran in, or
/// that came out below a finding's own, would be worse than one that is too high.
fn sarif_rules(diagnostics: &[Diagnostic]) -> IndexMap<&str, Value> {
    let mut rules: IndexMap<&str, Value> = IndexMap::new();
    for diagnostic in diagnostics {
        let Some(id) = diagnostic.rule.as_deref() else {
            continue;
        };
        if diagnostic.rule_title.is_none()
            && diagnostic.help_url.is_none()
            && diagnostic.security_severity.is_none()
        {
            continue;
        }
        let rule = rules
            .entry(id)
            .or_insert_with(|| serde_json::json!({"id": id}));
        if let Some(title) = &diagnostic.rule_title
            && rule.get("shortDescription").is_none()
        {
            rule["shortDescription"] = serde_json::json!({"text": title});
        }
        if let Some(help_url) = &diagnostic.help_url
            && rule.get("helpUri").is_none()
        {
            rule["helpUri"] = serde_json::json!(help_url);
        }
        if let Some(score) = &diagnostic.security_severity {
            let value = |score: &str| score.parse::<f64>().unwrap_or(0.0);
            let highest = rule
                .pointer("/properties/security-severity")
                .and_then(Value::as_str);
            if highest.is_none_or(|highest| value(score) > value(highest)) {
                rule["properties"] = serde_json::json!({"security-severity": score});
            }
        }
    }
    rules
}

#[cfg(test)]
pub fn write_sarif(path: &Path, diagnostics: &[Diagnostic]) -> Result<()> {
    write_sarif_with_states(path, diagnostics, &[])
}

/// [`write_sarif`], setting each result's `baselineState` to the matching
/// entry of `states` (`new` or `unchanged`) where there is one.
pub fn write_sarif_with_states(
    path: &Path,
    diagnostics: &[Diagnostic],
    states: &[&str],
) -> Result<()> {
    let rules = sarif_rules(diagnostics);
    let results = diagnostics
        .iter()
        .enumerate()
        .map(|(index, diagnostic)| {
            let location = diagnostic.path.as_ref().map(|path| {
                let mut physical_location = serde_json::json!({
                    "artifactLocation": {"uri": uri::path_uri(path)},
                });
                if let Some(range) = &diagnostic.range {
                    let mut region = serde_json::json!({
                        "startLine": range.start.line,
                        "startColumn": range.start.column,
                    });
                    if let Some(end) = &range.end {
                        region["endLine"] = serde_json::json!(end.line);
                        region["endColumn"] = serde_json::json!(end.column);
                    }
                    physical_location["region"] = region;
                }
                serde_json::json!({
                    "physicalLocation": physical_location,
                })
            });
            let mut result = serde_json::json!({
                "level": match diagnostic.severity {
                    Severity::Error => "error",
                    Severity::Warning => "warning",
                    Severity::Note | Severity::Help => "note",
                },
                "message": {"text": diagnostic.message},
                "locations": location.into_iter().collect::<Vec<_>>(),
                "properties": {"step": diagnostic.step, "tool": diagnostic.tool},
            });
            let mut rule = None;
            if let Some(id) = &diagnostic.rule {
                result["ruleId"] = serde_json::json!(id);
                if let Some((index, _, shared)) = rules.get_full(id.as_str()) {
                    result["ruleIndex"] = serde_json::json!(index);
                    rule = Some(shared);
                }
            }
            // A rule holds one help link and one score. A finding whose own differs, or
            // that has no rule, keeps it in the result's property bag, since SARIF gives a
            // result no `helpUri` of its own. hk reads these back before the rule's.
            let shared = |field: &str| rule.and_then(|rule| rule.pointer(field)?.as_str());
            if let Some(help_url) = diagnostic.help_url.as_deref()
                && shared("/helpUri") != Some(help_url)
            {
                result["properties"]["helpUri"] = serde_json::json!(help_url);
            }
            if let Some(score) = diagnostic.security_severity.as_deref()
                && shared("/properties/security-severity") != Some(score)
            {
                result["properties"]["security-severity"] = serde_json::json!(score);
            }
            if let Some(state) = states.get(index) {
                result["baselineState"] = serde_json::json!(state);
            }
            result
        })
        .collect::<Vec<_>>();
    let mut driver = serde_json::json!({"name": "hk"});
    if !rules.is_empty() {
        driver["rules"] = rules.into_values().collect();
    }
    let sarif = serde_json::json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{"tool": {"driver": driver}, "results": results}],
    });
    xx::file::write(path, &serde_json::to_vec_pretty(&sarif)?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn reports_findings_needs_a_results_array_in_every_run() {
        use super::{DiagnosticFormat, reports_findings};
        let sarif = |text| reports_findings(DiagnosticFormat::Sarif, text);
        assert!(sarif(r#"{"runs":[{"results":[]}]}"#));
        assert!(sarif(
            r#"{"runs":[{"results":[{"ruleId":"r"}]},{"results":[]}]}"#
        ));
        assert!(sarif(r#"{"runs":[]}"#));
        assert!(!sarif(r#"{"runs":[{"results":"unavailable"}]}"#));
        assert!(!sarif(r#"{"runs":[{"results":null}]}"#));
        assert!(!sarif(r#"{"runs":[{"results":[]},{"tool":{}}]}"#));
        assert!(!sarif(r#"{"error":"offline"}"#));
        assert!(!sarif(""));

        let eslint = |text| reports_findings(DiagnosticFormat::EslintJson, text);
        assert!(eslint("[]"));
        assert!(eslint(r#"[{"filePath":"a.js","messages":[]}]"#));
        assert!(!eslint(r#"[{"filePath":"a.js","messages":"none"}]"#));
        assert!(!eslint(r#"{"messages":[]}"#));

        assert!(!reports_findings(
            DiagnosticFormat::Gcc,
            "a.c:1:1: error: x"
        ));
    }

    #[test]
    fn render_text_keeps_multiline_message_on_one_line() {
        let sarif = r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"t"}},"results":[{"ruleId":"r","level":"warning","message":{"text":"first\nsecond"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"a.yml"}}}]}]}]}"#;
        let parsed = super::parse(super::DiagnosticFormat::Sarif, "s", "t", sarif);
        assert_eq!(
            super::render_text(&parsed.diagnostics),
            "a.yml: warning: first second [r]\n"
        );
    }

    #[test]
    fn render_text_escapes_terminal_controls() {
        let sarif = r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"t"}},"results":[{"ruleId":"r","level":"error","message":{"text":"\u001b[2Jhi"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"a.yml"}}}]}]}]}"#;
        let parsed = super::parse(super::DiagnosticFormat::Sarif, "s", "t", sarif);
        assert_eq!(
            super::render_text(&parsed.diagnostics),
            "a.yml: error: \\u{1b}[2Jhi [r]\n"
        );
    }

    #[test]
    fn render_text_formats_sarif_findings() {
        let sarif = r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"t"}},"results":[{"ruleId":"missing-timeout","level":"error","message":{"text":"no timeout"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"a.yml"},"region":{"startLine":3,"startColumn":2}}}]}]}]}"#;
        let parsed = super::parse(super::DiagnosticFormat::Sarif, "s", "t", sarif);
        assert_eq!(
            super::render_text(&parsed.diagnostics),
            "a.yml:3:2: error: no timeout [missing-timeout]\n"
        );
    }

    use super::*;

    #[test]
    fn gcc_supports_windows_paths_multiline_and_duplicates() {
        let output = "C:\\src\\main.c:4:2: warning: first line [W1]\n  continuation\nC:\\src\\main.c:4:2: warning: first line [W1]\n  continuation";
        let parsed = parse(DiagnosticFormat::Gcc, "gcc", "gcc", output);
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(
            parsed.diagnostics[0].path.as_deref(),
            Some("C:\\src\\main.c")
        );
        assert!(parsed.diagnostics[0].message.contains("continuation"));
    }

    // The fixtures below are real tool output (paths shortened where noted).
    fn gcc(output: &str) -> ParseResult {
        parse(DiagnosticFormat::Gcc, "step", "tool", output)
    }

    fn at(diagnostic: &Diagnostic) -> (&str, u64, u64) {
        let start = &diagnostic.range.as_ref().unwrap().start;
        (
            diagnostic.path.as_deref().unwrap(),
            start.line,
            start.column,
        )
    }

    #[test]
    fn gcc_ignores_a_tool_prefix_and_package_headers() {
        // go vet 1.25 on a package that does not compile.
        let parsed = gcc(
            "# example.com/m\n# [example.com/m]\nvet: ./main.go:7:14: invalid operation: \"a\" + 1 (mismatched types untyped string and untyped int)\n",
        );
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(at(&parsed.diagnostics[0]), ("./main.go", 7, 14));
        assert_eq!(
            parsed.diagnostics[0].message,
            "invalid operation: \"a\" + 1 (mismatched types untyped string and untyped int)"
        );
        // go vet analyzers, same headers.
        let parsed = gcc(
            "# example.com/m\n# [example.com/m]\n./main.go:9:14: fmt.Printf format %d has arg \"x\" of wrong type string\n",
        );
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(at(&parsed.diagnostics[0]), ("./main.go", 9, 14));
    }

    #[test]
    fn gcc_keeps_a_path_that_starts_with_a_word_and_colon() {
        let parsed = gcc("notes: draft/main.c:4:2: error: bad\n");
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(at(&parsed.diagnostics[0]), ("notes: draft/main.c", 4, 2));
    }

    #[test]
    fn gcc_keeps_preprocessor_source_lines_in_the_message() {
        // gcc 13 with -fno-diagnostics-show-line-numbers
        let output = "inc.c:1:10: fatal error: nonexistent.h: No such file or directory\n #include <nonexistent.h>\n          ^~~~~~~~~~~~~~~\ncompilation terminated.\n";
        let parsed = gcc(output);
        assert_eq!(parsed.diagnostics.len(), 1);
        assert!(
            parsed.diagnostics[0]
                .message
                .contains("#include <nonexistent.h>")
        );
        // clang-format prints source lines unindented, so `#define` and
        // `#include` start the line.
        let output = "fmt.c:1:8: error: code should be clang-formatted [-Wclang-format-violations]\n#define  FOO   1\n       ^\nfmt.c:2:9: error: code should be clang-formatted [-Wclang-format-violations]\n#include  <stdio.h>\n        ^\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(
            parsed.diagnostics[0].message,
            "code should be clang-formatted\n#define  FOO   1\n       ^"
        );
        assert_eq!(
            parsed.diagnostics[1].message,
            "code should be clang-formatted\n#include  <stdio.h>\n        ^"
        );
    }

    #[test]
    fn gcc_does_not_read_source_lines_as_column_less_findings() {
        // clang-format 23 on `//note:12: text` and `//http://x:80: y`
        let output = "cm.c:1:3: error: code should be clang-formatted [-Wclang-format-violations]\n//note:12: text\n  ^\ncm.c:3:3: error: code should be clang-formatted [-Wclang-format-violations]\n//http://x:80: y\n  ^\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(
            parsed.diagnostics[0].message,
            "code should be clang-formatted\n//note:12: text\n  ^"
        );
        assert_eq!(
            parsed.diagnostics[1].message,
            "code should be clang-formatted\n//http://x:80: y\n  ^"
        );
        // Hand-written: source text with a space in the "path", or a bare URL.
        let output = "a.c:1:3: error: bad\n// note:12: text\nhttp://x:80: y\n  ^\n";
        let parsed = gcc(output);
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(
            parsed.diagnostics[0].message,
            "bad\n// note:12: text\nhttp://x:80: y\n  ^"
        );
    }

    #[test]
    fn gcc_stops_golangci_lint_findings_at_the_summary() {
        let output = "main.go:10:11: Error return value of `os.Remove` is not checked (errcheck)\n\tos.Remove(\"x\")\n\t         ^\nmain.go:9:14: printf: fmt.Printf format %d has arg \"x\" of wrong type string (govet)\n\tfmt.Printf(\"%d\\n\", \"x\")\n\t            ^\n2 issues:\n* errcheck: 1\n* govet: 1\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[0]), ("main.go", 10, 11));
        assert_eq!(
            parsed.diagnostics[1].message,
            "printf: fmt.Printf format %d has arg \"x\" of wrong type string (govet)\n\tfmt.Printf(\"%d\\n\", \"x\")\n\t            ^"
        );
        // golangci-lint on a package that does not compile: the first line is
        // a header with a bogus location, then ordinary findings.
        let output = "main.go:1: : # example.com/m\n./main.go:6:2: declared and not used: x\n./main.go:7:14: invalid operation: \"a\" + 1 (mismatched types untyped string and untyped int) (typecheck)\npackage main\n1 issues:\n* typecheck: 1\n";
        let parsed = gcc(output);
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[0]), ("./main.go", 6, 2));
        assert_eq!(parsed.diagnostics[0].message, "declared and not used: x");
        assert!(
            parsed.diagnostics[1]
                .message
                .ends_with("(typecheck)\npackage main")
        );
    }

    #[test]
    fn gcc_reads_mypy_without_a_column_and_ignores_its_summary() {
        let output = "m3.py:2: error: Name \"undefined\" is not defined  [name-defined]\nm2.py:1: error: Incompatible types in assignment (expression has type \"str\", variable has type \"int\")  [assignment]\nm2.py:4: note: Revealed type is \"builtins.int\"\nFound 3 errors in 2 files (checked 2 source files)\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 3);
        let first = &parsed.diagnostics[0];
        assert_eq!(at(first), ("m3.py", 2, 1));
        assert_eq!(first.severity, Severity::Error);
        assert_eq!(first.message, "Name \"undefined\" is not defined");
        assert_eq!(first.rule.as_deref(), Some("name-defined"));
        assert_eq!(parsed.diagnostics[1].rule.as_deref(), Some("assignment"));
        assert_eq!(parsed.diagnostics[2].severity, Severity::Note);
        assert_eq!(parsed.diagnostics[2].rule, None);
        assert_eq!(
            parsed.diagnostics[2].message,
            "Revealed type is \"builtins.int\""
        );
    }

    #[test]
    fn gcc_reads_rstcheck_and_ignores_its_summary() {
        let output = "doc.rst:2: (INFO/1) Possible title underline, too short for the title.\ndoc.rst:6: (ERROR/3) (python) invalid syntax\nError! Issues detected.\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[1]), ("doc.rst", 6, 1));
        assert_eq!(
            parsed.diagnostics[1].message,
            "(ERROR/3) (python) invalid syntax"
        );
    }

    #[test]
    fn gcc_reads_rstcheck_paths_with_spaces() {
        let output =
            "docs/my notes.rst:6: (ERROR/3) (python) invalid syntax\nError! Issues detected.\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(at(&parsed.diagnostics[0]), ("docs/my notes.rst", 6, 1));
        assert_eq!(
            parsed.diagnostics[0].message,
            "(ERROR/3) (python) invalid syntax"
        );
    }

    #[test]
    fn gcc_reads_detekt_and_ignores_its_summary() {
        let output = "/src/Test.kt:1:12: This empty block of code can be removed. [EmptyFunctionBlock]\n/src/Test.kt:4:9: This empty block of code can be removed. [EmptyFunctionBlock]\n\nAnalysis failed with 2 weighted issues.\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[1]), ("/src/Test.kt", 4, 9));
        assert_eq!(
            parsed.diagnostics[1].message,
            "This empty block of code can be removed."
        );
        assert_eq!(
            parsed.diagnostics[1].rule.as_deref(),
            Some("EmptyFunctionBlock")
        );
    }

    #[test]
    fn gcc_reads_cppcheck_severities() {
        let output = "style.c:2:9: style: Variable 'y' is assigned a value that is never used. [unreadVariable]\nbad.c:4:4: error: Array 'a[2]' accessed at index 2, which is out of bounds. [arrayIndexOutOfBounds]\nslow.cpp:3:18: performance: Function parameter 's' should be passed by const reference. [passedByValue]\n";
        let parsed = parse(DiagnosticFormat::Gcc, "cppcheck", "cppcheck", output);
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert_eq!(parsed.diagnostics.len(), 3);
        assert_eq!(at(&parsed.diagnostics[0]), ("style.c", 2, 9));
        assert_eq!(parsed.diagnostics[0].severity, Severity::Note);
        assert_eq!(
            parsed.diagnostics[0].message,
            "Variable 'y' is assigned a value that is never used."
        );
        assert_eq!(
            parsed.diagnostics[0].rule.as_deref(),
            Some("unreadVariable")
        );
        assert_eq!(parsed.diagnostics[1].severity, Severity::Error);
        assert_eq!(parsed.diagnostics[2].severity, Severity::Note);
        assert_eq!(parsed.diagnostics[2].rule.as_deref(), Some("passedByValue"));
    }

    #[test]
    fn gcc_keeps_cppcheck_words_in_other_tools_messages() {
        let parsed = gcc("a.bzl:1: style: bad\n");
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.diagnostics[0].severity, Severity::Error);
        assert_eq!(parsed.diagnostics[0].message, "style: bad");
    }

    #[test]
    fn gcc_stops_at_a_blank_line_before_a_summary() {
        // mado
        let output = "t2.md:1:1: MD022 Headers should be surrounded by blank lines\ntest.md:1:1: MD047 File should end with a single newline character\n\nFound 5 errors.\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(
            parsed.diagnostics[1].message,
            "MD047 File should end with a single newline character"
        );
        // rumdl: `[*]` marks an auto-fixable finding and is not a rule.
        let output = "file.md:3:1: [MD012] Multiple consecutive blank lines between content [*]\ntest.md:1:1: [MD041] First line in file should be a level 1 heading\n\nIssues: Found 2 issues in 2 files (13ms)\nRun `rumdl fmt` to automatically fix 1 of the 2 issues\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(
            parsed.diagnostics[0].message,
            "[MD012] Multiple consecutive blank lines between content"
        );
        assert_eq!(parsed.diagnostics[0].rule, None);
        assert_eq!(
            parsed.diagnostics[1].message,
            "[MD041] First line in file should be a level 1 heading"
        );
    }

    #[test]
    fn gcc_ignores_ktlint_log_lines_and_summary() {
        // Paths shortened from the absolute ones ktlint prints.
        let output = "/w/Test.kt:1:17: Unnecessary long whitespace (standard:no-multi-spaces)\n/w/Test.kt:1:26: File must end with a newline (\\n) (standard:final-newline)\n16:01:03.492 [main] WARN com.pinterest.ktlint.cli.internal.KtlintCommandLine -- Lint has found errors than can be autocorrected using 'ktlint --format'\n\nSummary error count (descending) by rule:\n  standard:no-multi-spaces: 2\n  standard:final-newline: 1\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[0]), ("/w/Test.kt", 1, 17));
        assert_eq!(
            parsed.diagnostics[1].message,
            "File must end with a newline (\\n) (standard:final-newline)"
        );
    }

    #[test]
    fn gcc_reads_buildifier_findings_and_skips_reformat_lines() {
        let output = "B2.bzl:1: module-docstring: The file has no module docstring.\nA module docstring is a string literal (not a comment) which should be the first statement of a file (it may follow comment lines). (https://github.com/bazelbuild/buildtools/blob/main/WARNINGS.md#module-docstring)\nB2.bzl:1: native-cc-library: Function \"cc_library\" is not global anymore and needs to be loaded from \"@rules_cc//cc:cc_library.bzl\". (https://github.com/bazelbuild/buildtools/blob/main/WARNINGS.md#native-cc-library)\nB2.bzl # reformat\nBUILD.bazel:1: native-cc-library: Function \"cc_library\" is not global anymore and needs to be loaded from \"@rules_cc//cc:cc_library.bzl\". (https://github.com/bazelbuild/buildtools/blob/main/WARNINGS.md#native-cc-library)\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 3);
        assert!(parsed.diagnostics[0].message.starts_with(
            "module-docstring: The file has no module docstring.\nA module docstring"
        ));
        assert!(!parsed.diagnostics[1].message.contains("reformat"));
        assert_eq!(at(&parsed.diagnostics[2]), ("BUILD.bazel", 1, 1));
    }

    #[test]
    fn gcc_default_severity_applies_only_to_findings_without_one() {
        let output = "a.bzl:1: rule: no severity\nb.c:2:3: error: named\nc.c:4: note: also named\nd.bzl:3:1: syntax error\ne.bzl:5: unexpected token\n";
        let parsed = parse_with_default(
            DiagnosticFormat::Gcc,
            "step",
            "tool",
            output,
            Some(Severity::Warning),
        );
        let severities: Vec<_> = parsed
            .diagnostics
            .iter()
            .map(|d| d.severity.clone())
            .collect();
        assert_eq!(
            severities,
            vec![
                Severity::Warning,
                Severity::Error,
                Severity::Note,
                Severity::Error,
                Severity::Error
            ]
        );
        assert_eq!(gcc(output).diagnostics[0].severity, Severity::Error);
    }

    #[test]
    fn gcc_reads_cpplint_category_and_clamps_line_zero() {
        let output = "main.cc:0:  No copyright message found.  You should have a line: \"Copyright [year] <Copyright Owner>\"  [legal/copyright] [5]\nmain.cc:1:  Missing spaces around =  [whitespace/operators] [4]\nDone processing main.cc\nTotal errors found: 2\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[0]), ("main.cc", 1, 1));
        assert_eq!(
            parsed.diagnostics[0].rule.as_deref(),
            Some("legal/copyright")
        );
        assert_eq!(parsed.diagnostics[1].message, "Missing spaces around =");
        assert_eq!(
            parsed.diagnostics[1].rule.as_deref(),
            Some("whitespace/operators")
        );
    }

    #[test]
    fn gcc_reads_xmllint_and_ends_blocks_at_blank_source_lines() {
        let output = "bad.xml:3: parser error : Opening and ending tag mismatch: b line 2 and a\n</a>\n    ^\nbad.xml:4: parser error : Premature end of data in tag a line 1\n\n^\nbad2.xml:2: parser error : Opening and ending tag mismatch: b line 2 and c\n  <b></c>\n         ^\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 3);
        assert_eq!(at(&parsed.diagnostics[1]), ("bad.xml", 4, 1));
        assert_eq!(
            parsed.diagnostics[1].message,
            "parser error : Premature end of data in tag a line 1"
        );
        assert_eq!(parsed.diagnostics[2].message.lines().count(), 3);
    }

    #[test]
    fn gcc_keeps_sorbet_context_and_ignores_indented_locations() {
        let output = "t.rb:7: Method `bar` does not exist on `A` https://srb.help/7003\n     7 |A.new.bar\n              ^^^\n  Got `A` originating from:\n    t.rb:7:\n     7 |A.new.bar\n        ^^^^^\n\nt.rb:8: Method `undefined_thing` does not exist on `T.class_of(<root>)` https://srb.help/7003\n     8 |puts undefined_thing\n             ^^^^^^^^^^^^^^^\n  Did you mean `undef_method`? Use `-a` to autocorrect\n    t.rb:8: Replace with `undef_method`\n     8 |puts undefined_thing\n    https://github.com/sorbet/sorbet/tree/15481bbc70595facb3d143d586936aca328de00a/rbi/core/module.rbi#L1811: Defined here\nErrors: 2\n";
        let parsed = gcc(output);
        assert!(parsed.warnings.is_empty());
        assert_eq!(parsed.diagnostics.len(), 2);
        assert_eq!(at(&parsed.diagnostics[0]), ("t.rb", 7, 1));
        assert!(parsed.diagnostics[0].message.contains("t.rb:7:\n"));
        assert_eq!(at(&parsed.diagnostics[1]), ("t.rb", 8, 1));
        assert!(parsed.diagnostics[1].message.ends_with("Defined here"));
    }

    #[test]
    fn gcc_still_warns_about_unrecognized_leading_output() {
        let parsed = gcc("Traceback follows\na.c:1:2: error: bad\n");
        assert_eq!(parsed.warnings.len(), 1);
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.diagnostics[0].message, "bad");
    }

    #[test]
    fn malformed_json_is_a_warning_not_a_panic() {
        let parsed = parse(DiagnosticFormat::EslintJson, "eslint", "eslint", "{");
        assert!(parsed.diagnostics.is_empty());
        assert_eq!(parsed.warnings.len(), 1);
    }

    #[test]
    fn cargo_json_normalizes_primary_span_and_rule() {
        let output = r#"{"reason":"compiler-message","message":{"level":"error","message":"bad type","code":{"code":"E1"},"spans":[{"file_name":"src/main.rs","line_start":2,"column_start":3,"line_end":2,"column_end":5,"is_primary":true}]}}"#;
        let parsed = parse(DiagnosticFormat::CargoJson, "cargo", "rustc", output);
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(parsed.diagnostics[0].rule.as_deref(), Some("E1"));
        assert_eq!(parsed.diagnostics[0].range.as_ref().unwrap().start.line, 2);
    }

    #[test]
    fn eslint_json_preserves_missing_locations_and_fixes() {
        let output = r#"[{"filePath":"a.js","messages":[{"severity":1,"message":"rename","ruleId":"names","fix":{"text":"ok"}},{"severity":2,"message":"located","line":3,"column":4}]}]"#;
        let parsed = parse(DiagnosticFormat::EslintJson, "eslint", "eslint", output);
        assert_eq!(parsed.diagnostics.len(), 2);
        assert!(parsed.diagnostics[0].range.is_none());
        assert_eq!(
            parsed.diagnostics[0].fix.as_ref().unwrap().replacement,
            "ok"
        );
    }

    #[test]
    fn sarif_normalizes_locations_and_help_urls() {
        let output = r#"{"version":"2.1.0","runs":[{"results":[{"ruleId":"R1","level":"warning","message":{"text":"problem"},"helpUri":"https://example.test/R1","locations":[{"physicalLocation":{"artifactLocation":{"uri":"src/a.rs"},"region":{"startLine":7}}}]}]}]}"#;
        let parsed = parse(DiagnosticFormat::Sarif, "scan", "scanner", output);
        assert_eq!(parsed.diagnostics.len(), 1);
        assert_eq!(
            parsed.diagnostics[0].help_url.as_deref(),
            Some("https://example.test/R1")
        );
    }

    #[test]
    fn sarif_writer_puts_help_urls_on_rules() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("diagnostics.sarif");
        write_sarif(
            &path,
            &[
                Diagnostic {
                    step: "scan".into(),
                    tool: "scanner".into(),
                    severity: Severity::Warning,
                    message: "problem".into(),
                    path: None,
                    range: None,
                    rule: Some("R1".into()),
                    help_url: Some("https://example.test/R1".into()),
                    rule_title: None,
                    security_severity: None,
                    fix: None,
                },
                Diagnostic {
                    rule: None,
                    help_url: Some("https://example.test/no-rule".into()),
                    ..diag(None)
                },
                Diagnostic {
                    step: "scan".into(),
                    tool: "scanner".into(),
                    severity: Severity::Note,
                    message: "location only".into(),
                    path: Some("src/main.rs".into()),
                    range: Some(Range {
                        start: Position { line: 2, column: 3 },
                        end: None,
                    }),
                    rule: None,
                    help_url: None,
                    rule_title: None,
                    security_severity: None,
                    fix: None,
                },
            ],
        )
        .unwrap();
        let value: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        // SARIF has `helpUri` on a rule and not on a result, so that is where it goes.
        assert_eq!(
            value["runs"][0]["tool"]["driver"]["rules"],
            serde_json::json!([{"id": "R1", "helpUri": "https://example.test/R1"}])
        );
        let results = value["runs"][0]["results"].as_array().unwrap();
        assert!(results.iter().all(|result| result.get("helpUri").is_none()));
        assert_eq!(results[0]["ruleIndex"], 0);
        // Without a rule to hold it, the link stays with the result as a property.
        assert_eq!(
            results[1]["properties"],
            serde_json::json!({"step": "s", "tool": "t", "helpUri": "https://example.test/no-rule"})
        );
        let location_only = &results[2];
        assert!(location_only.get("ruleId").is_none());
        assert!(location_only["properties"].get("helpUri").is_none());

        // The link survives hk reading its own report.
        let report = serde_json::to_string(&value).unwrap();
        let reread = parse(DiagnosticFormat::Sarif, "scan", "scanner", &report).diagnostics;
        assert_eq!(
            reread
                .iter()
                .map(|diagnostic| diagnostic.help_url.as_deref())
                .collect::<Vec<_>>(),
            [
                Some("https://example.test/R1"),
                Some("https://example.test/no-rule"),
                None
            ]
        );
        let region = &location_only["locations"][0]["physicalLocation"]["region"];
        assert_eq!(region["startLine"], 2);
        assert!(region.get("endLine").is_none());
        assert!(region.get("endColumn").is_none());
    }

    // osv-scanner 2.7.0 on a lockfile pinning lodash 4.17.15, cut down to two advisories;
    // each rule's `help` and `fullDescription` are left out.
    const OSV_SCANNER_SARIF: &str = r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"osv-scanner","rules":[
        {"id":"CVE-2020-28500","name":"CVE-2020-28500","shortDescription":{"text":"CVE-2020-28500: Regular Expression Denial of Service (ReDoS) in lodash"},"properties":{"security-severity":"5.3"}},
        {"id":"CVE-2021-23337","name":"CVE-2021-23337","shortDescription":{"text":"CVE-2021-23337: Command Injection in lodash"},"properties":{"security-severity":"7.2"}}]}},
        "results":[
        {"ruleId":"CVE-2020-28500","ruleIndex":0,"level":"warning","message":{"text":"Package 'lodash@4.17.15' is vulnerable to 'CVE-2020-28500'."},"locations":[{"physicalLocation":{"artifactLocation":{"index":-1,"uri":"package-lock.json"}}}]},
        {"ruleId":"CVE-2021-23337","ruleIndex":1,"level":"warning","message":{"text":"Package 'lodash@4.17.15' is vulnerable to 'CVE-2021-23337'."},"locations":[{"physicalLocation":{"artifactLocation":{"index":-1,"uri":"package-lock.json"}}}]}]}]}"#;

    fn rule_metadata(diagnostic: &Diagnostic) -> (Option<&str>, Option<&str>, Option<&str>) {
        (
            diagnostic.rule_title.as_deref(),
            diagnostic.security_severity.as_deref(),
            diagnostic.help_url.as_deref(),
        )
    }

    #[test]
    fn sarif_results_take_title_and_security_severity_from_their_rule() {
        let parsed = parse(
            DiagnosticFormat::Sarif,
            "osv",
            "osv-scanner",
            OSV_SCANNER_SARIF,
        );
        assert!(parsed.warnings.is_empty());
        assert_eq!(
            parsed
                .diagnostics
                .iter()
                .map(rule_metadata)
                .collect::<Vec<_>>(),
            [
                (
                    Some("CVE-2020-28500: Regular Expression Denial of Service (ReDoS) in lodash"),
                    Some("5.3"),
                    None
                ),
                (
                    Some("CVE-2021-23337: Command Injection in lodash"),
                    Some("7.2"),
                    None
                ),
            ]
        );
    }

    #[test]
    fn sarif_results_take_the_help_link_from_their_rule() {
        // mise 2026.12.2, `mise audit --format sarif`, cut down to one advisory.
        let output = r#"{"version":"2.1.0","runs":[{"tool":{"driver":{"name":"mise audit","rules":[
            {"id":"GHSA-29mw-wpgm-hmr9","shortDescription":{"text":"Regular Expression Denial of Service (ReDoS) in lodash"},"helpUri":"https://osv.dev/vulnerability/GHSA-29mw-wpgm-hmr9","defaultConfiguration":{"level":"warning"},"properties":{"tags":["security","vulnerability"],"security-severity":"5.3"}}]}},
            "results":[{"ruleId":"GHSA-29mw-wpgm-hmr9","ruleIndex":0,"level":"warning","message":{"text":"npm:lodash 4.17.20 is affected by GHSA-29mw-wpgm-hmr9"},"locations":[{"physicalLocation":{"artifactLocation":{"uri":"mise.toml","uriBaseId":"%SRCROOT%"},"region":{"startLine":2}}}]}]}]}"#;
        let parsed = parse(DiagnosticFormat::Sarif, "audit", "mise", output);
        assert_eq!(
            rule_metadata(&parsed.diagnostics[0]),
            (
                Some("Regular Expression Denial of Service (ReDoS) in lodash"),
                Some("5.3"),
                Some("https://osv.dev/vulnerability/GHSA-29mw-wpgm-hmr9")
            )
        );
    }

    /// One result's `(rule, title, security severity)` from a run with `tool` and `result`.
    fn sarif_rule_of(tool: &str, result: &str) -> (Option<String>, Option<String>, Option<String>) {
        let output =
            format!(r#"{{"version":"2.1.0","runs":[{{"tool":{tool},"results":[{result}]}}]}}"#);
        let parsed = parse(DiagnosticFormat::Sarif, "s", "t", &output);
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        let diagnostic = parsed.diagnostics.into_iter().next().unwrap();
        (
            diagnostic.rule,
            diagnostic.rule_title,
            diagnostic.security_severity,
        )
    }

    fn some(text: &str) -> Option<String> {
        Some(text.to_string())
    }

    #[test]
    fn sarif_results_find_their_rule_by_id_index_or_extension() {
        let driver = r#"{"driver":{"name":"t","rules":[
            {"id":"A","shortDescription":{"text":"first"},"properties":{"security-severity":"9.8"}},
            {"id":"B","shortDescription":{"text":"second"},"properties":{"security-severity":4}}]},
            "extensions":[{"name":"pack","guid":"11111111-2222-4333-8444-555555555555","rules":[{"id":"X","shortDescription":{"text":"packed"}}]}]}"#;
        let message = r#""message":{"text":"m"}"#;
        // By id alone, and a number is as good as a string for the score.
        assert_eq!(
            sarif_rule_of(driver, &format!(r#"{{"ruleId":"B",{message}}}"#)),
            (some("B"), some("second"), some("4"))
        );
        // By index alone: the rule's id names the result.
        assert_eq!(
            sarif_rule_of(driver, &format!(r#"{{"ruleIndex":0,{message}}}"#)),
            (some("A"), some("first"), some("9.8"))
        );
        // `rule` is the other spelling of `ruleId` and `ruleIndex`.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(r#"{{"rule":{{"id":"B","index":1}},{message}}}"#)
            ),
            (some("B"), some("second"), some("4"))
        );
        // An unset index is written as -1, and a sub-id still belongs to its rule.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(r#"{{"ruleId":"A","ruleIndex":-1,{message}}}"#)
            ),
            (some("A"), some("first"), some("9.8"))
        );
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(r#"{{"ruleId":"A/sub","ruleIndex":0,{message}}}"#)
            ),
            (some("A/sub"), some("first"), some("9.8"))
        );
        // A sub-id without an index, which belongs to the longest rule id it extends.
        assert_eq!(
            sarif_rule_of(driver, &format!(r#"{{"ruleId":"A/sub",{message}}}"#)),
            (some("A/sub"), some("first"), some("9.8"))
        );
        assert_eq!(
            sarif_rule_of(
                r#"{"driver":{"name":"t","rules":[
                    {"id":"A","shortDescription":{"text":"outer"}},
                    {"id":"A/b","shortDescription":{"text":"inner"}},
                    {"id":"AB","shortDescription":{"text":"other"}}]}}"#,
                &format!(r#"{{"ruleId":"A/b/c",{message}}}"#)
            ),
            (some("A/b/c"), some("inner"), None)
        );
        // An index pointing at another rule loses to the id.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(r#"{{"ruleId":"A","ruleIndex":1,{message}}}"#)
            ),
            (some("A"), some("first"), some("9.8"))
        );
        // A rule in an extension, named by `toolComponent` or found by id.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(r#"{{"rule":{{"index":0,"toolComponent":{{"index":0}}}},{message}}}"#)
            ),
            (some("X"), some("packed"), None)
        );
        assert_eq!(
            sarif_rule_of(driver, &format!(r#"{{"ruleId":"X",{message}}}"#)),
            (some("X"), some("packed"), None)
        );
        // An extension named by guid alone: the index is into its rules, not the driver's.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(
                    r#"{{"rule":{{"id":"X/sub","index":0,"toolComponent":{{"guid":"11111111-2222-4333-8444-555555555555"}}}},{message}}}"#
                )
            ),
            (some("X/sub"), some("packed"), None)
        );
        // Two rules with one id, told apart by guid when there is no index.
        let twins = r#"{"driver":{"name":"t","rules":[
            {"id":"A","guid":"AAAAAAAA-0000-4000-8000-000000000001","shortDescription":{"text":"one"}},
            {"id":"A","guid":"AAAAAAAA-0000-4000-8000-000000000002","shortDescription":{"text":"two"}}]}}"#;
        assert_eq!(
            sarif_rule_of(
                twins,
                &format!(
                    r#"{{"rule":{{"id":"A","guid":"aaaaaaaa-0000-4000-8000-000000000002"}},{message}}}"#
                )
            ),
            (some("A"), some("two"), None)
        );
        assert_eq!(
            sarif_rule_of(twins, &format!(r#"{{"ruleId":"A",{message}}}"#)),
            (some("A"), some("one"), None)
        );
        // A result's own score wins over its rule's.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(
                    r#"{{"ruleId":"A","properties":{{"security-severity":"2.0"}},{message}}}"#
                )
            ),
            (some("A"), some("first"), some("2.0"))
        );
        // Unless it is outside 0.0 to 10.0, which is no score.
        for score in ["-1", "10.1", "NaN", "inf"] {
            assert_eq!(
                sarif_rule_of(
                    driver,
                    &format!(
                        r#"{{"ruleId":"A","properties":{{"security-severity":"{score}"}},{message}}}"#
                    )
                ),
                (some("A"), some("first"), some("9.8"))
            );
        }
        assert_eq!(
            sarif_rule_of(
                r#"{"driver":{"name":"t","rules":[{"id":"A","properties":{"security-severity":11}}]}}"#,
                &format!(r#"{{"ruleId":"A",{message}}}"#)
            ),
            (some("A"), None, None)
        );
        // No such rule, an index past the end, and a score that isn't a number.
        assert_eq!(
            sarif_rule_of(
                driver,
                &format!(r#"{{"ruleId":"Z","ruleIndex":7,{message}}}"#)
            ),
            (some("Z"), None, None)
        );
        assert_eq!(
            sarif_rule_of(
                r#"{"driver":{"name":"t","rules":[{"id":"A","shortDescription":{"text":" "},"properties":{"security-severity":"high"}}]}}"#,
                &format!(r#"{{"ruleId":"A",{message}}}"#)
            ),
            (some("A"), None, None)
        );
    }

    #[test]
    fn sarif_writer_puts_titles_and_security_severity_in_rules() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("diagnostics.sarif");
        let mut diagnostics = parse(
            DiagnosticFormat::Sarif,
            "osv",
            "osv-scanner",
            OSV_SCANNER_SARIF,
        )
        .diagnostics;
        // A finding with a rule id and nothing else comes first and gets no rule.
        diagnostics.insert(
            0,
            Diagnostic {
                rule: Some("W1".into()),
                ..diag(Some("a.c"))
            },
        );
        // A second finding of a rule shares the rule and fills in what the first lacked.
        diagnostics.push(Diagnostic {
            rule: Some("CVE-2021-23337".into()),
            rule_title: Some("ignored: the rule already has a title".into()),
            help_url: Some("https://osv.dev/vulnerability/CVE-2021-23337".into()),
            ..diag(Some("other-lock.json"))
        });
        write_sarif(&path, &diagnostics).unwrap();
        let value: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            value["runs"][0]["tool"]["driver"],
            serde_json::json!({"name": "hk", "rules": [
                {
                    "id": "CVE-2020-28500",
                    "shortDescription": {"text": "CVE-2020-28500: Regular Expression Denial of Service (ReDoS) in lodash"},
                    "properties": {"security-severity": "5.3"},
                },
                {
                    "id": "CVE-2021-23337",
                    "shortDescription": {"text": "CVE-2021-23337: Command Injection in lodash"},
                    "helpUri": "https://osv.dev/vulnerability/CVE-2021-23337",
                    "properties": {"security-severity": "7.2"},
                },
            ]})
        );
        let results = value["runs"][0]["results"].as_array().unwrap();
        assert_eq!(
            results
                .iter()
                .map(|result| (result["ruleId"].as_str().unwrap(), result.get("ruleIndex")))
                .collect::<Vec<_>>(),
            [
                ("W1", None),
                ("CVE-2020-28500", Some(&serde_json::json!(0))),
                ("CVE-2021-23337", Some(&serde_json::json!(1))),
                ("CVE-2021-23337", Some(&serde_json::json!(1))),
            ]
        );

        // hk reads its own report back with the same titles and scores. The help link is
        // the rule's now, so the first CVE-2021-23337 finding has it too.
        let report = std::fs::read_to_string(&path).unwrap();
        let reread = parse(DiagnosticFormat::Sarif, "osv", "osv-scanner", &report).diagnostics;
        assert_eq!(
            reread.iter().map(rule_metadata).collect::<Vec<_>>()[1..3],
            [
                (
                    Some("CVE-2020-28500: Regular Expression Denial of Service (ReDoS) in lodash"),
                    Some("5.3"),
                    None
                ),
                (
                    Some("CVE-2021-23337: Command Injection in lodash"),
                    Some("7.2"),
                    Some("https://osv.dev/vulnerability/CVE-2021-23337")
                ),
            ]
        );
    }

    #[test]
    fn sarif_writer_keeps_a_score_or_link_that_differs_from_the_rules_on_the_result() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("diagnostics.sarif");
        let finding = |rule: Option<&str>, score: &str, link: &str| Diagnostic {
            rule: rule.map(str::to_string),
            security_severity: Some(score.into()),
            help_url: Some(format!("https://example.test/{link}")),
            ..diag(Some("a.lock"))
        };
        let diagnostics = [
            finding(Some("A"), "2.0", "first"),
            finding(Some("A"), "9.8", "second"),
            finding(Some("A"), "10", "first"),
            finding(Some("A"), "9.8", "first"),
            finding(None, "7.5", "none"),
        ];
        write_sarif(&path, &diagnostics).unwrap();
        let report = std::fs::read_to_string(&path).unwrap();
        let value: Value = serde_json::from_str(&report).unwrap();
        // The rule has the first link and the highest score, whatever order they came in.
        assert_eq!(
            value["runs"][0]["tool"]["driver"]["rules"],
            serde_json::json!([{
                "id": "A",
                "helpUri": "https://example.test/first",
                "properties": {"security-severity": "10"},
            }])
        );
        let own = |field: &str| {
            value["runs"][0]["results"]
                .as_array()
                .unwrap()
                .iter()
                .map(|result| result["properties"][field].as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            own("security-severity"),
            [Some("2.0"), Some("9.8"), None, Some("9.8"), Some("7.5")]
        );
        assert_eq!(
            own("helpUri"),
            [
                None,
                Some("https://example.test/second"),
                None,
                None,
                Some("https://example.test/none")
            ]
        );
        // Each finding has its own score and link again when hk reads the report.
        let reread = parse(DiagnosticFormat::Sarif, "s", "t", &report).diagnostics;
        assert_eq!(
            reread
                .iter()
                .map(|diagnostic| (
                    diagnostic.security_severity.as_deref(),
                    diagnostic.help_url.as_deref()
                ))
                .collect::<Vec<_>>(),
            diagnostics
                .iter()
                .map(|diagnostic| (
                    diagnostic.security_severity.as_deref(),
                    diagnostic.help_url.as_deref()
                ))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn sarif_writer_leaves_out_rules_when_no_finding_has_anything_for_one() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("diagnostics.sarif");
        let diagnostic = Diagnostic {
            rule: Some("W1".into()),
            ..diag(Some("a.c"))
        };
        write_sarif(&path, &[diagnostic]).unwrap();
        let value: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(
            value["runs"][0]["tool"],
            serde_json::json!({"driver": {"name": "hk"}})
        );
        assert!(value["runs"][0]["results"][0].get("ruleIndex").is_none());
    }

    fn diag(path: Option<&str>) -> Diagnostic {
        Diagnostic {
            step: "s".into(),
            tool: "t".into(),
            severity: Severity::Error,
            message: "m".into(),
            path: path.map(str::to_string),
            range: None,
            rule: None,
            help_url: None,
            rule_title: None,
            security_severity: None,
            fix: None,
        }
    }

    fn rebased(dir: &str, path: &str) -> String {
        let mut d = [diag(Some(path))];
        rebase_paths(DiagnosticFormat::Gcc, &mut d, dir);
        d[0].path.clone().unwrap()
    }

    #[test]
    fn rebase_resolves_an_absolute_dir_against_the_repository() {
        let cwd = std::env::current_dir().unwrap();
        let inside = cwd.join("svc").join("api");
        let inside = inside.to_string_lossy();
        assert_eq!(rebased(&inside, "main.go"), "svc/api/main.go");
        assert_eq!(rebased(&inside, "../shared/a.go"), "svc/shared/a.go");
        assert_eq!(rebased(&cwd.to_string_lossy(), "a.go"), "a.go");
        let outside = std::env::temp_dir().join("hk-rebase-outside");
        let rebased_outside = rebased(&outside.to_string_lossy(), "a.go");
        assert!(
            Path::new(&rebased_outside).is_absolute(),
            "{rebased_outside}"
        );
        assert!(
            rebased_outside.ends_with("hk-rebase-outside/a.go"),
            "{rebased_outside}"
        );
        // A directory next to the repository, naming a file inside it.
        let sibling = cwd.parent().unwrap().join("hk-rebase-sibling");
        let name = cwd.file_name().unwrap().to_string_lossy();
        assert_eq!(
            rebased(
                &sibling.to_string_lossy(),
                &format!("./x/../../{name}/src/a.go")
            ),
            "src/a.go"
        );
        // Climbing out of the repository from inside it ends up outside.
        let escaped = rebased(&inside, "../../../hk-rebase-out.go");
        assert!(Path::new(&escaped).is_absolute(), "{escaped}");
        assert!(!escaped.contains(".."), "{escaped}");
    }

    #[cfg(unix)]
    #[test]
    fn rebase_from_an_absolute_dir_keeps_sarif_backslashes() {
        let sarif = |dir: &Path, path: &str| {
            let mut d = [diag(Some(path))];
            rebase_paths(DiagnosticFormat::Sarif, &mut d, &dir.to_string_lossy());
            d[0].path.clone().unwrap()
        };
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(sarif(&cwd.join("svc"), "a\\b.lock"), "svc/a\\b.lock");
        let outside = std::env::temp_dir().join("hk-rebase-outside");
        assert!(sarif(&outside, "a\\b.lock").ends_with("hk-rebase-outside/a\\b.lock"));
    }

    #[cfg(unix)]
    #[test]
    fn rebase_from_a_symlinked_dir_needs_no_existing_parents() {
        // The repository seen through a link that is neither the working
        // directory nor its canonical path.
        let cwd = std::env::current_dir().unwrap();
        let links = tempfile::tempdir().unwrap();
        let link = links.path().join("repo");
        std::os::unix::fs::symlink(&cwd, &link).unwrap();
        assert_eq!(
            rebased(&link.join("src").to_string_lossy(), "missing/dir/a.go"),
            "src/missing/dir/a.go"
        );
        assert_eq!(
            rebased(&link.join("src").to_string_lossy(), "../missing/a.go"),
            "missing/a.go"
        );
    }

    #[test]
    fn rebase_prefixes_relative_paths_with_the_dir() {
        assert_eq!(rebased("svc/api", "main.go"), "svc/api/main.go");
        assert_eq!(rebased("svc/api", "./pkg/a.go"), "svc/api/pkg/a.go");
        assert_eq!(rebased("./svc/api/", "main.go"), "svc/api/main.go");
    }

    #[test]
    fn rebase_resolves_parent_segments() {
        assert_eq!(rebased("svc/api", "../shared/x.go"), "svc/shared/x.go");
        assert_eq!(rebased("svc/api", "../../x.go"), "x.go");
        assert_eq!(rebased("svc", "../../x.go"), "../x.go");
    }

    #[test]
    fn rebase_handles_windows_separators() {
        assert_eq!(rebased("svc\\api", "pkg\\a.go"), "svc/api/pkg/a.go");
        assert_eq!(rebased("svc", ".\\a.go"), "svc/a.go");
    }

    #[test]
    fn rebase_leaves_absolute_paths_and_uris_alone() {
        assert_eq!(rebased("svc", "/abs/a.go"), "/abs/a.go");
        assert_eq!(rebased("svc", "C:\\src\\a.go"), "C:\\src\\a.go");
        assert_eq!(rebased("svc", "C:/src/a.go"), "C:/src/a.go");
        assert_eq!(rebased("svc", "file:///abs/a.go"), "file:///abs/a.go");
        assert_eq!(rebased("svc", "a:b.go"), "svc/a:b.go");
    }

    #[test]
    fn rebase_is_a_no_op_for_the_repo_root() {
        assert_eq!(rebased(".", "a.go"), "a.go");
        assert_eq!(rebased("", "./a.go"), "./a.go");
    }

    #[test]
    fn rebase_covers_missing_paths_and_fix_paths() {
        let mut d = [diag(None)];
        d[0].fix = Some(DiagnosticFix {
            replacement: "x".into(),
            path: Some("a.go".into()),
            range: None,
        });
        rebase_paths(DiagnosticFormat::Gcc, &mut d, "svc");
        assert_eq!(d[0].path, None);
        assert_eq!(d[0].fix.as_ref().unwrap().path.as_deref(), Some("svc/a.go"));
    }

    #[test]
    fn segments_are_rebased_per_directory() {
        let parsed = parse_segments(
            DiagnosticFormat::Gcc,
            "s",
            "t",
            [
                (Some("a"), "x.go:1:2: error: bad"),
                (Some("b"), "x.go:1:2: error: bad"),
                (None, "y.go:3:4: warning: meh"),
            ],
            None,
        );
        let paths: Vec<_> = parsed
            .diagnostics
            .iter()
            .map(|d| d.path.as_deref().unwrap())
            .collect();
        assert_eq!(paths, ["a/x.go", "b/x.go", "y.go"]);
    }

    #[test]
    fn json_segments_are_parsed_separately_not_concatenated() {
        let eslint = |file: &str| {
            format!(
                r#"[{{"filePath":"{file}","messages":[{{"severity":2,"message":"bad","line":1,"column":1}}]}}]"#
            )
        };
        let sarif = |file: &str| {
            format!(
                r#"{{"version":"2.1.0","runs":[{{"results":[{{"ruleId":"R1","level":"warning","message":{{"text":"p"}},"locations":[{{"physicalLocation":{{"artifactLocation":{{"uri":"{file}"}},"region":{{"startLine":1}}}}}}]}}]}}]}}"#
            )
        };
        for (format, make) in [
            (
                DiagnosticFormat::EslintJson,
                &eslint as &dyn Fn(&str) -> String,
            ),
            (DiagnosticFormat::Sarif, &sarif),
        ] {
            let (a, b) = (make("x.js"), make("y.js"));
            let parsed = parse_segments(
                format,
                "s",
                "t",
                [(Some("pkg/a"), a.as_str()), (Some("pkg/b"), b.as_str())],
                None,
            );
            assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
            let paths: Vec<_> = parsed
                .diagnostics
                .iter()
                .map(|d| d.path.as_deref().unwrap())
                .collect();
            assert_eq!(paths, ["pkg/a/x.js", "pkg/b/y.js"]);
        }
    }

    #[test]
    fn single_document_formats_read_stdout_alone() {
        let sarif = r#"{"version":"2.1.0","runs":[]}"#;
        let eslint = r#"[{"filePath":"a.js","messages":[]}]"#;
        for (format, report) in [
            (DiagnosticFormat::Sarif, sarif),
            (DiagnosticFormat::EslintJson, eslint),
        ] {
            let combined = format!("scanning\n{report}\ndone\n");
            assert_eq!(super::parsed_text(format, report, &combined), report);
            // A report printed on stderr, with something else or nothing on
            // stdout, is still found in the combined output.
            for stdout in ["", "starting\n", "{}", "[1]", "42"] {
                assert_eq!(super::parsed_text(format, stdout, report), report);
            }
        }
        // Line-oriented formats read both streams.
        assert_eq!(
            super::parsed_text(DiagnosticFormat::Gcc, sarif, "combined"),
            "combined"
        );
    }

    fn sarif_naming(uri: &str) -> String {
        serde_json::json!({"version": "2.1.0", "runs": [{"results": [{
            "message": {"text": "bad"},
            "locations": [{"physicalLocation": {"artifactLocation": {"uri": uri}}}]
        }]}]})
        .to_string()
    }

    fn file_uri(path: &std::path::Path) -> String {
        url::Url::from_file_path(path).unwrap().to_string()
    }

    #[test]
    fn sarif_file_uris_become_repo_relative_paths() {
        let cwd = std::env::current_dir().unwrap();
        let inside = sarif_naming(&file_uri(&cwd.join("web app/package-lock.json")));
        let parsed = super::parse(DiagnosticFormat::Sarif, "s", "t", &inside);
        assert_eq!(
            parsed.diagnostics[0].path.as_deref(),
            Some("web app/package-lock.json")
        );
        // The path is already relative to the root, so the step's directory
        // must not be prefixed to it again.
        let parsed = super::parse_segments(
            DiagnosticFormat::Sarif,
            "s",
            "t",
            [(Some("web app"), inside.as_str())],
            None,
        );
        assert_eq!(
            parsed.diagnostics[0].path.as_deref(),
            Some("web app/package-lock.json")
        );
    }

    #[cfg(unix)]
    #[test]
    fn sarif_file_uris_outside_the_repository_stay_absolute() {
        let outside = sarif_naming("file:///nonexistent-root-xyz/a%20b.lock");
        let parsed = super::parse_segments(
            DiagnosticFormat::Sarif,
            "s",
            "t",
            [(Some("sub"), outside.as_str())],
            None,
        );
        assert_eq!(
            parsed.diagnostics[0].path.as_deref(),
            Some("/nonexistent-root-xyz/a b.lock")
        );
    }

    #[test]
    fn written_sarif_names_the_same_files_when_read_back() {
        let cwd = std::env::current_dir().unwrap();
        // Joined a component at a time: Windows reads the path back with `\`.
        let outside = cwd.parent().unwrap().join("other #1").join("a%20b.rs");
        let paths = [
            "src/a#b.rs",
            "a%23b.rs",
            "web app/é?.lock",
            "c:d.rs",
            "https://example.com/a%20b",
            outside.to_str().unwrap(),
        ];
        let diagnostics: Vec<_> = paths
            .iter()
            .map(|path| {
                let mut diagnostic = super::parse(
                    DiagnosticFormat::Sarif,
                    "s",
                    "t",
                    &sarif_naming("placeholder"),
                )
                .diagnostics
                .remove(0);
                diagnostic.path = Some(path.to_string());
                diagnostic
            })
            .collect();
        let tmp = tempfile::tempdir().unwrap();
        let log = tmp.path().join("log.sarif");
        write_sarif(&log, &diagnostics).unwrap();
        let written = std::fs::read_to_string(&log).unwrap();
        assert!(written.contains(r#""src/a%23b.rs""#), "{written}");
        let read = super::parse(DiagnosticFormat::Sarif, "s", "t", &written);
        let read: Vec<_> = read
            .diagnostics
            .iter()
            .map(|d| d.path.as_deref().unwrap())
            .collect();
        // Windows paths are reported with `/` once they are relative, but this
        // one is outside the repository and keeps the platform's separator.
        assert_eq!(read, paths);
    }

    #[test]
    fn sarif_encoded_backslashes_survive_rebasing_off_windows() {
        let rebased = |uri: &str| {
            super::parse_segments(
                DiagnosticFormat::Sarif,
                "s",
                "t",
                [(Some("sub"), sarif_naming(uri).as_str())],
                None,
            )
            .diagnostics
            .remove(0)
            .path
            .unwrap()
        };
        // On Windows a leading `\` makes the path absolute.
        let (inside, leading) = if cfg!(windows) {
            ("sub/a/b.lock", "\\a.lock")
        } else {
            ("sub/a\\b.lock", "sub/\\a.lock")
        };
        assert_eq!(rebased("a%5Cb.lock"), inside);
        assert_eq!(rebased("%5Ca.lock"), leading);
    }

    #[test]
    fn sarif_relative_uris_are_decoded_and_rebased() {
        let relative = sarif_naming("a%20b.yml");
        let parsed = super::parse_segments(
            DiagnosticFormat::Sarif,
            "s",
            "t",
            [(Some("sub"), relative.as_str())],
            None,
        );
        assert_eq!(parsed.diagnostics[0].path.as_deref(), Some("sub/a b.yml"));
    }
}
