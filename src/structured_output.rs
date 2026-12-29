use crate::{
    Result,
    diagnostics::{self, Diagnostic},
    hook::HookContext,
    settings::Settings,
    step::{CommandEffect, OutputSummary, Step},
};
use indexmap::IndexMap;
use serde::Serialize;
use std::path::Path;
mod ci;

use std::{
    io::Write,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

/// Most bytes of a step's captured output embedded in a structured result.
/// Longer output is cut and ends with a marker stating the cap; diagnostics are
/// parsed from the full output first, so they are not affected.
pub const MAX_STEP_OUTPUT_BYTES: usize = 64 * 1024;

/// Whether a `run_result` (or `run_completed` event) was written by this process.
static RESULT_EMITTED: AtomicBool = AtomicBool::new(false);

/// Whether the file reports and CI annotations for a run were written.
static REPORTS_WRITTEN: AtomicBool = AtomicBool::new(false);

/// True once this process has written a final structured result.
pub fn result_emitted() -> bool {
    RESULT_EMITTED.load(Ordering::SeqCst)
}

/// True once this process has written the reports requested for a run.
pub fn reports_written() -> bool {
    REPORTS_WRITTEN.load(Ordering::SeqCst)
}

/// Cut `output` to at most [`MAX_STEP_OUTPUT_BYTES`] on a UTF-8 character
/// boundary and append a marker saying how much was dropped.
fn cap_output(mut output: String) -> String {
    let total = output.len();
    if total <= MAX_STEP_OUTPUT_BYTES {
        return output;
    }
    let mut end = MAX_STEP_OUTPUT_BYTES;
    while !output.is_char_boundary(end) {
        end -= 1;
    }
    output.truncate(end);
    output.push_str(&format!(
        "\n[hk: output truncated to the first {end} of {total} bytes (cap {MAX_STEP_OUTPUT_BYTES} bytes)]\n"
    ));
    output
}

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    Eq,
    PartialEq,
    usage_rs::ValueEnum,
    strum::EnumString,
    strum::Display,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum OutputFormat {
    #[default]
    Human,
    Json,
    Jsonl,
}

#[derive(Debug, Serialize)]
struct RunResult {
    schema_version: u8,
    kind: &'static str,
    hook: String,
    status: &'static str,
    started_at: String,
    duration_ms: u128,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<String>,
    steps: Vec<StepResult>,
    /// Whether a findings baseline was in use, so reports mark each finding
    /// as new or baselined.
    #[serde(skip)]
    baseline: bool,
}

#[derive(Debug, Clone, Serialize)]
struct StepResult {
    name: String,
    status: &'static str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    failure_allowed: bool,
    duration_ms: u128,
    effects: Vec<ExecutedEffect>,
    diagnostics: Vec<Diagnostic>,
    /// Findings the baseline holds, left out of `diagnostics`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    baselined_diagnostics: Vec<Diagnostic>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    parse_warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_kind: Option<OutputSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    skip_reason: Option<String>,
    /// Under the hidden `--check-diff-only` flag, which `hk lsp` uses, each
    /// patch `check_diff` printed with the directory it ran in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    patches: Vec<CheckDiffPatch>,
}

#[derive(Debug, Clone, Serialize)]
struct CheckDiffPatch {
    /// Relative to the repository root; absent for the root itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    dir: Option<String>,
    patch: String,
}

#[derive(Debug, Clone, Serialize)]
struct ExecutedEffect {
    command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    effect: Option<CommandEffect>,
}

#[derive(Debug, Serialize)]
struct Event<'a, T: Serialize> {
    schema_version: u8,
    event: &'a str,
    sequence: usize,
    data: T,
}

fn jsonl_sequence() -> &'static Mutex<usize> {
    static SEQUENCE: OnceLock<Mutex<usize>> = OnceLock::new();
    SEQUENCE.get_or_init(|| Mutex::new(0))
}

pub fn emit_run_started(format: OutputFormat, hook: &str, started_at: &str) -> Result<()> {
    if format != OutputFormat::Jsonl {
        return Ok(());
    }
    let mut sequence = jsonl_sequence().lock().unwrap();
    *sequence = 0;
    write_event(
        &mut std::io::stdout().lock(),
        &Event {
            schema_version: 1,
            event: "run_started",
            sequence: *sequence,
            data: serde_json::json!({
                "hook": hook,
                "started_at": started_at,
            }),
        },
    )?;
    *sequence += 1;
    Ok(())
}

