use clx::progress::{ProgressJob, ProgressJobBuilder, ProgressOutput, ProgressStatus};
use indexmap::IndexMap;
use itertools::Itertools;
use jdx_err::WrapErr;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error, ser};
use serde_with::{DisplayFromStr, PickFirst, serde_as};
use std::{
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    ffi::OsString,
    fmt,
    path::{Component, Path, PathBuf},
    sync::{
        Arc, Mutex as StdMutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
use tokio::sync::{Mutex, OwnedSemaphorePermit, RwLock, Semaphore};
use tokio_util::sync::CancellationToken;

use crate::{
    Result, env,
    file_rw_locks::FileRwLocks,
    git::{Git, GitStatus, StashMethod},
    glob,
    hook_options::HookOptions,
    plan::{ParallelGroup, Plan, PlannedStep, Reason, ReasonKind, StepStatus},
    settings::Settings,
    stage_queue::StageQueue,
    step::{Command, CommandEffect, EXPR_CTX, OutputSummary, RunType, Step, eval_condition},
    step_context::StepContext,
    step_group::{StepGroup, StepGroupContext},
    timings::TimingRecorder,
    ui::style,
    version,
};

/// Set once a hook has already logged the error it is about to return, so
/// `main` does not print it a second time.
pub static ERROR_REPORTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

#[derive(Debug, Clone, Eq, PartialEq, strum::Display)]
#[strum(serialize_all = "kebab-case")]
pub enum SkipReason {
    #[strum(serialize = "disabled-by-env")]
    DisabledByEnv(String),
    #[strum(serialize = "disabled-by-cli")]
    DisabledByCli(String),
    #[strum(serialize = "disabled-by-config")]
    DisabledByConfig,
    ProfileNotEnabled(Vec<String>),
    ProfileExplicitlyDisabled,
    #[strum(serialize = "no-command-for-run-type")]
    NoCommandForRunType(RunType),
    NoFilesToProcess,
    ConditionFalse,
    #[strum(serialize = "missing-required-env")]
    MissingRequiredEnv(Vec<String>),
}

impl SkipReason {
    pub fn message(&self) -> String {
        match self {
            SkipReason::DisabledByEnv(src) | SkipReason::DisabledByCli(src) => {
                format!("skipped: disabled via {src}")
            }
            SkipReason::DisabledByConfig => "skipped: disabled via skip configuration".to_string(),
            SkipReason::MissingRequiredEnv(envs) => {
                format!(
                    "skipped: missing required environment variable(s): {}",
                    envs.join(", ")
                )
            }
            SkipReason::ProfileNotEnabled(profiles) => {
                if profiles.is_empty() {
                    "skipped: disabled by profile".to_string()
                } else {
                    format!(
                        "skipped: profile{} not enabled ({})",
                        if profiles.len() > 1 { "s" } else { "" },
                        profiles.join(", ")
                    )
                }
            }
            SkipReason::ProfileExplicitlyDisabled => "skipped: disabled by profile".to_string(),
            SkipReason::NoCommandForRunType(_) => "skipped: no command for run type".to_string(),
            SkipReason::NoFilesToProcess => "skipped: no files to process".to_string(),
            SkipReason::ConditionFalse => "skipped: condition is false".to_string(),
        }
    }

    pub fn should_display(&self) -> bool {
        let settings = Settings::get();
        // Use strum's Display trait to get the kebab-case string
        let key = self.to_string();
        settings.display_skip_reasons.contains(&key)
    }
}

#[serde_as]
#[derive(Debug, Clone, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(debug_assertions, serde(deny_unknown_fields))]
pub struct Hook {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub steps: IndexMap<String, StepOrGroup>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub fix: Option<bool>,
    pub stash: Option<StashSetting>,
    pub stage: Option<bool>,
    #[serde(default)]
    pub fail_on_fix: bool,
    #[serde(default)]
    pub env: IndexMap<String, String>,
    /// Most steps to run at once for this hook, below CLI, env, and git config.
    pub jobs: Option<usize>,
    /// Hide each step's output once it succeeds, below `HK_HIDE_WHEN_DONE`.
    pub hide_when_done: Option<bool>,
    #[serde_as(as = "Option<PickFirst<(_, DisplayFromStr)>>")]
    pub report: Option<Command>,
    /// Longest the whole hook may run, as written in the config (for example `"10s"`).
    #[serde(default, deserialize_with = "deserialize_timeout")]
    pub timeout: Option<String>,
}

/// Stops the spawned task when dropped, however `run` returns.
struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Parses a hook timeout such as `"10s"`, `"500ms"` or `"1m30s"`.
///
/// Units are `ms`, `s`, `m` and `h`; several may be combined, and the total must be positive.
pub fn parse_timeout(input: &str) -> std::result::Result<std::time::Duration, String> {
    let invalid = || {
        format!(
            "invalid timeout {input:?}: use a number with a unit (ms, s, m, h), such as \"10s\" or \"1m30s\""
        )
    };
    let mut rest = input.trim();
    let mut total = std::time::Duration::ZERO;
    if rest.is_empty() {
        return Err(invalid());
    }
    while !rest.is_empty() {
        let digits = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let value: u64 = rest[..digits].parse().map_err(|_| invalid())?;
        rest = &rest[digits..];
        let unit_len = rest
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(rest.len());
        let part = match &rest[..unit_len] {
            "ms" => std::time::Duration::from_millis(value),
            "s" => std::time::Duration::from_secs(value),
            "m" => std::time::Duration::from_secs(value.saturating_mul(60)),
            "h" => std::time::Duration::from_secs(value.saturating_mul(3600)),
            _ => return Err(invalid()),
        };
        total = total.saturating_add(part);
        rest = &rest[unit_len..];
    }
    if total.is_zero() {
        return Err(format!(
            "invalid timeout {input:?}: must be greater than zero"
        ));
    }
    // Run deadlines are `Instant`s, which cannot represent arbitrarily distant times
    if Instant::now().checked_add(total).is_none() {
        return Err(format!("invalid timeout {input:?}: too large"));
    }
    Ok(total)
}

fn deserialize_timeout<'de, D>(deserializer: D) -> std::result::Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    if let Some(value) = &value {
        parse_timeout(value).map_err(D::Error::custom)?;
    }
    Ok(value)
}

fn default_true() -> bool {
    true
}

impl Default for Hook {
    fn default() -> Self {
        Self {
            name: String::new(),
            steps: IndexMap::new(),
            enabled: true,
            fix: None,
            stash: None,
            stage: None,
            fail_on_fix: false,
            env: IndexMap::new(),
            jobs: None,
            hide_when_done: None,
            report: None,
            timeout: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum StashSetting {
    Method(StashMethod),
    Bool(bool),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum StepOrGroup {
    Step(Box<Step>),
    Group(Box<StepGroup>),
}

impl Serialize for StepOrGroup {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let (ty, inner) = match self {
            StepOrGroup::Step(step) => (
                "step",
                serde_json::to_value(step).map_err(ser::Error::custom)?,
            ),
            StepOrGroup::Group(group) => (
                "group",
                serde_json::to_value(group).map_err(ser::Error::custom)?,
            ),
        };
        let mut value = inner;
        match &mut value {
            serde_json::Value::Object(obj) => {
                obj.insert(
                    "_type".to_string(),
                    serde_json::Value::String(ty.to_string()),
                );
                value.serialize(serializer)
            }
            _ => Err(ser::Error::custom(
                "step or group must serialize to an object",
            )),
        }
    }
}

impl<'de> Deserialize<'de> for StepOrGroup {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let object = value.as_object();
        let has_steps = object.is_some_and(|obj| obj.contains_key("steps"));
        let is_group = match object.and_then(|obj| obj.get("_type")) {
            Some(serde_json::Value::String(ty)) if ty == "group" => true,
            Some(serde_json::Value::String(ty)) if ty == "step" => has_steps,
            Some(serde_json::Value::String(other)) => {
                return Err(D::Error::custom(format!(
                    "unknown step or group _type {other:?}"
                )));
            }
            Some(_) => return Err(D::Error::custom("step or group _type must be a string")),
            None => has_steps,
        };

        if is_group {
            serde_json::from_value(value)
                .map(|group| StepOrGroup::Group(Box::new(group)))
                .map_err(D::Error::custom)
        } else {
            serde_json::from_value(value)
                .map(|step| StepOrGroup::Step(Box::new(step)))
                .map_err(D::Error::custom)
        }
    }
}

impl StepOrGroup {
    pub fn init(&mut self, name: &str) -> Result<()> {
        match self {
            StepOrGroup::Step(step) => step.init(name)?,
            StepOrGroup::Group(group) => group.init(name)?,
        }
        Ok(())
    }
}

/// A `check_diff` patch and the directory, relative to the repo root, its
/// command ran in.
pub type CheckDiffPatch = (Option<String>, String);

type CommandEffectsByStep = IndexMap<String, Vec<(String, Option<CommandEffect>)>>;

/// One command's diagnostic output and the directory it ran in.
#[derive(Debug, Clone)]
pub struct DiagnosticSegment {
    pub dir: Option<String>,
    /// stdout and stderr interleaved.
    pub output: String,
    pub stdout: String,
    pub stderr: String,
}

impl DiagnosticSegment {
    /// The text to parse with `format`; see [`crate::diagnostics::parsed_text`].
    pub fn parsed_text(&self, format: crate::step::DiagnosticFormat) -> &str {
        crate::diagnostics::parsed_text(format, &self.stdout, &self.output)
    }
}

pub struct HookContext {
    pub file_locks: FileRwLocks,
    /// Commands and staging share access; patch apply/rollback requires exclusive access
    /// because a patch can touch paths outside its job's input-file locks.
    pub diff_lock: Arc<RwLock<()>>,
    pub git: Arc<Mutex<Git>>,
    pub groups: Vec<StepGroup>,
    pub tctx: crate::tera::Context,
    pub run_type: RunType,
    semaphore: Arc<Semaphore>,
    pub failed: CancellationToken,
    /// Set when a step failure, not Ctrl-C, cancelled the other steps.
    pub fail_fast_aborted: std::sync::atomic::AtomicBool,
    pub hk_progress: Option<Arc<ProgressJob>>,
    pub step_contexts: std::sync::Mutex<IndexMap<String, Arc<StepContext>>>,
    pub files_in_contention: std::sync::Mutex<HashSet<PathBuf>>,
    total_jobs: std::sync::Mutex<usize>,
    completed_jobs: std::sync::Mutex<usize>,
    expr_ctx: std::sync::Mutex<expr::Context>,
    pub timing: Arc<TimingRecorder>,
    pub skip_steps: IndexMap<String, SkipReason>,
    skipped_steps: std::sync::Mutex<IndexMap<String, SkipReason>>,
    /// Aggregated output per step name (in insertion order)
    pub output_by_step: std::sync::Mutex<IndexMap<String, (OutputSummary, String)>>,
    /// Additional raw output retained only for structured diagnostics. This is
    /// separate so a successful fixer does not resurrect a suppressed
    /// check-first failure in the human summary.
    pub diagnostic_output_by_step: std::sync::Mutex<IndexMap<String, String>>,
    /// The same output as `diagnostic_output_by_step`, kept per command with the
    /// directory it ran in so parsed diagnostic paths can be made repo-relative.
    pub diagnostic_segments_by_step: std::sync::Mutex<IndexMap<String, Vec<DiagnosticSegment>>>,
    /// Steps with a single-document `diagnostic_format` (see
    /// [`crate::diagnostics::single_document_name`]) whose `check` command
    /// failed without printing that document, so their findings are unknown.
    pub missing_report_steps: std::sync::Mutex<HashSet<String>>,
    /// Under `--check-diff-only`, each `check_diff` patch a step printed and
    /// the directory, relative to the repo root, it ran in.
    pub check_diff_patches_by_step: std::sync::Mutex<IndexMap<String, Vec<CheckDiffPatch>>>,
    /// Command fields and effects actually selected for execution per step.
    pub command_effects_by_step: std::sync::Mutex<CommandEffectsByStep>,
    /// Names of steps that failed during this run. Tracked here because
    /// `step_contexts` are shift_remove'd as soon as each step finishes, so
    /// status info is not available to the end-of-run summary.
    pub failed_steps: std::sync::Mutex<HashSet<String>>,
    /// Failed steps whose command failure was explicitly allowed.
    pub allowed_failure_steps: std::sync::Mutex<HashSet<String>>,
    /// Steps that reached a terminal successful state. Timing alone is not a
    /// completion signal because an in-flight command can be aborted.
    pub finished_steps: std::sync::Mutex<HashSet<String>>,
    /// Steps explicitly aborted by cancellation or fail-fast.
    pub cancelled_steps: std::sync::Mutex<HashSet<String>>,
    /// Collected fix suggestions to display at end of run
    pub fix_suggestions: std::sync::Mutex<Vec<String>>,
    /// Whether a failed step reported Git's index lock. This is tracked at the
    /// hook level so concurrent failures still produce only one actionable hint.
    git_index_lock_contention: AtomicBool,
    /// Steps whose sandboxed command failed with output that looks like a
    /// refused write or connection.
    sandbox_denials: StdMutex<BTreeSet<String>>,
    /// Steps that failed because a command they run is not installed, with
    /// the mise tools that install it.
    missing_tools: StdMutex<IndexMap<String, &'static [&'static str]>>,
    pub should_stage: bool,
    /// Untracked files at the start of the hook run, used to avoid staging
    /// pre-existing untracked files that were not created by a fixer.
    pub initial_untracked: BTreeSet<PathBuf>,
    /// Files whose unstaged changes are still in the worktree while steps run,
    /// that is, those hk didn't stash. Staging one of these after a fix would
    /// also stage the user's unstaged changes.
    pub initial_unstaged: StdMutex<BTreeSet<PathBuf>>,
    /// Files steps have queued for staging under `git`; see `Step::stage_files`.
    pub stage_queue: StageQueue,
    /// Checks that passed in a fix run, rerun if a fixer changes their files.
    pub passed_checks: Arc<crate::passed_checks::PassedChecks>,
    /// Whether to record passed checks at all (the `recheck_after_fix`
    /// setting). With nothing recorded, no fixer's files are watched.
    pub recheck_after_fix: bool,
    /// The ranges of a `pre-push` that updates more than one ref, which a
    /// step needing one ref range cannot scan with a single command.
    pub ref_ranges: Vec<(String, String)>,
    /// Whether commands declared `read` run in the OS sandbox (`--sandbox`).
    pub sandbox: bool,
    /// The findings baseline of a check run, when one is in use.
    pub baseline: Option<Arc<crate::baseline::Run>>,
}

impl HookContext {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        files: impl IntoIterator<Item = PathBuf>,
        git: Arc<Mutex<Git>>,
        groups: Vec<StepGroup>,
        tctx: crate::tera::Context,
        expr_ctx: expr::Context,
        run_type: RunType,
        hk_progress: Option<Arc<ProgressJob>>,
        skip_steps: IndexMap<String, SkipReason>,
        should_stage: bool,
        initial_untracked: BTreeSet<PathBuf>,
        initial_unstaged: BTreeSet<PathBuf>,
    ) -> Self {
        let settings = Settings::get();
        let expr_ctx = expr_ctx;
        let mut timing = TimingRecorder::new(env::HK_TIMING_JSON.clone());
        // Pre-populate timing metadata once before any jobs start
        for group in &groups {
            for step in group.steps.values() {
                timing.set_step_profiles(&step.name, step.profiles.as_deref());
                timing.set_step_interactive(&step.name, step.interactive);
            }
        }
        Self {
            file_locks: FileRwLocks::new(files),
            diff_lock: Arc::new(RwLock::new(())),
            git,
            hk_progress,
            total_jobs: StdMutex::new(groups.iter().map(|g| g.steps.len()).sum()),
            completed_jobs: StdMutex::new(0),
            groups,
            tctx,
            run_type,
            step_contexts: StdMutex::new(Default::default()),
            files_in_contention: StdMutex::new(Default::default()),
            semaphore: Arc::new(Semaphore::new(settings.jobs().get())),
            failed: CancellationToken::new(),
            fail_fast_aborted: Default::default(),
            expr_ctx: StdMutex::new(expr_ctx),
            timing: Arc::new(timing),
            skip_steps,
            skipped_steps: StdMutex::new(IndexMap::new()),
            output_by_step: StdMutex::new(IndexMap::new()),
            diagnostic_output_by_step: StdMutex::new(IndexMap::new()),
            diagnostic_segments_by_step: StdMutex::new(IndexMap::new()),
            missing_report_steps: StdMutex::new(HashSet::new()),
            check_diff_patches_by_step: StdMutex::new(IndexMap::new()),
            command_effects_by_step: StdMutex::new(IndexMap::new()),
            failed_steps: StdMutex::new(HashSet::new()),
            allowed_failure_steps: StdMutex::new(HashSet::new()),
            finished_steps: StdMutex::new(HashSet::new()),
            cancelled_steps: StdMutex::new(HashSet::new()),
            fix_suggestions: StdMutex::new(Vec::new()),
            git_index_lock_contention: AtomicBool::new(false),
            sandbox_denials: Default::default(),
            missing_tools: StdMutex::new(IndexMap::new()),
            should_stage,
            initial_untracked,
            initial_unstaged: StdMutex::new(initial_unstaged),
            stage_queue: StageQueue::default(),
            passed_checks: Default::default(),
            recheck_after_fix: settings.recheck_after_fix,
            ref_ranges: Vec::new(),
            sandbox: false,
            baseline: None,
        }
    }