pub fn emit_step_started(format: OutputFormat, name: &str) -> Result<()> {
    if format != OutputFormat::Jsonl {
        return Ok(());
    }
    write_jsonl_event(
        "step_started",
        serde_json::json!({
            "name": name,
            "status": "running",
            "started_at": chrono::Utc::now().to_rfc3339(),
            "duration_ms": 0,
            "effects": [],
            "diagnostics": [],
        }),
    )
}

pub fn emit_run_planned(format: OutputFormat, steps: &[String]) -> Result<()> {
    if format != OutputFormat::Jsonl {
        return Ok(());
    }
    write_jsonl_event(
        "run_planned",
        serde_json::json!({
            "steps": steps.iter().map(|name| serde_json::json!({
                "name": name,
                "status": "pending",
                "duration_ms": 0,
                "effects": [],
                "diagnostics": [],
            })).collect::<Vec<_>>(),
        }),
    )
}

/// Write a `step_completed` event. `diagnostics` are the step's findings, so a
/// client can show them before the run ends; see [`finished_step_diagnostics`].
pub fn emit_step_completed(
    format: OutputFormat,
    name: &str,
    status: &str,
    diagnostics: &[Diagnostic],
) -> Result<()> {
    if format != OutputFormat::Jsonl {
        return Ok(());
    }
    write_jsonl_event(
        "step_completed",
        serde_json::json!({
            "name": name,
            "status": status,
            "duration_ms": 0,
            "effects": [],
            "diagnostics": diagnostics,
        }),
    )
}

/// The diagnostics parsed from a finished step's output, as the final result
/// reports them, for its `step_completed` event. Empty unless the output
/// format is JSONL, the only one that streams step events.
pub fn finished_step_diagnostics(ctx: &HookContext, step: &Step) -> Vec<Diagnostic> {
    if Settings::cli_output_format() != OutputFormat::Jsonl {
        return vec![];
    }
    let (_, output) = step_output(ctx, &step.name, step);
    let parsed = parse_step_diagnostics(ctx, &step.name, step, output.as_deref());
    partition_baselined(ctx, &step.name, step, parsed.diagnostics).0
}

/// A step's findings split into new ones and those the baseline holds.
fn partition_baselined(
    ctx: &HookContext,
    name: &str,
    step: &Step,
    diagnostics: Vec<Diagnostic>,
) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
    match &ctx.baseline {
        Some(baseline) if step.baseline_applies() => baseline.partition(name, diagnostics),
        _ => (diagnostics, Vec::new()),
    }
}

/// A step's retained output and what it holds: its summary output, with the
/// raw `check` output kept for diagnostics put in front when the summary
/// lacks it.
fn step_output(
    ctx: &HookContext,
    name: &str,
    step: &Step,
) -> (Option<OutputSummary>, Option<String>) {
    let (mut output_kind, mut output) = ctx
        .output_by_step
        .lock()
        .unwrap()
        .get(name)
        .map(|(kind, output)| (Some(kind.clone()), Some(output.clone())))
        .unwrap_or((None, None));
    if let Some(diagnostic_output) = ctx.diagnostic_output_by_step.lock().unwrap().get(name) {
        output_kind.get_or_insert_with(|| step.output_summary.clone());
        match &mut output {
            Some(output) if !output.contains(diagnostic_output) => {
                output.insert_str(0, diagnostic_output)
            }
            Some(_) => {}
            None => output = Some(diagnostic_output.clone()),
        }
    }
    (output_kind, output)
}

/// Parse a step's diagnostics with its `diagnostic_format`, from each command's
/// output when they were kept apart, otherwise from `output`.
fn parse_step_diagnostics(
    ctx: &HookContext,
    name: &str,
    step: &Step,
    output: Option<&str>,
) -> diagnostics::ParseResult {
    let tool = step.diagnostic_tool.as_deref().unwrap_or(name);
    let diagnostic_segments = ctx.diagnostic_segments_by_step.lock().unwrap();
    match (step.diagnostic_format, diagnostic_segments.get(name)) {
        // Each command's output is parsed on its own so its paths can be
        // rebased from the directory it ran in to the repository root.
        (Some(format), Some(segments)) if !segments.is_empty() => diagnostics::parse_segments(
            format,
            name,
            tool,
            segments
                .iter()
                .map(|segment| (segment.dir.as_deref(), segment.parsed_text(format))),
            step.diagnostic_severity.clone(),
        ),
        (Some(format), _) => output
            .filter(|output| !output.is_empty())
            .map(|output| {
                diagnostics::parse_with_default(
                    format,
                    name,
                    tool,
                    output,
                    step.diagnostic_severity.clone(),
                )
            })
            .unwrap_or_default(),
        _ => Default::default(),
    }
}

/// File-based report formats to write alongside the primary structured
/// output, keyed by CLI flag (`--sarif`, `--junit-xml`,
/// `--gitlab-code-quality`), plus GitHub Actions annotations and job summary
/// (`--github-annotations`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ReportPaths<'a> {
    pub sarif: Option<&'a Path>,
    pub junit: Option<&'a Path>,
    pub gitlab_code_quality: Option<&'a Path>,
    pub github_annotations: bool,
}

impl<'a> ReportPaths<'a> {
    pub fn from_options(opts: &'a crate::hook_options::HookOptions) -> Self {
        Self {
            sarif: opts.sarif.as_deref(),
            junit: opts.junit_xml.as_deref(),
            gitlab_code_quality: opts.gitlab_code_quality.as_deref(),
            github_annotations: opts.github_annotations(),
        }
    }

    /// Whether any report or annotation was requested.
    pub fn any(&self) -> bool {
        self.sarif.is_some()
            || self.junit.is_some()
            || self.gitlab_code_quality.is_some()
            || self.github_annotations
    }
}

/// Owned copy of the requested reports, kept by the CLI so a run that fails
/// before its hook starts (a broken config, say) still writes them.
#[derive(Debug, Clone, Default)]
pub struct RequestedReports {
    /// The format on the command line. A run can fail before the settings
    /// know it.
    format: OutputFormat,
    sarif: Option<std::path::PathBuf>,
    junit: Option<std::path::PathBuf>,
    gitlab_code_quality: Option<std::path::PathBuf>,
    github_annotations: crate::hook_options::AnnotationRequest,
}

impl RequestedReports {
    pub fn from_options(opts: &crate::hook_options::HookOptions, format: OutputFormat) -> Self {
        Self {
            format,
            sarif: opts.sarif.clone(),
            junit: opts.junit_xml.clone(),
            gitlab_code_quality: opts.gitlab_code_quality.clone(),
            github_annotations: crate::hook_options::AnnotationRequest::from_options(opts),
        }
    }

    pub fn paths(&self) -> ReportPaths<'_> {
        ReportPaths {
            sarif: self.sarif.as_deref(),
            junit: self.junit.as_deref(),
            gitlab_code_quality: self.gitlab_code_quality.as_deref(),
            github_annotations: self.github_annotations.enabled(self.format),
        }
    }
}

/// A step whose findings a report cannot carry: its `check` failed without
/// printing the single document its `diagnostic_format` promises.
struct MissingReport {
    step: String,
    /// What the format calls its report; see [`diagnostics::single_document_name`].
    report: &'static str,
}

/// The error for a `--sarif` report that `missing` makes incomplete.
///
/// Code scanning closes an alert that the next upload leaves out, so a report
/// without a step's findings is worse than no report. Nothing is written, and
/// a report an earlier run left at `path` is removed so it is not uploaded in
/// this run's place. Only a regular file is removed: `path` may be a device
/// such as `/dev/stdout`, or a symlink to one.
fn incomplete_sarif(path: &Path, missing: &[MissingReport]) -> jdx_err::Report {
    let steps = missing
        .iter()
        .map(|m| format!("step \"{}\" failed without printing {}", m.step, m.report))
        .collect::<Vec<_>>()
        .join("; ");
    let earlier = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => match std::fs::remove_file(path) {
            Ok(()) => " (removed the earlier report at that path)".to_string(),
            Err(err) => format!(" (failed to remove the earlier report at that path: {err})"),
        },
        _ => String::new(),
    };
    jdx_err::err!(
        "--sarif report not written to {}: it would be missing findings: {steps}{earlier}",
        path.display()
    )
}