    pub fn files(&self) -> Vec<PathBuf> {
        self.file_locks.files()
    }

    pub fn add_files(&self, added_paths: &[PathBuf], created_paths: &[PathBuf]) {
        self.file_locks.add_files(added_paths);
        self.file_locks.add_files(created_paths);
        // self.expr_ctx
        //     .lock()
        //     .unwrap()
        //     .insert("files", expr::to_value(&files).unwrap());
    }

    pub async fn semaphore(&self) -> OwnedSemaphorePermit {
        if let Some(permit) = self.try_semaphore() {
            permit
        } else {
            self.semaphore.clone().acquire_owned().await.unwrap()
        }
    }

    pub fn expr_ctx(&self) -> expr::Context {
        self.expr_ctx.lock().unwrap().clone()
    }

    pub fn try_semaphore(&self) -> Option<OwnedSemaphorePermit> {
        self.semaphore.clone().try_acquire_owned().ok()
    }

    pub fn inc_total_jobs(&self, n: usize) {
        if n > 0 {
            let mut total_jobs = self.total_jobs.lock().unwrap();
            *total_jobs += n;
            let total_jobs = *total_jobs;
            if let Some(hk_progress) = &self.hk_progress {
                hk_progress.progress_total(total_jobs);
            }
        }
    }

    pub fn inc_completed_jobs(&self, n: usize) {
        if n > 0 {
            let mut completed_jobs = self.completed_jobs.lock().unwrap();
            *completed_jobs += n;
            let completed_jobs = *completed_jobs;
            if let Some(hk_progress) = &self.hk_progress {
                hk_progress.progress_current(completed_jobs);
            }
        }
    }

    pub fn dec_total_jobs(&self, n: usize) {
        if n > 0 {
            let mut total_jobs = self.total_jobs.lock().unwrap();
            *total_jobs = total_jobs.saturating_sub(n);
            let total_jobs = *total_jobs;
            if let Some(hk_progress) = &self.hk_progress {
                hk_progress.progress_total(total_jobs);
            }
        }
    }

    pub fn track_skip(&self, step_name: &str, reason: SkipReason) {
        self.skipped_steps
            .lock()
            .unwrap()
            .insert(step_name.to_string(), reason);
    }

    pub fn get_skipped_steps(&self) -> IndexMap<String, SkipReason> {
        self.skipped_steps.lock().unwrap().clone()
    }

    pub fn append_step_output(&self, step_name: &str, mode: OutputSummary, text: &str) {
        if text.is_empty() {
            return;
        }
        let mut map = self.output_by_step.lock().unwrap();
        map.entry(step_name.to_string())
            .and_modify(|(_, s)| s.push_str(text))
            .or_insert_with(|| (mode, text.to_string()));
    }

    /// Record a check command's output for `diagnostic_format` parsing. `dir` is the
    /// directory (relative to the repo root) the command ran in, if the step has one.
    /// `text` is `stdout` and `stderr` interleaved.
    pub fn append_diagnostic_output(
        &self,
        step_name: &str,
        dir: Option<&str>,
        stdout: &str,
        stderr: &str,
        text: &str,
    ) {
        if text.is_empty() {
            return;
        }
        {
            let mut segments = self.diagnostic_segments_by_step.lock().unwrap();
            let segments = segments.entry(step_name.to_string()).or_default();
            if !segments
                .iter()
                .any(|s| s.dir.as_deref() == dir && s.output == text && s.stdout == stdout)
            {
                segments.push(DiagnosticSegment {
                    dir: dir.map(str::to_string),
                    output: text.to_string(),
                    stdout: stdout.to_string(),
                    stderr: stderr.to_string(),
                });
            }
        }
        let mut map = self.diagnostic_output_by_step.lock().unwrap();
        map.entry(step_name.to_string())
            .and_modify(|output| {
                if !output.contains(text) {
                    output.push_str(text);
                }
            })
            .or_insert_with(|| text.to_string());
    }

    /// Under `--check-diff-only`, record the patch `stdout` a `check_diff`
    /// command of `step_name` printed in `dir`, so `hk lsp` can resolve its
    /// paths against that directory. Output that is not a patch is not
    /// recorded, so a step that failed without one reports no patch.
    pub fn record_check_diff_patch(&self, step_name: &str, dir: Option<&str>, stdout: &str) {
        if !crate::step::check_diff_only() || !crate::step::looks_like_patch(stdout) {
            return;
        }
        let mut patches = self.check_diff_patches_by_step.lock().unwrap();
        let patches = patches.entry(step_name.to_string()).or_default();
        let patch = (dir.map(str::to_string), stdout.to_string());
        if !patches.contains(&patch) {
            patches.push(patch);
        }
    }

    /// Record that a `check` command of `step_name` failed without printing the
    /// report its single-document `diagnostic_format` promises.
    pub fn mark_report_missing(&self, step_name: &str) {
        self.missing_report_steps
            .lock()
            .unwrap()
            .insert(step_name.to_string());
    }

    pub fn record_step_effect(
        &self,
        step_name: &str,
        command: &str,
        effect: Option<CommandEffect>,
    ) {
        let record = (command.to_string(), effect);
        let mut effects = self.command_effects_by_step.lock().unwrap();
        let records = effects.entry(step_name.to_string()).or_default();
        if !records.contains(&record) {
            records.push(record);
        }
    }

    pub fn mark_step_failed(&self, step_name: &str) {
        self.failed_steps
            .lock()
            .unwrap()
            .insert(step_name.to_string());
    }

    pub fn mark_step_failure_allowed(&self, step_name: &str) {
        self.allowed_failure_steps
            .lock()
            .unwrap()
            .insert(step_name.to_string());
    }

    pub fn mark_step_finished(&self, step_name: &str) {
        self.finished_steps
            .lock()
            .unwrap()
            .insert(step_name.to_string());
    }

    pub fn mark_step_cancelled(&self, step_name: &str) {
        self.cancelled_steps
            .lock()
            .unwrap()
            .insert(step_name.to_string());
    }

    pub fn add_fix_suggestion(&self, suggestion: String) {
        self.fix_suggestions.lock().unwrap().push(suggestion);
    }

    pub fn take_fix_suggestions(&self) -> Vec<String> {
        self.fix_suggestions.lock().unwrap().clone()
    }

    pub fn mark_git_index_lock_contention(&self) {
        self.git_index_lock_contention
            .store(true, Ordering::Relaxed);
    }

    pub fn saw_git_index_lock_contention(&self) -> bool {
        self.git_index_lock_contention.load(Ordering::Relaxed)
    }

    /// Record that a sandboxed command of `step_name` failed with output that
    /// suggests the sandbox refused something.
    pub fn mark_sandbox_denial(&self, step_name: &str) {
        self.sandbox_denials
            .lock()
            .unwrap()
            .insert(step_name.to_string());
    }

    /// Record that `step_name` failed because a command it runs is missing.
    /// `program` is that command when hk knows it (argv steps).
    pub fn mark_missing_tool(&self, step_name: &str, program: Option<&str>) {
        let tools = crate::builtins::mise_tools_for_step(step_name, program);
        if !tools.is_empty() {
            self.missing_tools
                .lock()
                .unwrap()
                .insert(step_name.to_string(), tools);
        }
    }

    /// Steps that failed for a missing builtin tool, and the mise tools to install.
    /// A step that recovered, such as a check-first step whose fixer ran
    /// after its check command was missing, isn't included.
    pub fn missing_tools(&self) -> (Vec<String>, Vec<&'static str>) {
        let failed = self.failed_steps.lock().unwrap();
        let missing = self.missing_tools.lock().unwrap();
        let missing: Vec<_> = missing
            .iter()
            .filter(|(step, _)| failed.contains(*step))
            .collect();
        let steps = missing.iter().map(|(step, _)| (*step).clone()).collect();
        let mut tools: Vec<&'static str> = Vec::new();
        for tool in missing.iter().flat_map(|(_, tools)| tools.iter()) {
            if !tools.contains(tool) {
                tools.push(tool);
            }
        }
        (steps, tools)
    }
}

/// The global job registry outlives a hook. Close its activity even if
/// file selection, safe-mode validation or stash setup returns early.
struct HookProgress(Option<Arc<ProgressJob>>);

impl HookProgress {
    fn finish(&mut self, success: bool) {
        if let Some(job) = self.0.take() {
            job.set_status(if success {
                ProgressStatus::Done
            } else {
                ProgressStatus::Failed
            });
        }
    }
}

impl Drop for HookProgress {
    fn drop(&mut self) {
        self.finish(false);
    }
}

pub(crate) fn progress_hosted() -> bool {
    #[cfg(unix)]
    return clx::progress::pipe::attached();
    #[cfg(not(unix))]
    false
}

/// An attached host receives counters and labels only. Like the local
/// spinner, it needs the normal summary to preserve a passing step's output.
fn streams_step_output() -> bool {
    !progress_hosted() && clx::progress::output() == ProgressOutput::Text
}