/// Write every requested report for a finished run.
///
/// `missing` withholds the SARIF report (see [`incomplete_sarif`]); the other
/// reports describe steps, not only findings, and are still written.
fn write_reports(
    format: OutputFormat,
    result: &RunResult,
    reports: ReportPaths,
    missing: &[MissingReport],
) -> Result<()> {
    REPORTS_WRITTEN.store(true, Ordering::SeqCst);
    let mut incomplete = None;
    if let Some(path) = reports.sarif {
        if missing.is_empty() {
            // With a baseline, baselined findings are kept and marked
            // `unchanged`; code scanning tracks its alerts itself.
            let mut diagnostics = Vec::new();
            let mut states = Vec::new();
            for step in &result.steps {
                diagnostics.extend(step.diagnostics.iter().cloned());
                diagnostics.extend(step.baselined_diagnostics.iter().cloned());
                if result.baseline {
                    states.extend(std::iter::repeat_n("new", step.diagnostics.len()));
                    states.extend(std::iter::repeat_n(
                        "unchanged",
                        step.baselined_diagnostics.len(),
                    ));
                }
            }
            diagnostics::write_sarif_with_states(path, &diagnostics, &states)?;
        } else {
            incomplete = Some(incomplete_sarif(path, missing));
        }
    }
    if let Some(path) = reports.junit {
        write_junit(path, result)?;
    }
    if let Some(path) = reports.gitlab_code_quality {
        let report = ci::gitlab_code_quality(result);
        xx::file::write(path, &serde_json::to_vec_pretty(&report)?)?;
    }
    if reports.github_annotations {
        let annotations = ci::github_annotations(result);
        // The Actions runner reads workflow commands from both streams; keep
        // stdout clean when it carries a JSON result.
        if format == OutputFormat::Human {
            std::io::stdout().lock().write_all(annotations.as_bytes())?;
        } else {
            std::io::stderr().lock().write_all(annotations.as_bytes())?;
        }
        // The summary only presents the result, and hk writes it unasked in
        // GitHub Actions, so a check that passed must not fail over it.
        if let Err(err) = append_github_summary(result) {
            log::warn!("failed to write the GitHub Actions job summary: {err}");
        }
    }
    incomplete.map_or(Ok(()), Err)
}