impl Hook {
    pub fn init(&mut self, hook_name: &str) -> Result<()> {
        self.name = hook_name.to_string();
        if let Some(report) = &self.report {
            validate_report_command(report)
                .map_err(|err| jdx_err::err!("hook `{hook_name}`: report: {err}"))?;
        }
        for (name, step_or_group) in self.steps.iter_mut() {
            step_or_group.init(name)?;
            // Merge hook-level env into steps (step-level env takes precedence)
            if !self.env.is_empty() {
                match step_or_group {
                    StepOrGroup::Step(step) => {
                        for (key, value) in &self.env {
                            step.env.entry(key.clone()).or_insert_with(|| value.clone());
                        }
                    }
                    StepOrGroup::Group(group) => {
                        for step in group.steps.values_mut() {
                            for (key, value) in &self.env {
                                step.env.entry(key.clone()).or_insert_with(|| value.clone());
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn run_type(&self, opts: &HookOptions) -> RunType {
        // `--check` and `--fix` are hook options rather than global flags, so
        // they never reach the settings layer (CLI_SNAPSHOT carries only the
        // global ones). Honor them first so a flag still outranks the env and
        // git config sources consulted below.
        if opts.check {
            return RunType::Check;
        }
        if opts.fix {
            return RunType::Fix;
        }
        let settings = Settings::get();
        // `check` wins over `fix` when both are set, since the safer reading of
        // a contradictory configuration is to leave files alone.
        if settings.check {
            return RunType::Check;
        }
        let fix = self.fix.unwrap_or(self.name == "fix");
        if settings.fix && fix {
            RunType::Fix
        } else {
            RunType::Check
        }
    }

    /// Every step this hook can run by name: top-level steps and the steps
    /// inside groups. Subproject steps keep their `subdir:` prefix.
    fn step_names(&self) -> indexmap::IndexSet<&str> {
        self.steps
            .iter()
            .flat_map(|(name, step_or_group)| match step_or_group {
                StepOrGroup::Step(_) => vec![name.as_str()],
                StepOrGroup::Group(group) => group.steps.keys().map(String::as_str).collect(),
            })
            .collect()
    }

    /// Reject `--step` names that match no step in this hook. Without this a
    /// typo selects nothing, and `hk check --step typo` passes after running
    /// zero steps, which in CI looks like a green check.
    fn validate_requested_steps(&self, opts: &HookOptions) -> Result<()> {
        let known = self.step_names();
        let unknown: Vec<&String> = opts
            .step
            .iter()
            .filter(|name| !known.contains(name.as_str()))
            .collect();
        if unknown.is_empty() {
            return Ok(());
        }
        let group_names: indexmap::IndexSet<&str> = self
            .steps
            .iter()
            .filter(|(_, s)| matches!(s, StepOrGroup::Group(_)))
            .map(|(name, _)| name.as_str())
            .collect();
        let mut message = String::new();
        for name in unknown {
            message.push_str(&format!("unknown step '{name}' for hook '{}'.", self.name));
            let namespaced: Vec<&str> = known
                .iter()
                .copied()
                .filter(|k| k.rsplit_once(':').is_some_and(|(_, step)| step == name))
                .collect();
            if let Some(group) = group_names.get(name.as_str()) {
                let inner = self
                    .steps
                    .get(*group)
                    .and_then(|g| match g {
                        StepOrGroup::Group(g) => Some(g.steps.keys().join(", ")),
                        StepOrGroup::Step(_) => None,
                    })
                    .unwrap_or_default();
                message.push_str(&format!(
                    " '{name}' is a group; name its steps instead: {inner}."
                ));
            } else if !namespaced.is_empty() {
                message.push_str(&format!(
                    " Did you mean {}?",
                    namespaced.iter().map(|n| format!("'{n}'")).join(" or ")
                ));
            } else {
                message.push_str(&crate::suggest::did_you_mean_hint(
                    name,
                    known.iter().copied(),
                ));
            }
            message.push('\n');
        }
        if known.is_empty() {
            message.push_str(&format!("Hook '{}' has no steps.", self.name));
        } else {
            message.push_str(&format!("Available steps: {}", known.iter().join(", ")));
        }
        jdx_err::bail!("{message}")
    }

    /// Warn about `--skip-step` names that match no step. Unlike `--step`, a
    /// stale skip is harmless, so it stays a warning.
    fn warn_unknown_skipped_steps(&self, opts: &HookOptions) {
        let known = self.step_names();
        for name in &opts.skip_step {
            if !known.contains(name.as_str()) {
                warn!(
                    "--skip-step {name}: no such step in hook '{}'.{}",
                    self.name,
                    crate::suggest::did_you_mean_hint(name, known.iter().copied())
                );
            }
        }
    }

    fn get_step_groups(&self, opts: &HookOptions) -> Vec<StepGroup> {
        let mut steps = self.steps.values().cloned().collect_vec();
        if !opts.step.is_empty() {
            steps = steps
                .into_iter()
                .filter_map(|s| match s {
                    StepOrGroup::Step(ref step) => opts.step.contains(&step.name).then_some(s),
                    StepOrGroup::Group(mut group) => {
                        group.steps.retain(|s, _| opts.step.contains(s));
                        Some(StepOrGroup::Group(group))
                    }
                })
                .collect_vec();
        }
        StepGroup::build_all(steps)
    }

    fn resolve_stash_method(&self, env_stash: Option<StashMethod>) -> StashMethod {
        if let Some(env_val) = env_stash {
            return env_val;
        }
        match &self.stash {
            Some(StashSetting::Method(m)) => *m,
            Some(StashSetting::Bool(b)) => {
                if *b {
                    StashMethod::Git
                } else {
                    StashMethod::None
                }
            }
            None => StashMethod::None,
        }
    }

    fn resolve_stash_method_for_opts(&self, opts: &HookOptions) -> Result<StashMethod> {
        Ok(if opts.unstaged {
            StashMethod::None
        } else if opts.staged {
            // The global git hook passes `--staged` with `--from-hook`. It must
            // still honor the hook's own `stash` setting, or a fixer stages
            // unstaged hunks of a partially staged file. `HK_STASH` is ignored
            // there so a global value cannot override a repository's choice.
            if opts.from_hook {
                self.resolve_stash_method(None)
            } else {
                StashMethod::None
            }
        } else if let Some(stash_str) = &opts.stash {
            stash_str
                .parse::<StashMethod>()
                .unwrap_or(StashMethod::None)
        } else {
            let env_stash = match &*env::HK_STASH {
                Ok(method) => *method,
                Err(err) => jdx_err::bail!("{err}"),
            };
            let stash = match env_stash {
                Some(method) => Some(method),
                None => Settings::git_stash()?
                    .map(|value| {
                        env::parse_stash_method("hk.stash", &value).map_err(|e| jdx_err::err!(e))
                    })
                    .transpose()?,
            };
            self.resolve_stash_method(stash)
        })
    }

    fn defaults_to_staged_files(&self) -> bool {
        self.name == "pre-commit"
    }

    /// Whether this run reads untracked files from `git status`.
    ///
    /// Finding them makes `git status` walk the whole worktree, which costs far
    /// more than reading the index on a large repository, so it is skipped when
    /// nothing below can see the result. The status then lists no untracked
    /// files, which is what `HK_STASH_UNTRACKED=false` already produces.
    fn needs_untracked_scan(
        &self,
        opts: &HookOptions,
        stash_method: StashMethod,
        should_stage: bool,
    ) -> bool {
        if !Settings::get().stash_untracked {
            return false;
        }
        // Stashing sets untracked files aside, and staging tells files that
        // were already untracked from ones a fixer created.
        if stash_method != StashMethod::None || should_stage {
            return true;
        }
        if file_selection_reads_untracked(opts, self.defaults_to_staged_files()) {
            return true;
        }
        // Conditions and command templates can read `git.untracked_files`.
        serde_json::to_string(self).map_or(true, |hook| hook.contains("untracked"))
    }

    pub async fn plan(&self, opts: HookOptions) -> Result<()> {
        // Suppress progress output so plan output (especially JSON) is clean.
        clx::progress::set_output(ProgressOutput::Text);
        let settings = Settings::get();
        let run_type = self.run_type(&opts);
        self.validate_requested_steps(&opts)?;
        self.warn_unknown_skipped_steps(&opts);
        let groups = self.get_step_groups(&opts);
        let repo = Arc::new(Mutex::new(Git::new()?));
        let git_status = repo.lock().await.status()?;
        let stash_method = self.resolve_stash_method_for_opts(&opts)?;
        let progress = ProgressJobBuilder::new()
            .status(ProgressStatus::Hide)
            .build();
        let files: Vec<PathBuf> = self
            .file_list(&opts, repo.clone(), &git_status, stash_method, &progress)
            .await?
            .into_iter()
            .collect();

        let skip_steps = build_skip_steps(&settings, &opts);
        if opts.safe {
            validate_safe_commands(&groups, self.report.as_ref(), &files, run_type, &skip_steps)?;
        }

        let expr_ctx = build_expr_ctx(&git_status, &opts.hook_vars_with_refs());

        let mut plan = Plan::new(self.name.clone(), run_type.as_str().to_string())
            .with_profiles(settings.enabled_profiles().iter().cloned().collect());

        let mut order_index: usize = 0;
        for (group_idx, group) in groups.iter().enumerate() {
            let group_id = format!("group_{}", group_idx);
            let multi = group.steps.len() > 1;
            let mut group_step_ids: Vec<String> = Vec::new();
            let files_in_contention = group.files_in_contention_for(&files, run_type)?;

            for (step_name, step) in &group.steps {
                let (status, reasons, file_count) =
                    self.analyze_step(step, &files, run_type, &skip_steps, &expr_ctx, &opts);

                let jobs =
                    step.build_step_jobs(&files, run_type, &files_in_contention, &skip_steps)?;
                // A step may produce jobs with different check-first choices.
                // Report the most restrictive selected effect so the single
                // plan field remains conservative without describing commands
                // that no runnable job will execute.
                let selected_effect = step
                    .commands_for_jobs(run_type, &jobs)
                    .into_iter()
                    .filter_map(|(_, command)| command.effect())
                    .max();

                let planned = PlannedStep {
                    name: step_name.clone(),
                    status,
                    order_index,
                    parallel_group_id: if multi { Some(group_id.clone()) } else { None },
                    depends_on: step.depends.clone(),
                    reasons,
                    file_count,
                    metadata: selected_effect
                        .map(|effect| {
                            HashMap::from([(
                                "effect".to_string(),
                                serde_json::to_value(effect).expect("effect serializes"),
                            )])
                        })
                        .unwrap_or_default(),
                };

                plan.add_step(planned);
                group_step_ids.push(step_name.clone());
                order_index += 1;
            }

            if multi {
                plan.add_group(ParallelGroup {
                    id: group_id,
                    step_ids: group_step_ids,
                });
            }
        }

        if opts.json {
            // Mirror the text renderer's --why <step> focus filter so JSON
            // output for the same command stays consistent. Also prune group
            // step_ids so they never reference steps that were filtered out.
            if let Some(focus) = opts.why.as_deref().filter(|s| !s.is_empty()) {
                plan.steps.retain(|s| s.name == focus);
                let kept: HashSet<&str> = plan.steps.iter().map(|s| s.name.as_str()).collect();
                plan.groups.retain_mut(|g| {
                    g.step_ids.retain(|id| kept.contains(id.as_str()));
                    !g.step_ids.is_empty()
                });
            }
            let json = serde_json::to_string_pretty(&plan)?;
            println!("{}", json);
        } else {
            self.print_plan(&plan, &opts);
        }
        Ok(())
    }

    fn analyze_step(
        &self,
        step: &Step,
        files: &[PathBuf],
        run_type: RunType,
        skip_steps: &IndexMap<String, SkipReason>,
        expr_ctx: &expr::Context,
        opts: &HookOptions,
    ) -> (StepStatus, Vec<Reason>, Option<usize>) {
        let mut reasons: Vec<Reason> = Vec::new();

        // Mirror the runtime: step_condition is evaluated in execution.rs before
        // build_step_jobs and can skip the step entirely. Only a literal
        // Bool(false) causes a skip — any other value (including non-bool
        // results from exec()) is truthy.
        if let Some(condition) = &step.step_condition {
            match eval_condition(condition, expr_ctx) {
                Ok(expr::Value::Bool(false)) => {
                    reasons.push(Reason {
                        kind: ReasonKind::ConditionFalse,
                        detail: Some(format!("step_condition evaluated to false: {}", condition)),
                        data: HashMap::new(),
                    });
                    return (StepStatus::Skipped, reasons, None);
                }
                Ok(_) => {
                    reasons.push(Reason {
                        kind: ReasonKind::ConditionTrue,
                        detail: Some(format!("step_condition evaluated to true: {}", condition)),
                        data: HashMap::new(),
                    });
                }
                Err(err) => {
                    reasons.push(Reason {
                        kind: ReasonKind::ConditionUnknown,
                        detail: Some(format!("step_condition could not be evaluated: {err}")),
                        data: HashMap::new(),
                    });
                }
            }
        }

        // Let build_step_jobs do the heavy lifting for skip detection.
        let jobs = match step.build_step_jobs(files, run_type, &Default::default(), skip_steps) {
            Ok(j) => j,
            Err(err) => {
                reasons.push(Reason {
                    kind: ReasonKind::Disabled,
                    detail: Some(format!("failed to plan step: {err}")),
                    data: HashMap::new(),
                });
                return (StepStatus::Skipped, reasons, None);
            }
        };

        let all_skipped = !jobs.is_empty() && jobs.iter().all(|j| j.skip_reason.is_some());
        // build_step_jobs populates job.files before applying skip_reason
        // (e.g. for profile-skipped jobs), so the file count is meaningful
        // even when the step is skipped.
        let file_count: usize = jobs.iter().map(|j| j.files.len()).sum();

        if all_skipped {
            if let Some(reason) = jobs.iter().find_map(|j| j.skip_reason.as_ref()) {
                reasons.push(skip_reason_to_reason(reason));
            } else {
                reasons.push(Reason {
                    kind: ReasonKind::Disabled,
                    detail: None,
                    data: HashMap::new(),
                });
            }
            return (StepStatus::Skipped, reasons, Some(file_count));
        }

        // Mirror runner.rs: job_condition is evaluated at run-time, and only a
        // literal Bool(false) skips the step. Truthy values (including strings)
        // pass through.
        if let Some(condition) = &step.job_condition {
            match eval_condition(condition, expr_ctx) {
                Ok(expr::Value::Bool(false)) => {
                    reasons.push(Reason {
                        kind: ReasonKind::ConditionFalse,
                        detail: Some(format!("condition evaluated to false: {}", condition)),
                        data: HashMap::new(),
                    });
                    return (StepStatus::Skipped, reasons, Some(file_count));
                }
                Ok(_) => {
                    reasons.push(Reason {
                        kind: ReasonKind::ConditionTrue,
                        detail: Some(format!("condition evaluated to true: {}", condition)),
                        data: HashMap::new(),
                    });
                }
                Err(err) => {
                    reasons.push(Reason {
                        kind: ReasonKind::ConditionUnknown,
                        detail: Some(format!("condition could not be evaluated: {err}")),
                        data: HashMap::new(),
                    });
                }
            }
        }

        // build_step_jobs defers profile checks when job_condition is set
        // (see job_builder.rs) — the runtime evaluates them after the condition
        // in runner.rs. Mirror that here so a profile-skipped step isn't
        // reported as Included.
        if step.job_condition.is_some()
            && let Some(reason) = step.profile_skip_reason()
        {
            reasons.push(skip_reason_to_reason(&reason));
            return (StepStatus::Skipped, reasons, Some(file_count));
        }

        // Files matched
        reasons.push(Reason {
            kind: ReasonKind::FilterMatch,
            detail: Some(format!(
                "{} file{} matched",
                file_count,
                if file_count == 1 { "" } else { "s" }
            )),
            data: HashMap::new(),
        });

        // Profile include (only meaningful when profiles are configured)
        if step.profiles.is_some() && step.profile_skip_reason().is_none() {
            reasons.push(Reason {
                kind: ReasonKind::ProfileInclude,
                detail: Some("required profile(s) enabled".to_string()),
                data: HashMap::new(),
            });
        }

        // CLI --step inclusion
        if !opts.step.is_empty() && opts.step.contains(&step.name) {
            reasons.push(Reason {
                kind: ReasonKind::CliInclude,
                detail: Some(format!("explicitly included via --step {}", step.name)),
                data: HashMap::new(),
            });
        }

        (StepStatus::Included, reasons, Some(file_count))
    }

    fn print_plan(&self, plan: &Plan, opts: &HookOptions) {
        println!("{} {}", style::nbold("Plan:"), style::ncyan(&plan.hook));
        println!("{} {}", style::ndim("Run type:"), plan.run_type);
        if !plan.profiles.is_empty() {
            println!("{} {}", style::ndim("Profiles:"), plan.profiles.join(", "));
        }
        println!();

        // --why <step> focuses output on one step; --why alone shows all reasons for all steps.
        let (focus_step, verbose) = match opts.why.as_deref() {
            None => (None, false),
            Some("") => (None, true),
            Some(s) => (Some(s.to_string()), true),
        };

        let mut last_group: Option<String> = None;
        for step in &plan.steps {
            if let Some(focus) = &focus_step
                && focus != &step.name
            {
                continue;
            }
            if step.parallel_group_id != last_group
                && let Some(gid) = &step.parallel_group_id
            {
                println!("  {} {}", style::ndim("[parallel group]"), style::ndim(gid));
            }
            last_group = step.parallel_group_id.clone();

            let (icon, name_style) = if step.status == StepStatus::Included {
                (
                    style::ncyan("✓").to_string(),
                    style::ncyan(&step.name).to_string(),
                )
            } else {
                (
                    style::ndim("○").to_string(),
                    style::ndim(&step.name).to_string(),
                )
            };

            // Pick the reason that actually matches the step's status so the
            // headline never contradicts the icon (e.g. a Skipped step
            // shouldn't be headlined by "condition evaluated to true").
            let headline_idx = if step.status == StepStatus::Skipped {
                step.reasons
                    .iter()
                    .position(|r| r.kind.is_skip())
                    .unwrap_or(0)
            } else {
                0
            };
            let headline = step
                .reasons
                .get(headline_idx)
                .map(|r| {
                    r.detail
                        .clone()
                        .unwrap_or_else(|| r.kind.short_description().to_string())
                })
                .unwrap_or_default();

            let indent = if step.parallel_group_id.is_some() {
                "    "
            } else {
                "  "
            };
            println!(
                "{indent}{icon} {name_style}  {}",
                style::ndim(format!("({headline})"))
            );

            if verbose {
                for (i, reason) in step.reasons.iter().enumerate() {
                    if i == headline_idx {
                        continue;
                    }
                    let detail = reason
                        .detail
                        .clone()
                        .unwrap_or_else(|| reason.kind.short_description().to_string());
                    println!("{indent}    - {detail}");
                }
                if !step.depends_on.is_empty() {
                    println!(
                        "{indent}    - {} {}",
                        style::ndim("depends on:"),
                        step.depends_on.join(", ")
                    );
                }
            }
        }
    }

    pub async fn stats(&self, opts: HookOptions, hook_name: &str) -> Result<()> {
        let settings = Settings::get();
        if settings.quiet || settings.silent {
            return Ok(());
        }
        let run_type = self.run_type(&opts);
        let repo = Arc::new(Mutex::new(Git::new()?));
        let git_status = repo.lock().await.status()?;
        let stash_method = self.resolve_stash_method_for_opts(&opts)?;
        let progress = ProgressJobBuilder::new()
            .status(ProgressStatus::Hide)
            .build();
        let files = self
            .file_list(&opts, repo.clone(), &git_status, stash_method, &progress)
            .await?;
        let all_files = files.iter().cloned().collect::<Vec<_>>();
        let total_files = all_files.len();

        let skip_steps = build_skip_steps(&settings, &opts);

        println!(
            "{}",
            style::nbold(&format!("Statistics for hook: {}", hook_name))
        );
        println!();
        println!("Total files: {}", style::ncyan(total_files));
        println!("Run type: {}", style::nblue(run_type.as_str()));
        println!();

        // Collect stats for each step
        self.validate_requested_steps(&opts)?;
        let groups = self.get_step_groups(&opts);
        let mut step_stats: Vec<(String, usize, Option<SkipReason>)> = Vec::new();

        for group in &groups {
            for (step_name, step) in &group.steps {
                // Check if step is in skip list
                if let Some(skip_reason) = skip_steps.get(step_name) {
                    step_stats.push((step_name.clone(), 0, Some(skip_reason.clone())));
                    continue;
                }

                // Check if step has a command for this run type
                if !step.has_command_for(run_type) {
                    step_stats.push((
                        step_name.clone(),
                        0,
                        Some(SkipReason::NoCommandForRunType(run_type)),
                    ));
                    continue;
                }

                // Check profile skip reason
                if let Some(skip_reason) = step.profile_skip_reason() {
                    step_stats.push((step_name.clone(), 0, Some(skip_reason)));
                    continue;
                }

                let filtered_files = step.filter_files(&all_files)?;
                step_stats.push((step_name.clone(), filtered_files.len(), None));
            }
        }

        if step_stats.is_empty() {
            println!("No steps found in hook '{}'", hook_name);
            return Ok(());
        }

        println!("{}", style::nbold("Files matching each step:"));
        println!();

        // Find the longest step name for alignment
        let max_name_len = step_stats
            .iter()
            .map(|(name, _, _)| name.len())
            .max()
            .unwrap_or(0);

        for (step_name, count, skip_reason) in step_stats {
            if let Some(reason) = skip_reason {
                println!(
                    "  {:width$}  {}",
                    style::nyellow(&step_name),
                    style::ndim(format!("(skipped: {})", reason.message())),
                    width = max_name_len
                );
            } else {
                let percentage = if total_files > 0 {
                    (count as f64 / total_files as f64) * 100.0
                } else {
                    0.0
                };

                println!(
                    "  {:width$}  {}  ({:.1}%)",
                    style::nyellow(&step_name),
                    style::ncyan(count),
                    percentage,
                    width = max_name_len
                );
            }
        }

        Ok(())
    }

    #[tracing::instrument(level = "info", name = "hook.run", skip(self, opts), fields(hook = %self.name))]
    pub async fn run(&self, opts: HookOptions) -> Result<()> {
        tracing::info!("running hook");
        crate::output_file::clear();
        Settings::set_hook_settings(self);
        let settings = Settings::get();
        let output_format = Settings::cli_output_format();
        let machine_output = output_format != crate::structured_output::OutputFormat::Human;
        let sarif_path = opts.sarif.clone();
        let junit_path = opts.junit_xml.clone();
        let gitlab_code_quality_path = opts.gitlab_code_quality.clone();
        let reports = crate::structured_output::ReportPaths {
            sarif: sarif_path.as_deref(),
            junit: junit_path.as_deref(),
            gitlab_code_quality: gitlab_code_quality_path.as_deref(),
            github_annotations: opts.github_annotations(),
        };
        let run_started = Instant::now();
        let started_at = chrono::Utc::now().to_rfc3339();
        crate::structured_output::emit_run_started(output_format, &self.name, &started_at)?;
        let fail_fast = if opts.fail_fast {
            true
        } else if opts.no_fail_fast {
            false
        } else {
            settings.fail_fast
        };
        let should_stage = opts
            .should_stage()
            .or(settings.stage)
            .or(self.stage)
            .unwrap_or_else(|| self.name == "pre-commit");

        if settings.skip_hooks.contains(&self.name) {
            warn!("{}: skipping hook due to HK_SKIP_HOOK", self.name);
            crate::structured_output::emit_noop_run(
                output_format,
                &self.name,
                started_at,
                run_started.elapsed().as_millis(),
                vec![],
                "hook disabled by HK_SKIP_HOOK",
                reports,
            )?;
            return Ok(());
        }
        let run_type = self.run_type(&opts);
        // fail_on_fix exists to surface fixes for review; staging would defeat that.
        let should_stage = should_stage && !(self.fail_on_fix && matches!(run_type, RunType::Fix));
        let sandbox = opts.sandbox || settings.sandbox;
        // Before files are selected (which may stash) and before any step runs.
        if let Err(err) = self.validate_requested_steps(&opts).and_then(|()| {
            if sandbox {
                crate::sandbox::preflight()
            } else {
                Ok(())
            }
        }) {
            crate::structured_output::emit_error_run(
                output_format,
                &self.name,
                started_at,
                run_started.elapsed().as_millis(),
                err.to_string(),
                reports,
            )
            .wrap_err_with(|| format!("hook setup also failed: {err}"))?;
            return Err(err);
        }
        self.warn_unknown_skipped_steps(&opts);
        let groups = self.get_step_groups(&opts);
        crate::structured_output::emit_run_planned(
            output_format,
            &groups
                .iter()
                .flat_map(|group| group.steps.keys().cloned())
                .collect::<Vec<_>>(),
        )?;
        let repo = match Git::new() {
            Ok(repo) => Arc::new(Mutex::new(repo)),
            Err(err) => {
                crate::structured_output::emit_error_run(
                    output_format,
                    &self.name,
                    started_at,
                    run_started.elapsed().as_millis(),
                    err.to_string(),
                    reports,
                )
                .wrap_err_with(|| format!("hook setup also failed: {err}"))?;
                return Err(err);
            }
        };
        // Loaded after `Git::new` moves to the work tree root, so a relative
        // baseline path names the same file from any directory.
        let timeout = self
            .timeout
            .as_deref()
            .map(parse_timeout)
            .transpose()
            .map_err(|err| jdx_err::err!("{self}: {err}"))?;
        let timeout_message = timeout.map(|limit| format!("{self}: timed out after {limit:?}"));
        // parse_timeout rejects limits too large for an `Instant`
        let deadline = timeout.and_then(|limit| run_started.checked_add(limit));
        // An update or prune holds a lock in the git directory from reading
        // the baseline to writing it.
        let baseline_lock = if matches!(
            opts.baseline_mode,
            crate::baseline::Mode::Update | crate::baseline::Mode::Prune
        ) && run_type == RunType::Check
        {
            let repo = repo.lock().await;
            repo.stash_lock_path().map(|path| {
                Some((
                    path.with_file_name("hk-baseline.lock"),
                    repo.stash_lock_shared_mode(),
                ))
            })
        } else {
            Ok(None)
        };
        let baseline =
            match baseline_lock.and_then(|lock| load_baseline(&opts, run_type, lock, deadline)) {
                Ok(baseline) => baseline,
                Err(err) => {
                    crate::structured_output::emit_error_run(
                        output_format,
                        &self.name,
                        started_at,
                        run_started.elapsed().as_millis(),
                        err.to_string(),
                        reports,
                    )
                    .wrap_err_with(|| format!("hook setup also failed: {err}"))?;
                    return Err(err);
                }
            };
        // A hook timeout cancels the run like Ctrl-C does, so running steps stop and the
        // stash is restored, then the hook fails with the timeout rather than "cancelled".
        // The limit counts from the start of the run, so slow setup uses it up too.
        let timed_out = Arc::new(AtomicBool::new(false));
        // Changes an earlier, killed run left in the stash, before this run stashes more
        {
            let mut repo = repo.lock().await;
            // Waiting for the stash lock is cut short at the hook's deadline
            let recovery_cancel = CancellationToken::new();
            let _recovery_deadline = deadline.map(|deadline| {
                let cancel = recovery_cancel.clone();
                AbortOnDrop(tokio::spawn(async move {
                    tokio::time::sleep_until(deadline.into()).await;
                    cancel.cancel();
                }))
            });
            // May wait for the stash lock, which blocks this thread
            tokio::task::block_in_place(|| repo.recover_pending_stash(&recovery_cancel));
            repo.set_stash_hook_name(&self.name);
        }
        // Recovery may have been cut short by the deadline, leaving a pending stash behind;
        // do not let a no-op hook pass over that.
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            let err = jdx_err::err!(timeout_message.clone().unwrap_or_default());
            error!("{err}");
            crate::structured_output::emit_error_run(
                output_format,
                &self.name,
                started_at.clone(),
                run_started.elapsed().as_millis(),
                err.to_string(),
                reports,
            )?;
            ERROR_REPORTED.store(true, std::sync::atomic::Ordering::Relaxed);
            return Err(err);
        }
        let stash_method = match self.resolve_stash_method_for_opts(&opts) {
            Ok(method) => method,
            Err(err) => {
                crate::structured_output::emit_error_run(
                    output_format,
                    &self.name,
                    started_at,
                    run_started.elapsed().as_millis(),
                    err.to_string(),
                    reports,
                )
                .wrap_err_with(|| format!("hook setup also failed: {err}"))?;
                return Err(err);
            }
        };
        let total_steps: usize = groups.iter().map(|g| g.steps.len()).sum();
        // Exit before any side effects (notably stashing) when there are no steps to run.
        // Stashing here would strip the working tree, and the early return below used to
        // happen *after* the stash was created but *before* pop_stash ran, leaving a
        // dangling stash and a stripped worktree. See #1105.
        if total_steps == 0 {
            info!("no steps to run");
            crate::structured_output::emit_noop_run(
                output_format,
                &self.name,
                started_at,
                run_started.elapsed().as_millis(),
                vec![],
                "no configured steps",
                reports,
            )?;
            return Ok(());
        }
        let mut progress = HookProgress(self.start_hk_progress(run_type, total_steps));
        // When every step is hidden, text mode (CI, piped stderr) prints no
        // file-collection lines either, so a passing run stays silent.
        let all_steps_hidden = groups.iter().flat_map(|g| g.steps.values()).all(|s| s.hide);
        let file_progress = ProgressJobBuilder::new().body(
            "{{spinner()}} files - {{message}}{% if files is defined %} ({{files}} file{{files|pluralize}}){% endif %}"
        )
        .body_text(all_steps_hidden.then(String::new))
        .prop("message", "Fetching git status")
        .start();
        let scan_untracked = self.needs_untracked_scan(&opts, stash_method, should_stage);
        // Only refresh the index when this run will stash or stage, which
        // write it anyway; read-only runs leave `index.lock` to other tools.
        let refresh_index = stash_method != StashMethod::None || should_stage;
        let git_status = match repo
            .lock()
            .await
            .status_with_untracked(scan_untracked, refresh_index)
        {
            Ok(status) => status,
            Err(err) => {
                crate::structured_output::emit_error_run(
                    output_format,
                    &self.name,
                    started_at,
                    run_started.elapsed().as_millis(),
                    err.to_string(),
                    reports,
                )
                .wrap_err_with(|| format!("git status collection also failed: {err}"))?;
                return Err(err);
            }
        };
        let files = match self
            .file_list(
                &opts,
                repo.clone(),
                &git_status,
                stash_method,
                &file_progress,
            )
            .await
        {
            Ok(files) => files,
            Err(err) => {
                crate::structured_output::emit_error_run(
                    output_format,
                    &self.name,
                    started_at,
                    run_started.elapsed().as_millis(),
                    err.to_string(),
                    reports,
                )
                .wrap_err_with(|| format!("file selection also failed: {err}"))?;
                return Err(err);
            }
        };

        let skip_steps = build_skip_steps(&settings, &opts);
        if files.is_empty()
            && let Some(noop_steps) = early_exit_steps(&groups, &files, run_type, &skip_steps)
        {
            // The steps are not run, so nothing else reports these.
            for (name, step) in groups.iter().flat_map(|group| group.steps.iter()) {
                if !skip_steps.contains_key(name) {
                    step.warn_if_no_command(&SkipReason::NoCommandForRunType(run_type));
                }
            }
            info!("no files to run");
            crate::structured_output::emit_noop_run(
                output_format,
                &self.name,
                started_at,
                run_started.elapsed().as_millis(),
                noop_steps,
                "no matching files",
                reports,
            )?;
            if progress_hosted() {
                progress.finish(true);
            } else if let Some(job) = progress.0.take() {
                job.set_status(ProgressStatus::Hide);
            }
            return Ok(());
        }
        if opts.safe
            && let Err(err) = validate_safe_commands(
                &groups,
                self.report.as_ref(),
                &files.iter().cloned().collect::<Vec<_>>(),
                run_type,
                &skip_steps,
            )
        {
            crate::structured_output::emit_error_run(
                output_format,
                &self.name,
                started_at,
                run_started.elapsed().as_millis(),
                err.to_string(),
                reports,
            )
            .wrap_err_with(|| format!("safe command validation also failed: {err}"))?;
            return Err(err);
        }
        if sandbox && !opts.safe {
            warn_unsandboxed_commands(
                &groups,
                self.report.as_ref(),
                &files.iter().cloned().collect::<Vec<_>>(),
                run_type,
                &skip_steps,
            )?;
        }
        // Enrich Tera and expr contexts with git status for template/condition use
        let git_status_for_ctx = git_status.clone();
        let hook_vars = opts.hook_vars_with_refs();
        let ref_ranges = opts.ref_ranges.clone();
        let mut tctx = opts.tctx;
        // Insert a serializable view under "git"
        tctx.insert("git", &git_status_for_ctx);
        tctx.insert("hook", &self.name);
        // Empty when the run has no ref range, so templates and `HK_FROM_REF`/
        // `HK_TO_REF` are always defined.
        for key in ["from_ref", "to_ref"] {
            tctx.insert(key, hook_vars[key].as_str().unwrap_or(""));
        }
        let expr_ctx = build_expr_ctx(&git_status_for_ctx, &hook_vars);
        let mut hook_ctx = HookContext::new(
            files,
            repo.clone(),
            groups,
            tctx,
            expr_ctx,
            run_type,
            progress.0.clone(),
            skip_steps,
            should_stage,
            git_status.untracked_files.clone(),
            // Narrowed below to what the stash actually sets aside.
            git_status.unstaged_files.clone(),
        );
        hook_ctx.ref_ranges = ref_ranges;
        hook_ctx.sandbox = sandbox;
        hook_ctx.baseline = baseline;
        let hook_ctx = Arc::new(hook_ctx);

        crate::shutdown::watch(hook_ctx.failed.clone());

        // Steps stopped by the timeout end as cancelled, and a run can also pass its deadline
        // while the stash is restored or the report runs; fail all of these as timeouts.
        let settle_timeout = |result: &mut Result<()>| {
            // The flag is set by a task that may not have run yet when the deadline just passed.
            let expired = timed_out.load(Ordering::SeqCst)
                || deadline.is_some_and(|deadline| Instant::now() >= deadline);
            if expired
                && result
                    .as_ref()
                    .err()
                    .is_none_or(crate::error::is_cancellation)
            {
                *result = Err(jdx_err::err!(timeout_message.clone().unwrap_or_default()));
            }
        };
        let _timeout_watch = deadline.map(|deadline| {
            let cancel = hook_ctx.failed.clone();
            let timed_out = timed_out.clone();
            if Instant::now() >= deadline {
                // Setup used up the limit: cancel now, before any step can start.
                timed_out.store(true, Ordering::SeqCst);
                cancel.cancel();
            }
            AbortOnDrop(tokio::spawn(async move {
                tokio::time::sleep_until(deadline.into()).await;
                timed_out.store(true, Ordering::SeqCst);
                crate::step::cancel_running_steps(&cancel).await;
            }))
        });

        // Held from before the stash is made until it is restored, so another
        // hk process in this repository cannot stash in between.
        let mut stash_lock = None;
        if stash_method != StashMethod::None {
            // Only run stash logic if there are actually unstaged changes to stash
            let has_unstaged_changes =
                git_status.has_unstaged_changes(Settings::get().stash_untracked);

            if has_unstaged_changes {
                let (lock_path, shared_mode) = {
                    let repo = repo.lock().await;
                    (repo.stash_lock_path()?, repo.stash_lock_shared_mode())
                };
                let timeout =
                    std::time::Duration::from_secs(Settings::get().stash_lock_timeout as u64);
                let acquired = tokio::task::block_in_place(|| {
                    crate::stash_lock::StashLock::acquire(
                        &lock_path,
                        shared_mode,
                        timeout,
                        &hook_ctx.failed,
                        || {
                            warn!(
                                "waiting for another hk process to finish stashing (lock: {})",
                                lock_path.display()
                            )
                        },
                    )
                });
                stash_lock = Some(match acquired {
                    Ok(lock) => lock,
                    Err(err) if err.downcast_ref::<crate::stash_lock::Cancelled>().is_some() => {
                        // Ctrl-C while waiting: nothing was stashed. Exit
                        // non-zero (so a git hook aborts) without a trace.
                        if timed_out.load(Ordering::SeqCst) {
                            let err = jdx_err::err!(timeout_message.clone().unwrap_or_default());
                            error!("{err}");
                            crate::structured_output::emit_error_run(
                                output_format,
                                &self.name,
                                started_at.clone(),
                                run_started.elapsed().as_millis(),
                                err.to_string(),
                                reports,
                            )?;
                            ERROR_REPORTED.store(true, std::sync::atomic::Ordering::Relaxed);
                            return Err(err);
                        }
                        if let Some(signal) = crate::shutdown::signal_name() {
                            warn!(
                                "{self}: stopped by {signal} before the run finished (no step failed)"
                            );
                        } else {
                            warn!("{self}: {err}");
                        }
                        ERROR_REPORTED.store(true, std::sync::atomic::Ordering::Relaxed);
                        return Err(err);
                    }
                    Err(err) => return Err(err),
                });
                // Capture exact staged index entries for files under consideration so we can
                // ensure index hunks survive formatting and stash apply.
                let files_vec = hook_ctx.files();
                // Read before stashing, which removes intent-to-add files.
                let config_files = canonical_config_files();
                {
                    let mut r = repo.lock().await;
                    r.capture_index(&files_vec)?;
                    // Stash ALL unstaged changes in the repository (not only files under consideration)
                    // so that unrelated worktree changes do not affect or get affected by fixers.
                    r.stash_unstaged(&file_progress, stash_method, &git_status)?;
                    // Jobs built before this, to vet `--safe` and `--sandbox`,
                    // saw any unstaged `.gitattributes`.
                    crate::git_attributes::forget_generated();
                    // Stashing can be skipped (e.g. before the first commit),
                    // so only files it set aside stop counting as unstaged.
                    if let Some(stashed) = r.stashed_paths() {
                        warn_unstaged_config(config_files, stashed, &git_status.untracked_files);
                        hook_ctx
                            .initial_unstaged
                            .lock()
                            .unwrap()
                            .retain(|p| !stashed.contains(p));
                    }
                    // Intent-to-add files have no staged contents, and the
                    // stash took their files out of the worktree.
                    hook_ctx.file_locks.remove_files(r.stashed_intent_to_add());
                }
            } else {
                file_progress.prop("message", "No unstaged changes to stash");
                file_progress.set_status(ProgressStatus::Done);
            }
        }

        // Snapshot file content hashes before running groups so fail_on_fix can detect
        // which files were actually modified by fixers (ignoring pre-existing changes).
        let pre_file_hashes: std::collections::HashMap<PathBuf, u64> =
            if self.fail_on_fix && matches!(run_type, RunType::Fix) {
                use std::hash::{Hash, Hasher};
                hook_ctx
                    .files()
                    .into_iter()
                    .filter_map(|f| {
                        std::fs::read(&f).ok().map(|content| {
                            let mut hasher = std::collections::hash_map::DefaultHasher::new();
                            content.hash(&mut hasher);
                            (f, hasher.finish())
                        })
                    })
                    .collect()
            } else {
                std::collections::HashMap::new()
            };

        // Stashing swaps out unstaged `.gitattributes` edits, which can change
        // the files a step selects, so `--safe` vets the commands again. A
        // refusal runs no step, but still goes on to restore the stash.
        let mut result = Ok(());
        let multiple_groups = hook_ctx.groups.len() > 1;
        for (i, group) in hook_ctx.groups.iter().enumerate() {
            debug!("running group: {i}");
            let mut ctx = StepGroupContext::new(hook_ctx.clone(), fail_fast);
            if multiple_groups && let Some(name) = &group.name {
                ctx = ctx.with_progress(group.build_group_progress(name));
            }
            result = result.and(group.run(ctx).await);
            if fail_fast && result.is_err() {
                break;
            }
        }
        // A check that passed before another step's fix changed its files
        // says nothing about the fixed contents: check them again.
        if result.is_ok() && matches!(run_type, RunType::Fix) && !hook_ctx.failed.is_cancelled() {
            result = crate::step::recheck_stale_checks(&hook_ctx, fail_fast).await;
        }
        settle_timeout(&mut result);
        // When fail_on_fix is enabled, fail if fix commands actually modified files.
        // Compares file content hashes against pre-run snapshot.
        if result.is_ok() && self.fail_on_fix && matches!(run_type, RunType::Fix) {
            use std::hash::{Hash, Hasher};
            let modified_files: Vec<_> = pre_file_hashes
                .iter()
                .filter(|(path, pre_hash)| {
                    std::fs::read(path)
                        .ok()
                        .map(|content| {
                            let mut hasher = std::collections::hash_map::DefaultHasher::new();
                            content.hash(&mut hasher);
                            hasher.finish() != **pre_hash
                        })
                        .unwrap_or(true) // file was deleted by fixer
                })
                .map(|(path, _)| path)
                .collect();
            if !modified_files.is_empty() {
                let file_list = modified_files
                    .iter()
                    .map(|p| format!("  {}", p.display()))
                    .collect::<Vec<_>>()
                    .join("\n");
                warn!(
                    "Files were modified by fix commands (fail_on_fix=true):\n{}",
                    file_list
                );
                result = Err(jdx_err::err!(
                    "fail_on_fix: files were modified by fix commands"
                ));
            }
        }

        {
            let mut repo = repo.lock().await;
            if let Err(err) = repo.pop_stash(hook_ctx.should_stage) {
                // The stashed content is also backed up as a patch; surface it so the
                // user can recover manually if the automatic restore failed.
                let patch_hint = repo
                    .last_patch_path()
                    .map(|p| format!(" (a backup of the stashed changes is at {})", p.display()))
                    .unwrap_or_default();
                if result.is_ok() {
                    result = Err(err.wrap_err(format!("failed to restore stash{patch_hint}")));
                } else {
                    warn!("Failed to pop stash: {err}{patch_hint}");
                }
            }
        }
        drop(stash_lock);
        // Capture final git state when its log output or timing span is observable.
        if log::log_enabled!(log::Level::Debug) || crate::trace::enabled() {
            match repo.lock().await.status() {
                Ok(s) => {
                    debug!(
                        "final git state: staged={} unstaged={}",
                        s.staged_files.len(),
                        s.unstaged_files.len()
                    );
                    trace!(
                        "final git files: staged={:?} unstaged={:?}",
                        s.staged_files, s.unstaged_files
                    );
                }
                Err(e) => warn!("failed to read final git status: {e:?}"),
            }
        }
        if let Err(err) = hook_ctx.timing.write_json() {
            warn!("Failed to write timing JSON: {err}");
        }

        // Finalize the local frame before printing summaries. The host can
        // keep tracking us through reporting and baseline finalization.
        let hosted = progress_hosted();
        if !hosted {
            progress.finish(result.is_ok());
            clx::progress::stop();
        }

        // Display aggregated output from steps, once per step.
        //
        // In UI mode we always emit summaries because the progress display
        // hides streamed output behind the spinner. In Text mode, successful
        // steps already streamed their full output, so we suppress those
        // summaries by default — but failed steps still get a summary so the
        // user can see the diagnostic in full (text-mode streaming truncates
        // each line via the `message` prop). `HK_SUMMARY_TEXT=1` forces all
        // summaries to print in text mode. `--quiet` suppresses successful-step
        // summaries but keeps failed-step ones — a failure diagnostic is
        // essential output. `--silent` suppresses summaries entirely.
        let force_summary = *env::HK_SUMMARY_TEXT;
        let failed_steps = hook_ctx.failed_steps.lock().unwrap().clone();
        let cancelled_steps = hook_ctx.cancelled_steps.lock().unwrap().clone();
        let only_failed = settings.quiet || (streams_step_output() && !force_summary);
        let mut printed_summary = false;
        let print_summaries = !machine_output
            && !settings.silent
            && (!only_failed || !failed_steps.is_empty() || !cancelled_steps.is_empty());
        {
            let mut outputs = hook_ctx.output_by_step.lock().unwrap().clone();
            let diagnostic_outputs = hook_ctx.diagnostic_output_by_step.lock().unwrap();
            for (step_name, diagnostic_output) in diagnostic_outputs.iter() {
                if !cancelled_steps.contains(step_name) {
                    continue;
                }
                let mode = hook_ctx
                    .groups
                    .iter()
                    .find_map(|group| group.steps.get(step_name))
                    .map(|step| step.output_summary.clone())
                    .unwrap_or(OutputSummary::Combined);
                outputs
                    .entry(step_name.clone())
                    .and_modify(|(_, output)| {
                        if !output.contains(diagnostic_output) {
                            output.insert_str(0, diagnostic_output);
                        }
                    })
                    .or_insert_with(|| (mode, diagnostic_output.clone()));
            }
            // A JSON diagnostic format prints as an unreadable document, so show the
            // parsed findings instead when any parsed.
            let diagnostic_segments = hook_ctx.diagnostic_segments_by_step.lock().unwrap();
            // With a baseline, a step's summary shows only its new findings.
            if let Some(baseline) = &hook_ctx.baseline {
                let unknown = baseline.unknown_steps();
                for (step_name, (_, output)) in outputs.iter_mut() {
                    let Some(step) = hook_ctx
                        .groups
                        .iter()
                        .find_map(|group| group.steps.get(step_name))
                        .filter(|step| step.baseline_applies())
                    else {
                        continue;
                    };
                    let (Some(format), Some(segments)) =
                        (step.diagnostic_format, diagnostic_segments.get(step_name))
                    else {
                        continue;
                    };
                    let tool = step.diagnostic_tool.as_deref().unwrap_or(step_name);
                    let parsed = crate::diagnostics::parse_segments(
                        format,
                        step_name,
                        tool,
                        segments
                            .iter()
                            .map(|segment| (segment.dir.as_deref(), segment.parsed_text(format))),
                        step.diagnostic_severity.clone(),
                    );
                    let (new, baselined) = baseline.partition(step_name, parsed.diagnostics);
                    if baselined.is_empty() {
                        continue;
                    }
                    let note = crate::baseline::summary_note(baseline, baselined.len());
                    if !failed_steps.contains(step_name) {
                        // New findings the tool did not fail on (warnings)
                        // still show.
                        *output = format!("{}{note}\n", crate::diagnostics::render_text(&new));
                    } else if !new.is_empty() && !unknown.contains(step_name) {
                        *output = format!("{}{note}\n", crate::diagnostics::render_text(&new));
                    } else {
                        // It failed for a reason other than its findings;
                        // show everything it printed.
                        output.push_str(&format!("\n{note}\n"));
                    }
                }
            }
            for (step_name, (_, output)) in outputs.iter_mut() {
                if !failed_steps.contains(step_name) {
                    continue;
                }
                let Some(step) = hook_ctx
                    .groups
                    .iter()
                    .find_map(|group| group.steps.get(step_name))
                else {
                    continue;
                };
                // Only single-document formats: the whole output is the JSON, so nothing
                // else is lost. cargo-json interleaves other text, and gcc is readable.
                let Some(format) = step.diagnostic_format.filter(|format| {
                    matches!(
                        format,
                        crate::step::DiagnosticFormat::Sarif
                            | crate::step::DiagnosticFormat::EslintJson
                    )
                }) else {
                    continue;
                };
                let Some(segments) = diagnostic_segments.get(step_name) else {
                    continue;
                };
                let tool = step.diagnostic_tool.as_deref().unwrap_or(step_name);
                // Replace each parsed document in place, leaving any other command
                // output (a fixer's error, a batch that did not parse) untouched.
                // Identical documents from different directories (e.g. workspaces) are
                // rendered together so each directory's paths are rebased separately;
                // the first copy in the output becomes that combined rendering and the rest are dropped.
                let mut by_raw: IndexMap<&str, Vec<&DiagnosticSegment>> = IndexMap::new();
                for segment in segments {
                    by_raw
                        .entry(segment.output.trim())
                        .or_default()
                        .push(segment);
                }
                for (raw, group) in by_raw {
                    if raw.is_empty() || !output.contains(raw) {
                        continue;
                    }
                    let parsed = crate::diagnostics::parse_segments(
                        format,
                        step_name,
                        tool,
                        group
                            .iter()
                            .map(|segment| (segment.dir.as_deref(), segment.parsed_text(format))),
                        step.diagnostic_severity.clone(),
                    );
                    if !parsed.diagnostics.is_empty() {
                        let mut rendered = crate::diagnostics::render_text(&parsed.diagnostics);
                        // A report read from stdout alone leaves stderr to show
                        // above the findings. The two are interleaved in `raw`,
                        // possibly inside the report, so it is replaced whole.
                        let segment = group[0];
                        let stderr = segment.stderr.trim_end();
                        if !stderr.is_empty()
                            && crate::diagnostics::is_report(format, &segment.stdout)
                        {
                            rendered = format!("{stderr}\n{rendered}");
                        }
                        // Render the combined list once; drop the other copies.
                        *output = output.replacen(raw, &rendered, 1).replace(raw, "");
                    }
                }
            }
            drop(diagnostic_segments);
            // The output file gets every step's summary, whatever the console
            // shows, so a reader without the console sees the whole run.
            let mut file_summaries = Vec::new();
            for (step_name, (mode, output)) in outputs.into_iter() {
                let trimmed = output.trim_end();
                if trimmed.is_empty() {
                    continue;
                }
                let label = match mode {
                    OutputSummary::Stdout => "stdout",
                    OutputSummary::Stderr => "stderr",
                    OutputSummary::Combined => "output",
                    OutputSummary::Hide => continue,
                };
                let failed = failed_steps.contains(&step_name);
                let cancelled = cancelled_steps.contains(&step_name);
                // Hidden steps keep their saved summaries. Only failures
                // and cancellations should make them visible under a host.
                let hidden = hosted
                    && hook_ctx
                        .groups
                        .iter()
                        .find_map(|group| group.steps.get(&step_name))
                        .is_some_and(|step| step.hide);
                if print_summaries && (failed || cancelled || (!only_failed && !hidden)) {
                    eprintln!("\n{}", style::ebold(format!("{} {}:", step_name, label)));
                    eprintln!("{}", trimmed);
                    printed_summary = true;
                }
                file_summaries.push(crate::output_file::StepSummary {
                    status: if cancelled {
                        "cancelled"
                    } else if failed {
                        "failed"
                    } else {
                        "passed"
                    },
                    step: step_name,
                    label,
                    output: trimmed.to_string(),
                });
            }
            crate::output_file::write_summaries(&file_summaries);
        }

        if !machine_output && !settings.silent && hook_ctx.saw_git_index_lock_contention() {
            eprintln!(
                "\n{}",
                style::eyellow(
                    "hint: this may be contention between concurrent steps that write the Git index."
                )
            );
            eprintln!(
                "      serialize index-writing steps with `exclusive = true`, `depends`, or separate groups."
            );
            eprintln!("      https://hk.jdx.dev/hooks#hook-behavior");
        }

        let sandbox_denials = std::mem::take(&mut *hook_ctx.sandbox_denials.lock().unwrap());
        if !machine_output && !settings.silent && !sandbox_denials.is_empty() {
            eprintln!(
                "\n{}",
                style::eyellow(format!(
                    "hint: {} ran in hk's read-only sandbox (--sandbox) and may have failed because it was refused a write or a network connection.",
                    sandbox_denials.iter().join(", ")
                ))
            );
            eprintln!(
                "      allow a path with `sandbox_writable`, or the network with `sandbox_network = true`, on the step."
            );
            eprintln!("      https://hk.jdx.dev/security#sandbox");
        }

        let (missing_tool_steps, missing_tools) = hook_ctx.missing_tools();
        if !machine_output && !settings.silent && !missing_tools.is_empty() {
            eprintln!(
                "\n{}",
                style::eyellow(format!(
                    "hint: {} could not run because {} not installed. Install with mise:",
                    missing_tool_steps.join(", "),
                    if missing_tool_steps.len() == 1 {
                        "a tool it needs is"
                    } else {
                        "tools they need are"
                    }
                ))
            );
            eprintln!("      mise use {}", missing_tools.join(" "));
        }

        // Display summary of profile-skipped steps
        // Only show summary if user has enabled the warning tag and it's not hidden
        if !machine_output
            && settings.warnings.contains("missing-profiles")
            && !settings.hide_warnings.contains("missing-profiles")
        {
            let skipped_steps = hook_ctx.get_skipped_steps();
            let mut profile_skipped: Vec<String> = vec![];
            let mut missing_profiles = indexmap::IndexSet::new();

            for (name, reason) in skipped_steps.iter() {
                if let SkipReason::ProfileNotEnabled(profiles) = reason {
                    profile_skipped.push(name.clone());
                    missing_profiles.extend(profiles.clone());
                }
            }

            if !profile_skipped.is_empty() {
                let count = profile_skipped.len();
                let profiles_list = missing_profiles.iter().join(", ");
                warn!(
                    "{count} {} skipped due to missing profiles: {profiles_list}",
                    if count == 1 { "step was" } else { "steps were" },
                );

                // Show appropriate help message based on hook type
                let (hk_profile_env, hk_profile_flag) = if missing_profiles.contains("slow") {
                    ("HK_PROFILE=slow".to_string(), "--slow".to_string())
                } else {
                    let default = "slow".to_string();
                    let profile = missing_profiles.iter().next().unwrap_or(&default);
                    (
                        format!("HK_PROFILE={profile}"),
                        format!("--profile={profile}"),
                    )
                };
                let hk_profile_env = style::edim(hk_profile_env);
                if self.name == "pre-commit" || self.name == "pre-push" {
                    let default_branch = repo.lock().await.resolve_default_branch();
                    let hk_fix_cmd =
                        format!("hk fix {hk_profile_flag} --from-ref={default_branch}");
                    let hk_fix_cmd = style::edim(hk_fix_cmd);
                    warn!(
                        "  To enable these steps, set {hk_profile_env} environment variable or run {hk_fix_cmd}"
                    );
                } else {
                    let hk_profile_flag = style::edim(hk_profile_flag);
                    warn!(
                        "  To enable these steps, use {hk_profile_flag} or set {hk_profile_env}."
                    );
                }
                let hide_warning_env = style::edim("HK_HIDE_WARNINGS=missing-profiles");
                warn!("  To hide this warning: set {hide_warning_env}");
                let hide_warning_pkl = style::edim(r#"hide_warnings = List("missing-profiles")"#);
                let config_path = env::HK_CONFIG_DIR.join("config.pkl");
                warn!("  or set {hide_warning_pkl} in {}", config_path.display());
            }
        }

        // Run hook-level report if configured
        if let Some(report) = &self.report
            && let Ok(json) = hook_ctx.timing.to_json_string()
        {
            let sandbox = (hook_ctx.sandbox && report.effect() == Some(CommandEffect::Read))
                .then(|| {
                    let root = std::env::current_dir()?;
                    crate::sandbox::CommandSandbox::new(&root, &[&root], &[], false)
                })
                .transpose();
            match sandbox.and_then(|sandbox| {
                let runner = report_runner(report, sandbox.as_ref())?;
                Ok((runner, sandbox))
            }) {
                Ok(((mut cmd, run), sandbox)) => {
                    if let Some(sandbox) = &sandbox {
                        for (key, value) in sandbox.env() {
                            cmd = cmd.env(key, value);
                        }
                    }
                    let pr = ProgressJobBuilder::new()
                        .body("report: {{message}}")
                        .prop("message", &run)
                        .start();
                    // The report is part of the hook, so it gets only what is left of the timeout.
                    let report_cancel = CancellationToken::new();
                    let _report_deadline = deadline.map(|deadline| {
                        let cancel = report_cancel.clone();
                        AbortOnDrop(tokio::spawn(async move {
                            tokio::time::sleep_until(deadline.into()).await;
                            cancel.cancel();
                        }))
                    });
                    let cmd = cmd
                        .env("HK_REPORT_JSON", json)
                        .with_pr(pr)
                        .with_cancel_token(report_cancel.clone());
                    if let Err(err) = cmd.execute().await {
                        warn!("Report command failed: {err}");
                    }
                }
                Err(err) => warn!("Report command failed: {err}"),
            }
        }
        settle_timeout(&mut result);
        // Emit collected fix suggestions at the end (after progress bars and summaries)
        let suggestions = hook_ctx.take_fix_suggestions();
        if !suggestions.is_empty() {
            for s in suggestions {
                error!("{}", s);
            }
        }
        // Before the result is built, so a baseline that could not be
        // written fails the run there too.
        if let Some(baseline) = &hook_ctx.baseline
            && let Err(err) = finish_baseline(&hook_ctx.groups, baseline, &failed_steps, |name| {
                hook_ctx
                    .groups
                    .iter()
                    .find_map(|group| group.steps.get(name))
                    .is_some_and(|step| {
                        step.failure_is_allowed(&hook_ctx.expr_ctx())
                            .unwrap_or(false)
                    })
            })
        {
            match &result {
                Ok(()) => result = Err(err),
                Err(_) => error!("{err}"),
            }
        }
        // Finishing the baseline can evaluate `allow_failure`, which may run
        // a command past the deadline.
        settle_timeout(&mut result);
        let mut error_logged = false;
        if let Err(err) = &result {
            // ScriptFailed errors are displayed via output_by_step above, skip logging here
            // Other errors are unexpected, show full trace for debugging
            let is_script_failed = err.chain().any(|e| {
                matches!(
                    e.downcast_ref::<ensembler::Error>(),
                    Some(ensembler::Error::ScriptFailed(_))
                )
            });
            if !is_script_failed {
                if let Some(signal) = crate::step_group::is_cancelled_run_error(&hook_ctx, err)
                    .then(crate::shutdown::signal_name)
                    .flatten()
                {
                    // The cancelled command is only whichever step was running;
                    // naming it would read as that step's failure.
                    let code = crate::shutdown::exit_code().unwrap_or_default();
                    error!(
                        "{self}: stopped by {signal} before the run finished (no step failed); exit {code}"
                    );
                } else {
                    error!(
                        "{self}: hook finished with error: {}",
                        crate::error_report::render_plain(err)
                    );
                }
                error_logged = true;
            }
        } else {
            debug!("{self}: hook finished successfully");
        }
        // A run stopped by a user's Ctrl-C is cancelled, not failed: it reports
        // no failure text, only the cancelled status.
        let run_cancelled = result
            .as_ref()
            .err()
            .is_some_and(|err| crate::step_group::is_cancelled_run_error(&hook_ctx, err));
        let failure = result
            .as_ref()
            .err()
            .filter(|_| !run_cancelled)
            .map(ToString::to_string);
        let emitted = crate::structured_output::emit_run(
            output_format,
            &self.name,
            started_at,
            run_started.elapsed().as_millis(),
            &hook_ctx,
            failure,
            run_cancelled,
            reports,
        );
        if hosted {
            progress.finish(result.is_ok() && emitted.is_ok());
            clx::progress::stop();
        }
        if let Err(emit_err) = emitted {
            if let Err(run_err) = &result {
                error!("failed to emit result after hook also failed: {emit_err}");
                return Err(emit_err).wrap_err_with(|| {
                    format!("failed to emit result after hook also failed: {run_err}")
                });
            }
            return Err(emit_err);
        }
        // Step output (e.g. stderr from a passing test run) can look like a
        // failure, so end with an explicit success line when the run passed.
        if printed_summary
            && result.is_ok()
            && failed_steps.is_empty()
            && cancelled_steps.is_empty()
        {
            eprintln!("\n{}", style::egreen(format!("✔ {} passed", self.name)));
        }

        // main would print this same error again on exit. Only mark it when
        // the returned error is the one logged above (not an emit failure).
        if error_logged {
            ERROR_REPORTED.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        result
    }

    async fn file_list(
        &self,
        opts: &HookOptions,
        repo: Arc<Mutex<Git>>,
        git_status: &GitStatus,
        stash_method: StashMethod,
        file_progress: &ProgressJob,
    ) -> Result<BTreeSet<PathBuf>> {
        let stash = stash_method != StashMethod::None;
        let mut files = if let Some(files) = &opts.files {
            files
                .iter()
                .map(|f| {
                    let p = f.clone();
                    if p.is_dir() {
                        all_files_in_dir(&p)
                    } else {
                        Ok(vec![p])
                    }
                })
                .flatten_ok()
                .collect::<Result<BTreeSet<_>>>()?
        } else if let Some(glob) = &opts.glob {
            file_progress.prop("message", "Fetching files matching glob");
            let pathspec = glob.iter().map(OsString::from).collect::<Vec<_>>();
            let mut all_files = repo.lock().await.all_files(Some(&pathspec))?;
            if !stash {
                all_files.extend(git_status.untracked_files.iter().cloned());
            }
            let all_files = all_files.into_iter().collect_vec();
            glob::get_matches(glob, &all_files)?.into_iter().collect()
        } else if opts.unstaged {
            // Checked before `from_ref` because `pre-push` fills from_ref/to_ref
            // programmatically after arg parsing (bypassing the clap conflict),
            // and an explicit `--unstaged` should still win there.
            file_progress.prop("message", "Fetching unstaged files");
            git_status
                .unstaged_files
                .iter()
                .chain(git_status.untracked_files.iter())
                .cloned()
                .collect()
        } else if opts.ref_ranges.len() > 1 {
            file_progress.prop(
                "message",
                &format!("Fetching files from {} pushed refs", opts.ref_ranges.len()),
            );
            let repo = repo.lock().await;
            let mut files = BTreeSet::new();
            for (from, to) in &opts.ref_ranges {
                files.extend(repo.files_between_refs(from, Some(to))?);
            }
            files
        } else if let Some(from) = &opts.from_ref {
            if opts.to_ref.as_deref().map(crate::git::is_zero_sha) == Some(true) {
                file_progress.prop("message", "No files to compare for remote branch deletion");
                BTreeSet::new()
            } else {
                file_progress.prop(
                    "message",
                    &if let Some(to) = &opts.to_ref {
                        format!("Fetching files between {from} and {to}")
                    } else {
                        format!("Fetching files changed since {from}")
                    },
                );
                repo.lock()
                    .await
                    .files_between_refs(from, opts.to_ref.as_deref())?
                    .into_iter()
                    .collect()
            }
        } else if opts.all {
            file_progress.prop("message", "Fetching all files in repo");
            let mut all_files = repo.lock().await.all_files(None)?;
            if !stash {
                all_files.extend(git_status.untracked_files.iter().cloned());
            }
            all_files
        } else if opts.staged || stash || self.defaults_to_staged_files() {
            file_progress.prop("message", "Fetching staged files");
            git_status.staged_files.iter().cloned().collect()
        } else {
            file_progress.prop("message", "Fetching modified files");
            git_status
                .staged_files
                .iter()
                .chain(git_status.unstaged_files.iter())
                .chain(git_status.untracked_files.iter())
                .cloned()
                .collect()
        };

        // hk passes paths to steps as strings, so it cannot select a file whose
        // name is not valid UTF-8, whichever way it was named or listed.
        let non_utf8 = files.iter().filter(|f| f.to_str().is_none()).collect_vec();
        if !non_utf8.is_empty() {
            crate::git::warn_non_utf8_paths(
                non_utf8
                    .iter()
                    .map(|p| (p.as_os_str().as_encoded_bytes().to_vec(), format!("{p:?}"))),
            );
            files.retain(|f| f.to_str().is_some());
        }

        // Strip leading "./" from all paths for consistent matching
        files = files
            .into_iter()
            .map(|f| {
                f.to_str()
                    .and_then(|s| s.strip_prefix("./"))
                    .map(PathBuf::from)
                    .unwrap_or(f)
            })
            .collect();

        // Filter out directories (including symlinks to directories)
        // git ls-files includes symlinks, which may point to directories
        let candidates = files.iter().collect::<Vec<_>>();
        let keep = crate::par::map(&candidates, |f| {
            // First check if it's a symlink using symlink_metadata (doesn't follow links)
            if let Ok(symlink_meta) = std::fs::symlink_metadata(f) {
                if symlink_meta.is_symlink() {
                    // For symlinks, follow them to check if they point to directories
                    if let Ok(metadata) = std::fs::metadata(f) {
                        // Symlink points to something - keep only if not a directory
                        !metadata.is_dir()
                    } else {
                        // Broken symlink (metadata() fails) - keep it
                        // Some tools like check-symlinks need to detect broken symlinks
                        true
                    }
                } else {
                    // Not a symlink - keep if not a directory
                    !symlink_meta.is_dir()
                }
            } else {
                // Can't stat it at all (deleted/renamed) - keep it
                true
            }
        });
        // `BTreeSet::retain` visits files in the same ascending order.
        let mut keep = keep.into_iter();
        files.retain(|_| keep.next().unwrap_or(true));

        // Union excludes from Settings and CLI options
        let settings = crate::settings::Settings::get();
        let mut all_excludes = settings.exclude.clone();

        // Add CLI --exclude patterns
        if let Some(cli_excludes) = &opts.exclude {
            all_excludes.extend(cli_excludes.iter().cloned());
        }

        if !all_excludes.is_empty() || !opts.exclude_regexes.is_empty() {
            // Excludes match repo-relative paths, so relativize absolute paths and
            // resolve `.`/`..` in file arguments. hk runs from the repo root.
            let cwd = std::env::current_dir().ok();
            let canonical_cwd = cwd.as_deref().and_then(|cwd| cwd.canonicalize().ok());
            let resolve = |f: &PathBuf| -> PathBuf {
                let has_parent_dir = f.components().any(|c| c == Component::ParentDir);
                if !has_parent_dir && !f.is_absolute() {
                    return normalize_lexically(f);
                }
                if !has_parent_dir
                    && let Some(rel) = cwd.as_deref().and_then(|cwd| f.strip_prefix(cwd).ok())
                {
                    return normalize_lexically(rel);
                }
                // `..` after a symlinked directory leaves the symlink's target, so
                // resolve the parent directory on disk. The file name is kept, so a
                // symlinked file matches by its own path.
                let resolved = f.file_name().and_then(|name| {
                    let parent = f.parent().filter(|p| !p.as_os_str().is_empty());
                    let parent = parent.unwrap_or(Path::new(".")).canonicalize().ok()?;
                    Some(parent.join(name))
                });
                match (resolved, canonical_cwd.as_deref()) {
                    (Some(resolved), Some(cwd)) => resolved
                        .strip_prefix(cwd)
                        .map(Path::to_path_buf)
                        .unwrap_or(resolved),
                    // The file no longer exists, so its path can only be resolved lexically
                    _ => {
                        let normalized = normalize_lexically(f);
                        cwd.as_deref()
                            .and_then(|cwd| normalized.strip_prefix(cwd).ok())
                            .map(Path::to_path_buf)
                            .unwrap_or(normalized)
                    }
                }
            };
            let relative = |f: &PathBuf| with_forward_slashes(resolve(f));
            let match_paths = files.iter().map(relative).collect::<Vec<_>>();
            let files_before = files.len();
            let mut exclude_files = HashSet::new();

            if !all_excludes.is_empty() {
                // Process excludes - handle both directory patterns and glob patterns
                debug!(
                    "files.exclude: patterns from settings/CLI: {:?}",
                    all_excludes
                );
                // A pattern naming a directory also excludes the directory's contents
                let expanded_excludes = glob::expand_directory_excludes(&all_excludes);
                debug!("files.exclude: expanded patterns: {:?}", expanded_excludes);
                exclude_files.extend(glob::get_matches(&expanded_excludes, &match_paths)?);
            }

            // Regexes from the top-level config `exclude` use step-level regex semantics
            for pattern in &opts.exclude_regexes {
                debug!("files.exclude: regex from config: {pattern:?}");
                let regex = crate::step::Pattern::Regex {
                    _type: "regex".to_string(),
                    pattern: pattern.clone(),
                };
                exclude_files.extend(glob::get_pattern_matches(&regex, &match_paths, None)?);
            }

            debug!(
                "files.exclude: matched and will exclude {} file(s)",
                exclude_files.len()
            );
            files.retain(|f| !exclude_files.contains(&relative(f)));
            debug!(
                "files.exclude: filtered files from {} to {}",
                files_before,
                files.len()
            );
        }
        file_progress.prop("files", &files.len());
        file_progress.set_status(ProgressStatus::Done);
        debug!("files: {files:?}");
        Ok(files)
    }

    fn start_hk_progress(&self, run_type: RunType, total_jobs: usize) -> Option<Arc<ProgressJob>> {
        if streams_step_output() {
            return None;
        }
        let builder = ProgressJobBuilder::new();
        #[cfg(unix)]
        let builder = builder.activity(format!("hk {}", self.name));
        let mut hk_progress = builder
            .body("{{hk}}{{hook}}{{message}}  {{progress_bar(flex=true)}} {{cur}}/{{total}}")
            .body_text(Some("{{hk}}{{hook}}{{message}}"))
            .prop(
                "hk",
                &format!(
                    "{} {} {}",
                    style::emagenta("hk").bold(),
                    style::edim(version::version()),
                    style::edim("by @jdx")
                )
                .to_string(),
            )
            .progress_current(0)
            .progress_total(total_jobs);
        if self.name == "check" || self.name == "fix" {
            hk_progress = hk_progress.prop("hook", "");
        } else {
            hk_progress = hk_progress.prop(
                "hook",
                &style::edim(format!(" – {}", self.name)).to_string(),
            );
        }
        if run_type == RunType::Fix {
            hk_progress = hk_progress.prop("message", &style::edim(" – fix").to_string());
        } else {
            hk_progress = hk_progress.prop("message", &style::edim(" – check").to_string());
        }
        Some(hk_progress.start())
    }
}

impl fmt::Display for Hook {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Use `/` separators, as git paths and exclude patterns do. Rebuilding a path
/// from components on Windows joins them with `\`, which regexes would not match.
pub(crate) fn with_forward_slashes(path: PathBuf) -> PathBuf {
    if cfg!(windows)
        && let Some(s) = path.to_str()
    {
        return PathBuf::from(s.replace('\\', "/"));
    }
    path
}

/// Remove `.` components and resolve `..` against preceding components without
/// touching the filesystem. Leading `..` components of a relative path are kept.
pub(crate) fn normalize_lexically(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => match normalized.components().next_back() {
                Some(Component::Normal(_)) => {
                    normalized.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                _ => normalized.push(".."),
            },
            c => normalized.push(c),
        }
    }
    normalized
}

fn all_files_in_dir(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = vec![];
    if Settings::get().walk_ignore {
        let walker = ignore::WalkBuilder::new(dir)
            .hidden(false) // Allow dotfiles like .gitignore, .env, etc.
            .build();
        for result in walker {
            let entry = result?;
            if entry.file_type().is_some_and(|ft| ft.is_file()) {
                files.push(entry.into_path());
            }
        }
    } else {
        for entry in xx::file::ls(dir)? {
            if entry.is_dir() {
                files.extend(all_files_in_dir(&entry)?);
            } else {
                files.push(entry);
            }
        }
    }
    Ok(files)
}

/// Report what the baseline did in a finished run, and write it after an
/// update or prune.
fn finish_baseline(
    groups: &[StepGroup],
    baseline: &crate::baseline::Run,
    failed_steps: &HashSet<String>,
    failure_is_allowed: impl Fn(&str) -> bool,
) -> Result<()> {
    use crate::baseline::Mode;
    let path = baseline.path.display();
    let recording = matches!(baseline.mode, Mode::Update | Mode::Prune);
    if recording {
        for step in groups
            .iter()
            .flat_map(|group| group.steps.values())
            .filter(|step| step.diagnostic_format.is_some() && !step.baseline_applies())
        {
            warn!(
                "{step}: not covered by the baseline: with check_failed_files, its check_diff or check_list_files decides the result"
            );
        }
        for step in baseline.unknown_steps() {
            warn!(
                "{step}: its findings are not all known (a check failed without findings hk could read, printed output hk could not fully read, or was stopped); its baseline entries were kept"
            );
        }
    }
    let matched: usize = baseline.baselined_counts().iter().map(|(_, n)| n).sum();
    match baseline.updated() {
        Some(updated) => {
            let outside = baseline.outside_count();
            if baseline.mode == Mode::Update && outside > 0 {
                warn!(
                    "{outside} finding{} outside the repository can't be recorded in {path}",
                    if outside == 1 { " is" } else { "s are" }
                );
            }
            let before = baseline.recorded().total();
            updated.write(&baseline.path)?;
            let after = updated.total();
            if baseline.mode == Mode::Update {
                info!("{path}: {after} finding{} recorded", plural(after));
                // A check passed only because its findings would be recorded,
                // but they were not: the run must not pass on them.
                // A step allowed to fail does not fail the run here either.
                let (allowed, unrecorded): (Vec<_>, Vec<_>) = baseline
                    .unrecorded_steps()
                    .into_iter()
                    .partition(|step| failure_is_allowed(step));
                for step in allowed {
                    warn!(
                        "{step}: a check failed on findings this update did not record, as the step's findings are not all known"
                    );
                }
                if !unrecorded.is_empty() {
                    jdx_err::bail!(
                        "{}: a check failed on findings this update did not record, as the step's findings are not all known; fix what kept them from being read and update again",
                        unrecorded.join(", ")
                    );
                }
            } else {
                let removed = before.saturating_sub(after);
                info!(
                    "{path}: {removed} finding{} that no longer occur{} removed, {after} left",
                    plural(removed),
                    if removed == 1 { "s" } else { "" }
                );
            }
        }
        None => {
            if matched > 0 {
                info!(
                    "{matched} finding{} matched the baseline in {path} and {} not reported",
                    plural(matched),
                    if matched == 1 { "was" } else { "were" }
                );
            }
            // Only worth acting on once the run's own failures are fixed.
            let stale: usize = baseline.stale().iter().map(|(_, n)| n).sum();
            if stale > 0 && failed_steps.is_empty() {
                warn!(
                    "{stale} finding{} in {path} no longer occur{}; run `hk check --prune-baseline` on the same files to remove {}",
                    plural(stale),
                    if stale == 1 { "s" } else { "" },
                    if stale == 1 { "it" } else { "them" }
                );
            }
        }
    }
    Ok(())
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// The findings baseline for a run of `opts`, or `None` when the run does
/// not use one: it fixes, `--no-baseline` was passed, or there is no file.
fn load_baseline(
    opts: &HookOptions,
    run_type: RunType,
    lock: Option<(PathBuf, Option<u32>)>,
    deadline: Option<Instant>,
) -> Result<Option<Arc<crate::baseline::Run>>> {
    use crate::baseline::{Baseline, Mode, Run};
    let mode = opts.baseline_mode;
    if mode == Mode::Off {
        return Ok(None);
    }
    // A baseline holds what `check` commands report; a fix run runs fixers.
    if run_type != RunType::Check {
        if matches!(mode, Mode::Update | Mode::Prune) {
            jdx_err::bail!(
                "--update-baseline and --prune-baseline need a run of check commands, but this run fixes; pass --check"
            );
        }
        return Ok(None);
    }
    let path = Settings::get().baseline.clone();
    if path.as_os_str().is_empty() {
        return Ok(None);
    }
    let lock = match lock {
        Some((lock_path, shared_mode)) => Some(lock_baseline(&lock_path, shared_mode, deadline)?),
        None => None,
    };
    let baseline = match Baseline::load(&path)? {
        Some(baseline) => baseline,
        None if mode == Mode::Update => Baseline::default(),
        None => {
            if mode == Mode::Prune {
                warn!("no baseline at {}; nothing to prune", path.display());
            }
            return Ok(None);
        }
    };
    // Every file is selected only by `--all` with nothing narrowing it for
    // this run; only then can a run judge findings that name no file.
    // Exclusions in config files define the project's files and hold for
    // every run, so they do not narrow it; `--exclude` and `HK_EXCLUDE` do.
    let all_files = opts.all
        && opts.glob.is_none()
        && opts.exclude.is_none()
        && std::env::var_os("HK_EXCLUDE").is_none_or(|value| value.is_empty())
        && opts.from_ref.is_none()
        && opts.ref_ranges.is_empty()
        && !opts.unstaged;
    Ok(Some(Arc::new(
        Run::new(path, mode, baseline, all_files).holding(lock),
    )))
}

/// Lock `path` for a baseline update or prune, waiting for another one to
/// finish until the hook's deadline, or [`BASELINE_LOCK_WAIT`] without one.
fn lock_baseline(
    path: &Path,
    shared_mode: Option<u32>,
    deadline: Option<Instant>,
) -> Result<std::fs::File> {
    let file = crate::stash_lock::open_lock_file(path, shared_mode)
        .wrap_err_with(|| format!("failed to open baseline lock {}", path.display()))?;
    let give_up = deadline.unwrap_or_else(|| Instant::now() + BASELINE_LOCK_WAIT);
    let mut waiting = false;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(std::fs::TryLockError::WouldBlock) => {}
            Err(std::fs::TryLockError::Error(err)) => {
                return Err(err).wrap_err_with(|| format!("failed to lock {}", path.display()));
            }
        }
        if Instant::now() >= give_up {
            jdx_err::bail!(
                "gave up waiting for another baseline update or prune to finish; it holds {}",
                path.display()
            );
        }
        if !waiting {
            waiting = true;
            info!(
                "waiting for another baseline update or prune to finish (it holds {})",
                path.display()
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// How long an update or prune waits for another to finish when the hook
/// has no `timeout`. A step that itself runs an update would otherwise wait
/// on its own run forever.
const BASELINE_LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(600);

fn build_skip_steps(settings: &Settings, opts: &HookOptions) -> IndexMap<String, SkipReason> {
    let mut m: IndexMap<String, SkipReason> = IndexMap::new();
    for s in env::HK_SKIP_STEPS.iter() {
        m.insert(
            s.clone(),
            SkipReason::DisabledByEnv("HK_SKIP_STEPS".to_string()),
        );
    }
    for s in settings.skip_steps.iter() {
        if !m.contains_key::<str>(s) {
            m.insert(s.clone(), SkipReason::DisabledByConfig);
        }
    }
    for s in opts.skip_step.iter() {
        m.insert(
            s.clone(),
            SkipReason::DisabledByCli(format!("--skip-step {}", s)),
        );
    }
    m
}

/// Builds the process for a hook-level `report` command and the text shown for it.
///
/// Like before `report` accepted structured commands, the command is not
/// rendered as a template: `HK_REPORT_JSON` carries the data. With `sandbox`,
/// the command runs in it.
fn report_runner(
    report: &Command,
    sandbox: Option<&crate::sandbox::CommandSandbox>,
) -> Result<(ensembler::CmdLineRunner, String)> {
    match report {
        Command::Spec(spec) => report_runner(&spec.command, sandbox),
        Command::Argv(command) => {
            validate_report_command(report)?;
            if let Some(sandbox) = sandbox {
                let (program, args) = sandbox.wrap(
                    command.argv[0].clone().into(),
                    command.argv[1..].iter().map(Into::into).collect(),
                )?;
                let cmd = ensembler::CmdLineRunner::new_direct(program).args(args);
                return Ok((cmd, command.argv.join(" ")));
            }
            // The same launcher step argv commands use, so a Windows `.cmd` or
            // `.bat` executable gets batch-file handling and arguments are not
            // re-parsed by `cmd.exe`.
            let cwd = std::env::current_dir()?;
            let cmd = crate::step::argv_runner(&command.argv, &cwd, None, None)?;
            Ok((cmd, command.argv.join(" ")))
        }
        Command::Shell(script) => {
            let run = script.to_string();
            if let Some(sandbox) = sandbox {
                let (program, args) = sandbox.wrap(
                    "sh".into(),
                    ["-o", "errexit", "-c", &run].map(Into::into).to_vec(),
                )?;
                let cmd = ensembler::CmdLineRunner::new_direct(program).args(args);
                return Ok((cmd, run));
            }
            let cmd = ensembler::CmdLineRunner::new("sh")
                .arg("-o")
                .arg("errexit")
                .arg("-c")
                .arg(&run);
            Ok((cmd, run))
        }
    }
}

/// Rejects a structured `report` argv without an executable, as step commands do.
fn validate_report_command(report: &Command) -> Result<()> {
    match report {
        Command::Spec(spec) => validate_report_command(&spec.command),
        Command::Argv(command) => {
            if command.argv.first().is_none_or(|exe| exe.trim().is_empty()) {
                jdx_err::bail!("structured argv command must contain an executable");
            }
            Ok(())
        }
        Command::Shell(_) => Ok(()),
    }
}

/// The paths by which a change to a config file can be stashed: each symlink,
/// of a directory or a file, met on the way to it, and what that resolves to.
fn config_file_keys(path: &Path) -> Vec<PathBuf> {
    // An entry itself, with its directories canonical. Stashing can have
    // deleted some of them, so canonicalize the nearest one that exists.
    let entry = |path: &Path| {
        path.ancestors().skip(1).find_map(|dir| {
            let rest = path.strip_prefix(dir).ok()?;
            Some(dir.canonicalize().ok()?.join(rest))
        })
    };
    let mut keys: Vec<PathBuf> = path.canonicalize().ok().into_iter().collect();
    let Ok(path) = std::path::absolute(path) else {
        return keys;
    };
    let mut todo: VecDeque<OsString> = path.iter().map(OsString::from).collect();
    let mut resolved = PathBuf::new();
    // As many links as Linux follows, so that a cycle ends.
    let mut links = 0;
    while let Some(part) = todo.pop_front() {
        if part == ".." {
            resolved.pop();
            continue;
        }
        resolved.push(part);
        if links < 40
            && let Ok(target) = std::fs::read_link(&resolved)
        {
            links += 1;
            keys.extend(entry(&resolved));
            resolved.pop();
            for part in target.iter().rev() {
                todo.push_front(part.into());
            }
        }
    }
    keys.extend(entry(&resolved));
    keys
}

/// The loaded config files, by every path [`config_file_keys`] gives for them.
fn canonical_config_files() -> BTreeSet<PathBuf> {
    // Loaded and cached before the hook started. An error here must not stop the run.
    let Ok(config) = crate::config::Config::get() else {
        return BTreeSet::new();
    };
    let spellings = config.import_spellings();
    config
        .source_files
        .into_iter()
        .chain(spellings)
        .flat_map(|p| config_file_keys(&p))
        .collect()
}

/// The config is loaded before the stash, so a run still uses the working-tree
/// version of any tracked config file whose changes were just set aside. Says so.
fn warn_unstaged_config(
    mut config_files: BTreeSet<PathBuf>,
    stashed: &BTreeSet<PathBuf>,
    untracked: &BTreeSet<PathBuf>,
) {
    if Settings::get().hide_warnings.contains("unstaged-config") {
        return;
    }
    // A file deleted from the worktree was not loaded, but the stash has just
    // brought it back: an `import*` match, or a config that discovery prefers.
    if let Ok(config) = crate::config::Config::get() {
        let restored = config.glob_source_files().into_iter();
        for p in restored.chain(config.selected_config_files()) {
            config_files.extend(config_file_keys(&p));
        }
    }
    // Stashed paths are relative to the work tree root, which is the current
    // directory. Some are gone from disk, so only the root is canonicalized.
    let Ok(root) = std::env::current_dir().and_then(|d| d.canonicalize()) else {
        return;
    };
    let stashed: HashSet<PathBuf> = stashed
        .difference(untracked)
        .map(|p| root.join(p))
        .collect();
    // Name what was stashed, which for a symlink may not be the path hk loaded.
    let unstaged: Vec<String> = config_files
        .iter()
        .filter(|p| stashed.contains(*p))
        .map(xx::file::display_path)
        .collect();
    if !unstaged.is_empty() {
        warn!(
            "unstaged changes in {} affect this run: hk loads its configuration before stashing, \
            so it uses the working-tree version, not the staged one. Stage or discard these changes, \
            or hide this warning with HK_HIDE_WARNINGS=unstaged-config.",
            unstaged.join(", ")
        );
    }
}

/// Every command the run could execute, as `step.field` (or `report`) with
/// its declared effect.
fn runnable_command_effects(
    groups: &[StepGroup],
    report: Option<&Command>,
    files: &[PathBuf],
    run_type: RunType,
    skip_steps: &IndexMap<String, SkipReason>,
) -> Result<Vec<(String, Option<CommandEffect>)>> {
    let mut commands = Vec::new();
    // The report command runs after every hook, so it is classified like a
    // step command.
    if let Some(report) = report {
        commands.push(("report".to_string(), report.effect()));
    }
    for group in groups {
        // Skipping generated files never narrows what is vetted: stashing can
        // change `.gitattributes`, and a fixer can add files that a step
        // selects after all. Widen the whole group, since which files its steps
        // share decides whether they check first.
        let mut group = group.clone();
        for step in group.steps.values_mut() {
            *step = step.with_generated_allowed();
        }
        let files_in_contention = group.files_in_contention_for(files, run_type)?;
        for (step_name, step) in &group.steps {
            let jobs = step.build_step_jobs(files, run_type, &files_in_contention, skip_steps)?;
            if jobs.iter().all(|job| job.skip_reason.is_some()) {
                continue;
            }
            for (field, command) in step.commands_for_jobs(run_type, &jobs) {
                commands.push((format!("{step_name}.{field}"), command.effect()));
            }
        }
    }
    Ok(commands)
}

fn validate_safe_commands(
    groups: &[StepGroup],
    report: Option<&Command>,
    files: &[PathBuf],
    run_type: RunType,
    skip_steps: &IndexMap<String, SkipReason>,
) -> Result<()> {
    let mut blockers = BTreeSet::new();
    for (name, effect) in runnable_command_effects(groups, report, files, run_type, skip_steps)? {
        match effect {
            None => {
                blockers.insert(format!("{name}: effect is unknown"));
            }
            Some(CommandEffect::Destructive) => {
                blockers.insert(format!("{name}: effect is destructive"));
            }
            Some(CommandEffect::Read | CommandEffect::Write) => {}
        }
    }
    if !blockers.is_empty() {
        jdx_err::bail!(
            "--safe refused to run:\n  {}",
            blockers.into_iter().join("\n  ")
        );
    }
    Ok(())
}

/// Under `--sandbox` without `--safe`, name the commands that will run
/// outside the sandbox because they declare no effect.
fn warn_unsandboxed_commands(
    groups: &[StepGroup],
    report: Option<&Command>,
    files: &[PathBuf],
    run_type: RunType,
    skip_steps: &IndexMap<String, SkipReason>,
) -> Result<()> {
    let unknown = runnable_command_effects(groups, report, files, run_type, skip_steps)?
        .into_iter()
        .filter(|(_, effect)| effect.is_none())
        .map(|(name, _)| name)
        .collect::<BTreeSet<_>>();
    if !unknown.is_empty() {
        warn!(
            "--sandbox: these commands declare no effect and run outside the sandbox: {}; add --safe to refuse them",
            unknown.into_iter().join(", ")
        );
    }
    Ok(())
}

/// Whether `Hook::file_list` selects files from the untracked files in the
/// status, for a run that does not stash. Keep it in step with the branches
/// there, which pick the first matching selector in this order.
fn file_selection_reads_untracked(opts: &HookOptions, defaults_to_staged: bool) -> bool {
    if opts.files.is_some() {
        false
    } else if opts.glob.is_some() || opts.unstaged {
        true
    } else if opts.from_ref.is_some() {
        false
    } else if opts.all {
        true
    } else {
        // Staged files only, or else staged, unstaged and untracked files
        !(opts.staged || defaults_to_staged)
    }
}

fn build_expr_ctx(
    git_status: &GitStatus,
    hook_vars: &IndexMap<String, serde_json::Value>,
) -> expr::Context {
    let mut expr_ctx = EXPR_CTX.clone();
    for (key, val) in hook_vars {
        if let Ok(val) = expr::to_value(val) {
            expr_ctx.insert(key.clone(), val);
        }
    }
    if let Ok(val) = expr::to_value(git_status) {
        expr_ctx.insert("git", val);
    }
    expr_ctx
}

fn early_exit_steps(
    groups: &[StepGroup],
    files: &BTreeSet<PathBuf>,
    run_type: RunType,
    skip_steps: &IndexMap<String, SkipReason>,
) -> Option<Vec<(String, String)>> {
    let files = files.iter().cloned().collect::<Vec<_>>();
    groups
        .iter()
        .flat_map(|group| group.steps.iter())
        .map(|(name, step)| {
            // Conditions are evaluated at execution time and can take
            // precedence over the no-files reason. Let normal execution record
            // their authoritative result instead of guessing here.
            if step.step_condition.is_some() || step.job_condition.is_some() {
                return None;
            }
            // Reuse job builder so machine output reports the same reason that
            // execution would have tracked for each skipped step.
            let jobs = step
                .build_step_jobs(&files, run_type, &Default::default(), skip_steps)
                .ok()?;
            if jobs.is_empty() {
                return Some((name.clone(), SkipReason::NoFilesToProcess.message()));
            }
            if jobs.iter().any(|job| job.skip_reason.is_none()) {
                return None;
            }
            let reason = jobs.first()?.skip_reason.as_ref()?.message();
            Some((name.clone(), reason))
        })
        .collect()
}

fn skip_reason_to_reason(reason: &SkipReason) -> Reason {
    let (kind, detail) = match reason {
        SkipReason::DisabledByEnv(src) => {
            (ReasonKind::EnvExclude, Some(format!("disabled via {src}")))
        }
        SkipReason::DisabledByCli(src) => {
            (ReasonKind::CliExclude, Some(format!("disabled via {src}")))
        }
        SkipReason::DisabledByConfig => (
            ReasonKind::ConfigExclude,
            Some("disabled via skip configuration".to_string()),
        ),
        SkipReason::MissingRequiredEnv(envs) => (
            ReasonKind::MissingRequiredEnv,
            Some(format!("missing: {}", envs.join(", "))),
        ),
        SkipReason::ProfileNotEnabled(profiles) => {
            let detail = if profiles.is_empty() {
                "required profile not enabled".to_string()
            } else {
                format!("required profile(s) not enabled: {}", profiles.join(", "))
            };
            (ReasonKind::ProfileExclude, Some(detail))
        }
        SkipReason::ProfileExplicitlyDisabled => (
            ReasonKind::ProfileExclude,
            Some("disabled by active profile".to_string()),
        ),
        SkipReason::NoCommandForRunType(rt) => {
            let rt_str = match rt {
                RunType::Check => "check",
                RunType::Fix => "fix",
            };
            (
                ReasonKind::NoCommand,
                Some(format!("no command defined for run type: {rt_str}")),
            )
        }
        SkipReason::NoFilesToProcess => (
            ReasonKind::FilterNoMatch,
            Some("no files matched filters".to_string()),
        ),
        SkipReason::ConditionFalse => (
            ReasonKind::ConditionFalse,
            Some("condition evaluated to false".to_string()),
        ),
    };
    Reason {
        kind,
        detail,
        data: HashMap::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_timeout_accepts_units_and_combinations() {
        use std::time::Duration;
        assert_eq!(parse_timeout("500ms"), Ok(Duration::from_millis(500)));
        assert_eq!(parse_timeout("10s"), Ok(Duration::from_secs(10)));
        assert_eq!(parse_timeout("1m30s"), Ok(Duration::from_secs(90)));
        assert_eq!(parse_timeout("2h"), Ok(Duration::from_secs(7200)));
    }

    #[test]
    fn parse_timeout_rejects_bad_values() {
        for bad in [
            "",
            "10",
            "s",
            "1x",
            "1.5s",
            "-1s",
            "0s",
            "1s foo",
            "18446744073709551615h",
        ] {
            assert!(parse_timeout(bad).is_err(), "{bad:?} should be rejected");
        }
    }

    fn argv_report(argv: &[&str]) -> Command {
        Command::Argv(crate::step::ArgvCommand {
            argv: argv.iter().map(|arg| arg.to_string()).collect(),
        })
    }

    #[test]
    fn report_argv_without_an_executable_is_a_config_error() {
        for argv in [&[][..], &[""], &["  ", "x"]] {
            let report = argv_report(argv);
            let err = validate_report_command(&report).unwrap_err().to_string();
            assert!(
                err.contains("must contain an executable"),
                "{argv:?}: {err}"
            );
            assert!(report_runner(&report, None).is_err(), "{argv:?}");
        }
        assert!(validate_report_command(&argv_report(&["true"])).is_ok());
    }

    #[test]
    fn report_hook_init_rejects_an_empty_argv() {
        let mut hook = Hook {
            report: Some(argv_report(&[])),
            ..Hook::default()
        };
        let err = hook.init("check").unwrap_err().to_string();
        assert!(err.contains("hook `check`: report:"), "{err}");
    }

    #[test]
    fn report_argv_is_displayed_and_runs_directly() {
        let (_, shown) = report_runner(&argv_report(&["echo", "a b"]), None).unwrap();
        assert_eq!(shown, "echo a b");
    }

    #[test]
    fn normalize_lexically_resolves_dot_segments() {
        let cases = [
            ("src/../vendor/lib.js", "vendor/lib.js"),
            ("./vendor/./lib.js", "vendor/lib.js"),
            ("../outside.js", "../outside.js"),
            ("a/../../outside.js", "../outside.js"),
            ("/repo/src/../vendor/lib.js", "/repo/vendor/lib.js"),
            ("/../lib.js", "/lib.js"),
        ];
        for (input, expected) in cases {
            assert_eq!(
                normalize_lexically(Path::new(input)),
                PathBuf::from(expected),
                "{input}"
            );
        }
    }

    #[test]
    fn exclude_match_paths_use_forward_slashes() {
        let path = with_forward_slashes(normalize_lexically(Path::new("src/../vendor/lib.js")));
        assert_eq!(path.to_str(), Some("vendor/lib.js"));
    }

    #[test]
    fn step_or_group_serializes_flat_step_for_cache_round_trip() {
        let original: StepOrGroup =
            serde_json::from_value(json!({"_type": "step", "check": "echo ok"})).unwrap();

        let serialized = serde_json::to_value(&original).unwrap();

        assert_eq!(serialized["_type"], "step");
        assert_eq!(serialized["check"]["other"], "echo ok");

        let round_trip: StepOrGroup = serde_json::from_value(serialized).unwrap();
        let StepOrGroup::Step(step) = round_trip else {
            panic!("expected step");
        };
        assert!(step.check.is_some());
    }

    #[test]
    fn step_or_group_serializes_flat_group_for_cache_round_trip() {
        let original: StepOrGroup = serde_json::from_value(json!({
            "_type": "group",
            "steps": {
                "echo": {
                    "check": "echo ok"
                }
            }
        }))
        .unwrap();

        let serialized = serde_json::to_value(&original).unwrap();

        assert_eq!(serialized["_type"], "group");
        assert_eq!(serialized["steps"]["echo"]["check"]["other"], "echo ok");

        let round_trip: StepOrGroup = serde_json::from_value(serialized).unwrap();
        let StepOrGroup::Group(group) = round_trip else {
            panic!("expected group");
        };
        assert!(group.steps.contains_key("echo"));
    }

    #[test]
    fn step_or_group_rejects_unknown_type_even_with_steps() {
        let err = serde_json::from_value::<StepOrGroup>(json!({
            "_type": "grup",
            "steps": {}
        }))
        .unwrap_err();

        assert!(
            err.to_string()
                .contains("unknown step or group _type \"grup\"")
        );
    }

    #[test]
    fn step_or_group_rejects_non_string_type_even_with_steps() {
        let err = serde_json::from_value::<StepOrGroup>(json!({
            "_type": true,
            "steps": {}
        }))
        .unwrap_err();

        assert!(err.to_string().contains("_type must be a string"));
    }

    #[test]
    fn step_or_group_infers_untagged_object_with_steps_as_group() {
        let value = serde_json::from_value::<StepOrGroup>(json!({
            "steps": {}
        }))
        .unwrap();

        assert!(matches!(value, StepOrGroup::Group(_)));
    }

    #[test]
    fn step_or_group_treats_step_tag_with_steps_as_group() {
        let value = serde_json::from_value::<StepOrGroup>(json!({
            "_type": "step",
            "steps": {
                "echo": {
                    "check": "echo ok"
                }
            }
        }))
        .unwrap();

        let StepOrGroup::Group(group) = value else {
            panic!("expected group");
        };
        assert!(group.steps.contains_key("echo"));
    }
}