/// Append the job summary to `$GITHUB_STEP_SUMMARY` when it names a file.
fn append_github_summary(result: &RunResult) -> std::io::Result<()> {
    let Some(path) = std::env::var_os("GITHUB_STEP_SUMMARY").filter(|path| !path.is_empty()) else {
        log::debug!("GITHUB_STEP_SUMMARY is not set; skipping the job summary");
        return Ok(());
    };
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    // Every command in an Actions step shares one summary file, so leave room
    // for what is already in it.
    let used = file.metadata().map(|m| m.len() as usize).unwrap_or(0);
    let budget = ci::MAX_SUMMARY_BYTES.saturating_sub(used);
    match ci::github_summary(result, budget) {
        Some(summary) => file.write_all(summary.as_bytes())?,
        None => {
            log::warn!("GITHUB_STEP_SUMMARY is too full for hk's job summary; skipping it")
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn emit_run(
    format: OutputFormat,
    hook: &str,
    started_at: String,
    duration_ms: u128,
    ctx: &HookContext,
    failure: Option<String>,
    run_cancelled: bool,
    reports: ReportPaths,
) -> Result<()> {
    let failed = ctx.failed_steps.lock().unwrap();
    let allowed_failures = ctx.allowed_failure_steps.lock().unwrap();
    let finished = ctx.finished_steps.lock().unwrap();
    let cancelled = ctx.cancelled_steps.lock().unwrap();
    let run_was_cancelled = run_cancelled || !cancelled.is_empty();
    let skipped = ctx.get_skipped_steps();
    let executed_effects = ctx.command_effects_by_step.lock().unwrap();
    let missing_report_steps = ctx.missing_report_steps.lock().unwrap();
    let mut patches: IndexMap<String, Vec<CheckDiffPatch>> =
        std::mem::take(&mut *ctx.check_diff_patches_by_step.lock().unwrap())
            .into_iter()
            .map(|(step, patches)| {
                let patches = patches
                    .into_iter()
                    .map(|(dir, patch)| CheckDiffPatch { dir, patch })
                    .collect();
                (step, patches)
            })
            .collect();
    let timings = ctx.timing.step_wall_times();
    let mut steps = Vec::new();
    let mut missing_reports = Vec::new();
    for group in &ctx.groups {
        for name in group.steps.keys() {
            let skip_reason = skipped.get(name).map(|reason| reason.message());
            // A cancelled step can also retain output from an earlier failed
            // check. Cancellation describes the final step outcome and must
            // therefore take precedence over that diagnostic bookkeeping.
            let status = if cancelled.contains(name) {
                "cancelled"
            } else if failed.contains(name) {
                "failed"
            } else if skip_reason.is_some() {
                "skipped"
            } else if finished.contains(name) {
                "passed"
            } else {
                "cancelled"
            };
            let step = &group.steps[name];
            let (output_kind, output) = step_output(ctx, name, step);
            if missing_report_steps.contains(name)
                && let Some(report) = step
                    .diagnostic_format
                    .and_then(diagnostics::single_document_name)
            {
                missing_reports.push(MissingReport {
                    step: name.clone(),
                    report,
                });
            }
            let parsed = parse_step_diagnostics(ctx, name, step, output.as_deref());
            let (diagnostics, baselined_diagnostics) =
                partition_baselined(ctx, name, step, parsed.diagnostics);
            steps.push(StepResult {
                name: name.clone(),
                status,
                failure_allowed: allowed_failures.contains(name),
                duration_ms: timings.get(name).copied().unwrap_or(0),
                effects: executed_effects
                    .get(name)
                    .into_iter()
                    .flatten()
                    .map(|(command, effect)| ExecutedEffect {
                        command: command.clone(),
                        effect: *effect,
                    })
                    .collect(),
                diagnostics,
                baselined_diagnostics,
                parse_warnings: parsed.warnings,
                output_kind,
                output: output.map(cap_output),
                skip_reason,
                patches: patches.swap_remove(name).unwrap_or_default(),
            });
        }
    }
    drop(missing_report_steps);
    drop(cancelled);
    drop(finished);
    drop(failed);
    drop(allowed_failures);

    let result = RunResult {
        schema_version: 1,
        kind: "run_result",
        hook: hook.to_string(),
        status: run_status(failure.as_deref(), run_was_cancelled),
        started_at,
        duration_ms,
        failure,
        reason: None,
        steps,
        baseline: ctx.baseline.is_some(),
    };
    if format != OutputFormat::Human {
        emit_result(format, &result)?;
    }
    write_reports(format, &result, reports, &missing_reports)
}

/// Emit a complete machine-readable result for a successful run that did not
/// start any commands (for example, because there were no matching files).
pub fn emit_noop_run(
    format: OutputFormat,
    hook: &str,
    started_at: String,
    duration_ms: u128,
    steps: Vec<(String, String)>,
    reason: &str,
    reports: ReportPaths,
) -> Result<()> {
    let result = RunResult {
        schema_version: 1,
        baseline: false,
        kind: "run_result",
        hook: hook.to_string(),
        status: "passed",
        started_at,
        duration_ms,
        failure: None,
        reason: Some(reason.to_string()),
        steps: steps
            .into_iter()
            .map(|(name, skip_reason)| StepResult {
                name,
                status: "skipped",
                failure_allowed: false,
                duration_ms: 0,
                effects: vec![],
                diagnostics: vec![],
                baselined_diagnostics: vec![],
                parse_warnings: vec![],
                output_kind: None,
                output: None,
                skip_reason: Some(skip_reason),
                patches: vec![],
            })
            .collect(),
    };
    if format != OutputFormat::Human {
        emit_result(format, &result)?;
    }
    write_reports(format, &result, reports, &[])
}

pub fn emit_error_run(
    format: OutputFormat,
    hook: &str,
    started_at: String,
    duration_ms: u128,
    failure: String,
    reports: ReportPaths,
) -> Result<()> {
    let result = RunResult {
        schema_version: 1,
        baseline: false,
        kind: "run_result",
        hook: hook.to_string(),
        status: "failed",
        started_at,
        duration_ms,
        failure: Some(failure),
        reason: None,
        steps: vec![],
    };
    if format != OutputFormat::Human {
        emit_result(format, &result)?;
    }
    write_reports(format, &result, reports, &[])
}

fn emit_result(format: OutputFormat, result: &RunResult) -> Result<()> {
    RESULT_EMITTED.store(true, Ordering::SeqCst);
    let stdout = std::io::stdout();
    let mut stdout = stdout.lock();
    match format {
        OutputFormat::Human => {}
        OutputFormat::Json => {
            serde_json::to_writer_pretty(&mut stdout, result)?;
            writeln!(stdout)?;
        }
        OutputFormat::Jsonl => {
            drop(stdout);
            write_jsonl_event("run_completed", result)?;
        }
    }
    Ok(())
}

fn write_jsonl_event(event: &str, data: impl Serialize) -> Result<()> {
    let mut sequence = jsonl_sequence().lock().unwrap();
    write_event(
        &mut std::io::stdout().lock(),
        &Event {
            schema_version: 1,
            event,
            sequence: *sequence,
            data,
        },
    )?;
    *sequence += 1;
    Ok(())
}

fn write_event(writer: &mut impl Write, event: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *writer, event)?;
    writeln!(writer)?;
    Ok(())
}

/// Write the run result as a JUnit XML report, treating each hk step as a
/// single test case. This deliberately does not parse tool-specific output —
/// it only reports the status, duration, and captured stdout/stderr that hk
/// already tracks for every step. See
/// <https://github.com/jdx/hk/discussions/1215>.
fn write_junit(path: &Path, run: &RunResult) -> Result<()> {
    use std::fmt::Write as _;

    let classname = format!("hk.{}", run.hook);
    let mut cases = String::new();
    let mut failures = 0usize;
    let mut errors = 0usize;
    let mut skipped = 0usize;

    for step in &run.steps {
        let time = step.duration_ms as f64 / 1000.0;
        writeln!(
            cases,
            "    <testcase name=\"{}\" classname=\"{}\" time=\"{:.3}\">",
            xml_escape(&step.name),
            xml_escape(&classname),
            time,
        )
        .unwrap();
        if step.failure_allowed {
            cases.push_str(
                "      <properties><property name=\"failure_allowed\" value=\"true\"/></properties>\n",
            );
        }
        match step.status {
            // hk treats an allowed failure as accepted and the run succeeds
            // despite it, but JUnit has no such concept: any <failure> makes
            // standard consumers report the run failed regardless of the
            // failure_allowed property, so this must not count as a failure.
            "failed" if step.failure_allowed => {
                if let Some(output) = step.output.as_deref().filter(|o| !o.is_empty()) {
                    writeln!(
                        cases,
                        "      <system-out>{}</system-out>",
                        xml_escape(output)
                    )
                    .unwrap();
                }
            }
            "failed" => {
                failures += 1;
                writeln!(
                    cases,
                    "      <failure message=\"step failed\">{}</failure>",
                    xml_escape(step.output.as_deref().unwrap_or_default()),
                )
                .unwrap();
            }
            "cancelled" => {
                skipped += 1;
                writeln!(
                    cases,
                    "      <skipped message=\"run cancelled before step completed\"/>",
                )
                .unwrap();
            }
            "skipped" => {
                skipped += 1;
                writeln!(
                    cases,
                    "      <skipped message=\"{}\"/>",
                    xml_escape(step.skip_reason.as_deref().unwrap_or("skipped")),
                )
                .unwrap();
            }
            _ => {
                if let Some(output) = step.output.as_deref().filter(|o| !o.is_empty()) {
                    writeln!(
                        cases,
                        "      <system-out>{}</system-out>",
                        xml_escape(output)
                    )
                    .unwrap();
                }
            }
        }
        cases.push_str("    </testcase>\n");
    }

    // A run can fail without any step reporting it: before any step is
    // planned (for example, `git status` failing during setup), or after
    // every step finishes (for example, `fail_on_fix` rejecting a fix that
    // modified files, or a stash restore failing). Without a synthetic test
    // case here, a JUnit consumer would see zero failures/errors and treat
    // the report as passing, hiding a real failure.
    let mut tests = run.steps.len();
    if failures == 0
        && let Some(failure) = &run.failure
    {
        tests += 1;
        errors += 1;
        writeln!(
            cases,
            "    <testcase name=\"{}\" classname=\"hk\" time=\"{:.3}\">\n      <error message=\"{}\"/>\n    </testcase>",
            xml_escape(&run.hook),
            run.duration_ms as f64 / 1000.0,
            xml_escape(failure),
        )
        .unwrap();
    }

    let time = run.duration_ms as f64 / 1000.0;
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    writeln!(
        xml,
        "<testsuites name=\"hk\" tests=\"{tests}\" failures=\"{failures}\" errors=\"{errors}\" skipped=\"{skipped}\" time=\"{time:.3}\">"
    )
    .unwrap();
    writeln!(
        xml,
        "  <testsuite name=\"{}\" tests=\"{tests}\" failures=\"{failures}\" errors=\"{errors}\" skipped=\"{skipped}\" time=\"{time:.3}\" timestamp=\"{}\">",
        xml_escape(&run.hook),
        xml_escape(&run.started_at),
    )
    .unwrap();
    xml.push_str(&cases);
    xml.push_str("  </testsuite>\n</testsuites>\n");

    xx::file::write(path, xml.as_bytes())?;
    Ok(())
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // Strip control characters that are not valid in XML 1.0 text.
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' && c != '\r' => {}
            c => out.push(c),
        }
    }
    out
}

fn run_status(failure: Option<&str>, cancelled: bool) -> &'static str {
    if failure.is_some() {
        "failed"
    } else if cancelled {
        "cancelled"
    } else {
        "passed"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_is_a_top_level_terminal_status() {
        assert_eq!(run_status(None, true), "cancelled");
        assert_eq!(run_status(Some("step failed"), true), "failed");
        assert_eq!(run_status(None, false), "passed");
    }

    fn missing(step: &str, format: crate::step::DiagnosticFormat) -> MissingReport {
        MissingReport {
            step: step.to_string(),
            report: diagnostics::single_document_name(format).unwrap(),
        }
    }

    #[test]
    fn incomplete_sarif_names_each_step_and_removes_an_earlier_report() {
        use crate::step::DiagnosticFormat;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hk.sarif");
        std::fs::write(&path, "{}").unwrap();
        let err = incomplete_sarif(
            &path,
            &[
                missing("audit", DiagnosticFormat::Sarif),
                missing("lint", DiagnosticFormat::EslintJson),
            ],
        )
        .to_string();
        assert!(err.contains(r#"step "audit" failed without printing a SARIF log"#));
        assert!(err.contains(r#"step "lint" failed without printing an ESLint JSON report"#));
        assert!(err.contains("removed the earlier report"));
        assert!(!path.exists());

        // Nothing to remove, nothing to say about it.
        let err = incomplete_sarif(&path, &[missing("audit", DiagnosticFormat::Sarif)]).to_string();
        assert!(!err.contains("earlier report"));
    }

    #[cfg(unix)]
    #[test]
    fn incomplete_sarif_leaves_a_path_that_is_not_a_regular_file() {
        use crate::step::DiagnosticFormat;
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        let link = dir.path().join("hk.sarif");
        std::fs::write(&target, "{}").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let err = incomplete_sarif(&link, &[missing("audit", DiagnosticFormat::Sarif)]).to_string();
        assert!(!err.contains("earlier report"));
        assert!(link.symlink_metadata().is_ok());
        assert!(target.exists());
    }

    fn step(name: &str, status: &'static str) -> StepResult {
        StepResult {
            name: name.to_string(),
            status,
            failure_allowed: false,
            duration_ms: 10,
            effects: vec![],
            diagnostics: vec![],
            baselined_diagnostics: vec![],
            parse_warnings: vec![],
            output_kind: None,
            output: None,
            skip_reason: None,
            patches: vec![],
        }
    }

    #[test]
    fn junit_report_counts_each_step_status() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("junit.xml");
        let mut failed = step("lint", "failed");
        failed.output = Some("boom <bad>".to_string());
        let mut skipped = step("format", "skipped");
        skipped.skip_reason = Some("no matching files".to_string());
        let cancelled = step("clippy", "cancelled");
        let run = RunResult {
            schema_version: 1,
            baseline: false,
            kind: "run_result",
            hook: "check".to_string(),
            status: "failed",
            started_at: "2024-01-01T00:00:00Z".to_string(),
            duration_ms: 250,
            failure: Some("step failed".to_string()),
            reason: None,
            steps: vec![step("build", "passed"), failed, skipped, cancelled],
        };
        write_junit(&path, &run).unwrap();
        let xml = std::fs::read_to_string(&path).unwrap();

        assert!(xml.contains(
            "<testsuite name=\"check\" tests=\"4\" failures=\"1\" errors=\"0\" skipped=\"2\""
        ));
        assert!(xml.contains("<testcase name=\"lint\""));
        // The captured output is XML-escaped rather than injected raw.
        assert!(xml.contains("boom &lt;bad&gt;"));
        assert!(xml.contains("<skipped message=\"no matching files\"/>"));
        // A step cancelled because a sibling failed never ran to completion,
        // so it's reported as skipped rather than as a failure/error.
        assert!(xml.contains("<skipped message=\"run cancelled before step completed\"/>"));
    }

    #[test]
    fn junit_report_adds_synthetic_case_for_setup_failures() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("junit.xml");
        let run = RunResult {
            schema_version: 1,
            baseline: false,
            kind: "run_result",
            hook: "check".to_string(),
            status: "failed",
            started_at: "2024-01-01T00:00:00Z".to_string(),
            duration_ms: 5,
            failure: Some("git status failed".to_string()),
            reason: None,
            steps: vec![],
        };
        write_junit(&path, &run).unwrap();
        let xml = std::fs::read_to_string(&path).unwrap();

        assert!(xml.contains("tests=\"1\" failures=\"0\" errors=\"1\""));
        assert!(xml.contains("<error message=\"git status failed\"/>"));
    }

    #[test]
    fn junit_report_adds_synthetic_case_for_post_step_failures() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("junit.xml");
        let run = RunResult {
            schema_version: 1,
            baseline: false,
            kind: "run_result",
            hook: "fix".to_string(),
            status: "failed",
            started_at: "2024-01-01T00:00:00Z".to_string(),
            duration_ms: 20,
            // e.g. `fail_on_fix` rejecting a fix, or a stash restore failing
            // after every step already finished successfully.
            failure: Some("fix modified files, aborting".to_string()),
            reason: None,
            steps: vec![step("format", "passed")],
        };
        write_junit(&path, &run).unwrap();
        let xml = std::fs::read_to_string(&path).unwrap();

        assert!(xml.contains("tests=\"2\" failures=\"0\" errors=\"1\""));
        assert!(xml.contains("<error message=\"fix modified files, aborting\"/>"));
    }

    #[test]
    fn junit_report_does_not_count_allowed_failures() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("junit.xml");
        let mut allowed = step("flaky", "failed");
        allowed.failure_allowed = true;
        allowed.output = Some("transient error".to_string());
        let run = RunResult {
            schema_version: 1,
            baseline: false,
            kind: "run_result",
            hook: "check".to_string(),
            status: "passed",
            started_at: "2024-01-01T00:00:00Z".to_string(),
            duration_ms: 10,
            failure: None,
            reason: None,
            steps: vec![allowed],
        };
        write_junit(&path, &run).unwrap();
        let xml = std::fs::read_to_string(&path).unwrap();

        assert!(xml.contains("tests=\"1\" failures=\"0\" errors=\"0\" skipped=\"0\""));
        assert!(xml.contains("<system-out>transient error</system-out>"));
        assert!(!xml.contains("<failure"));
    }

    #[test]
    fn short_output_is_not_capped() {
        let output = "x".repeat(MAX_STEP_OUTPUT_BYTES);
        assert_eq!(cap_output(output.clone()), output);
    }

    #[test]
    fn long_output_is_cut_with_a_marker_stating_the_cap() {
        let capped = cap_output("x".repeat(MAX_STEP_OUTPUT_BYTES * 3));
        assert!(capped.starts_with(&"x".repeat(MAX_STEP_OUTPUT_BYTES)));
        assert!(capped.contains("output truncated"));
        assert!(capped.contains(&format!("cap {MAX_STEP_OUTPUT_BYTES} bytes")));
        assert!(capped.len() < MAX_STEP_OUTPUT_BYTES + 200);
    }

    #[test]
    fn output_is_cut_on_a_utf8_character_boundary() {
        // 3-byte characters, with the cap landing in the middle of one.
        let input = "€".repeat(MAX_STEP_OUTPUT_BYTES);
        let capped = cap_output(input);
        let (kept, marker) = capped.split_once("\n[hk:").unwrap();
        assert!(kept.len() <= MAX_STEP_OUTPUT_BYTES);
        assert!(kept.chars().all(|c| c == '€'));
        assert!(marker.contains("output truncated"));
    }
}
