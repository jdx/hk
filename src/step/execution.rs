//! Step execution orchestration.
//!
//! This module contains `run_all_jobs`, the main entry point for executing a step.
//! It handles:
//!
//! - Waiting for dependencies
//! - Creating and spawning jobs concurrently
//! - Check-first mode with diff application
//! - File staging after fixes
//! - Progress tracking and error aggregation

use crate::error::Error;
use crate::git::Git;
use crate::hook::SkipReason;
use crate::step_context::StepContext;
use crate::step_job::StepJobStatus;
use crate::{Result, glob, tera};
use indexmap::IndexSet;
use itertools::Itertools;
use jdx_err::WrapErr;
use std::collections::{BTreeSet, HashSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use tokio::sync::OwnedSemaphorePermit;
use tokio_util::sync::CancellationToken;

use super::expr_env::eval_condition;
use super::types::{AllowFailure, CheckFirstCmd, RunType, Step};
use crate::step_depends::StepDepends;

/// How long jobs get to wind down after a cancellation (a fail-fast abort or a
/// user's Ctrl-C) before they are aborted. Cancelled commands are killed at once, so this only bounds a
/// job stuck somewhere unexpected.
const CANCELLED_JOBS_GRACE: Duration = Duration::from_secs(10);

/// Wait for the step tasks left in `set` after a fail-fast abort has
/// cancelled their commands, so none is still starting a process when hk
/// exits.
///
/// hk exits with `std::process::exit` on failure, which ends worker threads
/// wherever they are. On Windows a thread ended while it is creating a
/// process can leave the child suspended forever, holding hk's stdout and
/// stderr open, so a reader of hk's output never sees it end.
///
/// Each step task joins its own jobs with `join_jobs`, which aborts jobs
/// still running `CANCELLED_JOBS_GRACE` after the cancellation and then waits
/// for them. Aborting a step task instead would drop its jobs without waiting
/// for them, so step tasks get twice that long. Ones still running after that
/// are aborted, which ends them at their next await, after any synchronous
/// call they are in returns. Their results are discarded: the caller already
/// has the error it reports.
pub(crate) async fn drain_aborted_jobs<T: 'static>(set: &mut tokio::task::JoinSet<T>) {
    drain_jobs(set, CANCELLED_JOBS_GRACE * 2).await
}

async fn drain_jobs<T: 'static>(set: &mut tokio::task::JoinSet<T>, grace: Duration) {
    let drain = async {
        while let Some(res) = set.join_next().await {
            if let Err(e) = res
                && e.is_panic()
            {
                debug!("job panicked after fail-fast abort: {e}");
            }
        }
    };
    if tokio::time::timeout(grace, drain).await.is_err() {
        debug!("jobs did not stop within the grace period after cancellation, aborting them");
        set.abort_all();
        while set.join_next().await.is_some() {}
    }
}

/// Wait for every job task and return their results, or the most severe error.
///
/// A failed job does not end the wait. Dropping the set instead would abort
/// sibling jobs wherever they happen to be, including after their command
/// finished but before they recorded its diagnostics, so which diagnostics a
/// failed run reported depended on timing.
///
/// `on_failure` runs for each error until it returns a future. That future
/// cancels the siblings' commands (fail-fast); the siblings then get `grace`
/// to return before they are aborted. Without one (`--no-fail-fast`, an
/// allowed failure) siblings run to completion.
///
/// Whenever `cancel` is cancelled, including by a user's Ctrl-C while no job
/// has failed, the jobs get the same `grace` before they are aborted, so a
/// job stuck where the token is not observed cannot keep the run waiting.
/// Jobs aborted this way are not errors.
///
/// The error returned is the first one, except that an error `is_allowed`
/// rejects replaces an allowed one, so a job that could not run is never
/// hidden behind another job's allowed command failure. Likewise a real
/// failure replaces a first error that is only a cancellation. Other later errors,
/// such as a sibling reporting its command was cancelled, are only logged.
async fn join_jobs<T, Fut>(
    mut set: tokio::task::JoinSet<Result<T>>,
    cancel: &CancellationToken,
    grace: Duration,
    is_allowed: impl Fn(&jdx_err::Report) -> bool,
    mut on_failure: impl FnMut(&jdx_err::Report) -> Option<Fut>,
) -> Result<Vec<T>>
where
    T: 'static,
    Fut: Future<Output = ()>,
{
    let mut done = Vec::new();
    let mut first_error: Option<(jdx_err::Report, bool)> = None;
    let mut cancelled = false;
    let mut deadline = None;
    let mut cancel_seen = false;
    loop {
        let next = tokio::select! {
            biased;
            _ = async { tokio::time::sleep_until(deadline.unwrap()).await }, if deadline.is_some() => {
                debug!(
                    "jobs did not stop within the grace period after cancellation, aborting them"
                );
                set.abort_all();
                deadline = None;
                continue;
            }
            _ = cancel.cancelled(), if !cancel_seen => {
                cancel_seen = true;
                deadline.get_or_insert(tokio::time::Instant::now() + grace);
                continue;
            }
            next = set.join_next() => next,
        };
        let Some(res) = next else { break };
        let err = match res {
            Ok(Ok(value)) => {
                done.push(value);
                continue;
            }
            Ok(Err(err)) => err,
            Err(e) => match e.try_into_panic() {
                Ok(panic) => std::panic::resume_unwind(panic),
                Err(e) if e.is_cancelled() => {
                    debug!("job aborted after cancellation");
                    continue;
                }
                Err(e) => e.into(),
            },
        };
        if !cancelled && let Some(cancel) = on_failure(&err) {
            cancel.await;
            cancelled = true;
            deadline.get_or_insert(tokio::time::Instant::now() + grace);
        }
        let allowed = is_allowed(&err);
        let is_cancelled = cancel.is_cancelled() && crate::error::is_cancellation(&err);
        match &first_error {
            None => first_error = Some((err, allowed)),
            Some((_, true)) if !allowed => first_error = Some((err, allowed)),
            // A real failure always wins over a job that was only cancelled,
            // whichever reports first.
            Some((first, false))
                if !allowed
                    && !is_cancelled
                    && cancel.is_cancelled()
                    && crate::error::is_cancellation(first) =>
            {
                first_error = Some((err, allowed))
            }
            Some(_) => debug!("another job failed after the first: {err:#}"),
        }
    }
    match first_error {
        Some((err, _)) => Err(err),
        None => Ok(done),
    }
}

/// Marks a step done when it ends while the run is cancelled, on every exit
/// path (return, error, or the task being dropped). A failure that is not a
/// cancellation is left alone: dependents must not start after it.
struct WakeDependentsOnCancel {
    ctx: Arc<StepContext>,
    step: String,
}

impl Drop for WakeDependentsOnCancel {
    fn drop(&mut self) {
        wake_dependents_if_cancelled(&self.ctx.depends, &self.step, &self.ctx.hook_ctx.failed);
    }
}

fn wake_dependents_if_cancelled(depends: &StepDepends, step: &str, cancel: &CancellationToken) {
    if cancel.is_cancelled() {
        let _ = depends.mark_done(step);
    }
}

/// Wait on the original cancellation-aware future. Only announce a wait
/// once the dependency has a public ID, without holding the context lock
/// across a write or changing when a step actually starts.
async fn wait_for_step(ctx: &StepContext, dep: &str) -> Result<()> {
    let wait = wait_for_dependency(&ctx.depends, dep, &ctx.hook_ctx.failed);
    #[cfg(unix)]
    if !ctx.step.hide && clx::progress::pipe::attached() && !ctx.depends.is_done(dep) {
        use clx::progress::pipe::{self, Record};
        let id_of = |step: &StepContext| {
            step.progress
                .child_env()?
                .into_iter()
                .find(|(key, _)| *key == "CLX_PARENT_ID")
                .map(|(_, id)| id)
        };
        tokio::pin!(wait);
        loop {
            tokio::select! {
                biased;
                result = &mut wait => return result,
                _ = tokio::time::sleep(Duration::from_millis(150)) => {}
            }
            let dependency = ctx.hook_ctx.step_contexts.lock().unwrap().get(dep).cloned();
            let Some(dependency) = dependency else {
                return wait.await;
            };
            let Some(on) = id_of(&dependency) else {
                continue;
            };
            if ctx.hook_ctx.failed.is_cancelled() {
                return wait.await;
            }
            // Use the same status lock and visibility rules as normal step
            // updates. A simultaneous abort must remain the final state.
            ctx.update_progress();
            let Some(id) = id_of(ctx) else {
                return wait.await;
            };
            let _ = pipe::send(&Record::Waiting { id: id.clone(), on });
            let result = wait.await;
            let _ = pipe::send(&Record::Resume { id });
            return result;
        }
    }
    wait.await
}

/// Wait until `dep` is done. A cancelled run ends the wait with a cancellation
/// error even if `dep` never reports done, and a dependency that finished by
/// being cancelled does not let the waiting step start.
async fn wait_for_dependency(
    depends: &StepDepends,
    dep: &str,
    cancel: &CancellationToken,
) -> Result<()> {
    tokio::select! {
        res = depends.wait_for(dep) => res?,
        _ = cancel.cancelled() => {}
    }
    if cancel.is_cancelled() {
        return Err(ensembler::Error::Cancelled.into());
    }
    Ok(())
}

/// Run again every check that passed in this fix run before another step's
/// fix changed one of its files (see [`crate::passed_checks`]), so the run
/// fails if the fixed files no longer pass.
///
/// Each stale job runs on the same files as before, in the hook's step groups
/// and their order, and reports like the step it belongs to.
pub(crate) async fn recheck_stale_checks(
    hook_ctx: &Arc<crate::hook::HookContext>,
    fail_fast: bool,
) -> Result<()> {
    let stale = hook_ctx.passed_checks.take_stale();
    if stale.is_empty() {
        return Ok(());
    }
    let mut by_step: indexmap::IndexMap<String, Vec<crate::step_job::StepJob>> =
        indexmap::IndexMap::new();
    for check in stale {
        let mut job = check.job;
        let fixers = check.changed_by.iter().join(", ");
        debug!(
            "{}: checking again after {fixers} changed its files",
            job.step
        );
        job.recheck_after = Some(fixers);
        by_step.entry(job.step.name.clone()).or_default().push(job);
    }
    // Keep the hook's groups and their order, so an exclusive step still runs
    // alone, and steps in a group run together as they did the first time.
    let mut groups: Vec<Vec<Vec<crate::step_job::StepJob>>> = hook_ctx
        .groups
        .iter()
        .map(|group| {
            group
                .steps
                .values()
                .filter_map(|step| by_step.shift_remove(&step.name))
                .collect()
        })
        .collect();
    groups.push(by_step.into_values().collect());
    let mut result = Ok(());
    let mut groups = groups.into_iter().filter(|group| !group.is_empty());
    for group in groups.by_ref() {
        result = result.and(recheck_group(hook_ctx, group, fail_fast).await);
        if fail_fast && result.is_err() {
            break;
        }
    }
    // A fix made the first pass of these stale, and they never ran again, so
    // they did not pass: report them as cancelled, like steps that never ran.
    let mut finished = hook_ctx.finished_steps.lock().unwrap();
    for jobs in groups.flatten() {
        finished.remove(&jobs[0].step.name);
    }
    result
}

/// Run the stale checks of one step group again, each step's jobs together.
/// A step waits for the steps it depends on among them, as in the first run.
async fn recheck_group(
    hook_ctx: &Arc<crate::hook::HookContext>,
    group: Vec<Vec<crate::step_job::StepJob>>,
    fail_fast: bool,
) -> Result<()> {
    let steps: Vec<Arc<Step>> = group.iter().map(|jobs| jobs[0].step.clone()).collect();
    let depends = Arc::new(StepDepends::new(
        &steps.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
    ));
    let batch_jobs = Arc::new(crate::step::SharedBatchJobs::new(steps.clone()));
    let mut set = tokio::task::JoinSet::new();
    for (step, jobs) in steps.into_iter().zip(group) {
        let ctx = Arc::new(StepContext {
            step: step.clone(),
            hook_ctx: hook_ctx.clone(),
            depends: depends.clone(),
            batch_jobs: batch_jobs.clone(),
            progress: step.build_step_progress(hook_ctx.hk_progress.as_ref()),
            files_added: Default::default(),
            jobs_remaining: Default::default(),
            jobs_total: Default::default(),
            status: Default::default(),
            // Every fixer has finished by the time stale checks run again.
            fixer_files: Default::default(),
            fixers_not_awaited: Default::default(),
        });
        hook_ctx
            .step_contexts
            .lock()
            .unwrap()
            .insert(step.name.clone(), ctx.clone());
        let hook_ctx = hook_ctx.clone();
        set.spawn(async move {
            let result = async {
                for dep in &step.depends {
                    wait_for_step(&ctx, dep).await?;
                }
                step.clone()
                    .recheck_jobs(ctx.clone(), jobs, fail_fast)
                    .await
            }
            .await;
            // However the step ended, the steps waiting for it can go on.
            let _ = ctx.depends.mark_done(&step.name);
            hook_ctx
                .step_contexts
                .lock()
                .unwrap()
                .shift_remove(&step.name);
            let failure_allowed = match &result {
                Err(err) if crate::error::is_command_failure(err) => {
                    step.failure_is_allowed(&hook_ctx.expr_ctx())?
                }
                _ => false,
            };
            if let Err(err) = &result {
                ctx.status_error(err);
            }
            if failure_allowed {
                hook_ctx.mark_step_failure_allowed(&step.name);
                Ok(())
            } else {
                result
            }
        });
    }
    let mut result = Ok(());
    while let Some(res) = set.join_next().await {
        match res {
            Ok(Ok(())) => {}
            Ok(Err(err)) => {
                if hook_ctx
                    .fail_fast_aborted
                    .load(std::sync::atomic::Ordering::SeqCst)
                    && crate::error::is_cancellation(&err)
                {
                    continue;
                }
                if fail_fast && !crate::step_group::cancelled_by_user(hook_ctx) {
                    crate::step_group::abort_running_steps(hook_ctx).await;
                    drain_aborted_jobs(&mut set).await;
                    return Err(err);
                }
                if result.is_ok() {
                    result = Err(err);
                } else {
                    result = result.wrap_err(err);
                }
            }
            Err(e) => std::panic::resume_unwind(e.into_panic()),
        }
    }
    result
}

/// Default stage pattern for steps with fix commands when staging is enabled.
static DEFAULT_STAGE: LazyLock<Vec<String>> = LazyLock::new(|| vec!["<JOB_FILES>".to_string()]);

impl Step {
    pub(crate) fn failure_is_allowed(&self, ctx: &expr::Context) -> Result<bool> {
        match &self.allow_failure {
            AllowFailure::Bool(allow) => Ok(*allow),
            AllowFailure::Expression(expression) => {
                let value = eval_condition(expression, ctx)?;
                match value {
                    expr::Value::Bool(allow) => Ok(allow),
                    _ => jdx_err::bail!(
                        "{self}: allow_failure expression must evaluate to a boolean"
                    ),
                }
            }
        }
    }

    /// Execute all jobs for this step.
    ///
    /// This is the main orchestration function that:
    /// 1. Waits for dependent steps to complete
    /// 2. Creates jobs based on files and configuration
    /// 3. Spawns jobs concurrently using tokio tasks
    /// 4. Handles check-first mode and diff application
    /// 5. Stages modified files after fixes
    /// 6. Updates progress tracking
    ///
    /// # Arguments
    ///
    /// * `ctx` - The step context (wrapped in Arc for sharing)
    /// * `semaphore` - Optional semaphore permit for concurrency control
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, `Err` if any job fails
    pub(crate) async fn run_all_jobs(
        self: Arc<Self>,
        ctx: Arc<StepContext>,
        semaphore: Option<OwnedSemaphorePermit>,
        fail_fast: bool,
    ) -> Result<()> {
        // Whatever way this step ends, a cancelled run must wake its dependents.
        let _wake_dependents = WakeDependentsOnCancel {
            ctx: ctx.clone(),
            step: self.name.clone(),
        };
        let semaphore = self.wait_for_depends(&ctx, semaphore).await?;
        let ctx = Arc::new(ctx);

        if let Some(step_condition) = &self.step_condition {
            let val = eval_condition(step_condition, &ctx.hook_ctx.expr_ctx())?;
            debug!("{self}: condition: {step_condition} = {val}");
            if val == expr::Value::Bool(false) {
                self.mark_skipped(&ctx, &SkipReason::ConditionFalse)?;
                ctx.hook_ctx.dec_total_jobs(1);
                return Ok(());
            }
        }

        let files = ctx.hook_ctx.files();
        let mut jobs = self.build_step_jobs_shared(
            &files,
            ctx.hook_ctx.run_type,
            &ctx.hook_ctx.files_in_contention.lock().unwrap(),
            &ctx.hook_ctx.skip_steps,
            self.batch
                .then(|| {
                    ctx.batch_jobs.for_step(
                        &self.name,
                        &files,
                        ctx.hook_ctx.run_type,
                        &ctx.hook_ctx.skip_steps,
                    )
                })
                .flatten(),
        )?;
        // When this hook stages fixes with the default `stage`, a step that can
        // list or diff the files it would change checks first if any of its
        // files has unstaged changes, so only files it changed are fixed and
        // staged. Otherwise staging picks up exactly the files the fix changed,
        // and the check would only run the tool twice.
        if ctx.hook_ctx.should_stage
            && self.stage.is_none()
            && matches!(ctx.hook_ctx.run_type, RunType::Fix)
            && (self.check_list_files.is_some() || self.check_diff.is_some())
        {
            let unstaged = ctx.hook_ctx.initial_unstaged.lock().unwrap();
            for job in &mut jobs {
                if job.files.iter().any(|f| unstaged.contains(f)) {
                    job.check_first = true;
                }
            }
        }
        // A step that runs its fixer instead of applying its diff still checks
        // first when the hook stages fixes: in a typical commit the check
        // passes, which skips both the fixer and staging. This needs a
        // `check_diff` command for this platform; a platform-specific script
        // can be empty.
        if ctx.hook_ctx.should_stage
            && matches!(ctx.hook_ctx.run_type, RunType::Fix)
            && !self.applies_check_diff()
            && matches!(self.check_first_cmd(), Some(CheckFirstCmd::Diff(_)))
        {
            for job in &mut jobs {
                job.check_first = true;
            }
        }
        // Apply ARG_MAX-safe auto-batching now that the full tera context is
        // available — only split jobs whose rendered run command would actually
        // exceed the limit.
        let mut jobs = self.auto_batch_jobs(jobs, &ctx.hook_ctx.tctx)?;
        if let Some(job) = jobs.first_mut() {
            job.semaphore = Some(semaphore);
        }
        // The files this step can still fix are now known exactly: jobs that
        // only check any other file no longer wait for this step.
        ctx.set_fixer_jobs(&jobs);
        // Count all jobs (including those that will be marked skipped) for totals.
        // This avoids total being less than the number of completions we emit.
        let total_jobs_for_step = jobs.len();
        let non_skip_jobs = jobs.iter().filter(|j| j.skip_reason.is_none()).count();
        ctx.set_jobs_total(non_skip_jobs);
        if total_jobs_for_step > 0 {
            // Replace the single-step placeholder with the actual number of jobs.
            // Add the extra jobs beyond the placeholder 1.
            ctx.hook_ctx
                .inc_total_jobs(total_jobs_for_step.saturating_sub(1));
        } else {
            // If there are zero jobs after expansion, decrement the placeholder 1 we pre-added
            // for the step so the total does not exceed the number of completions.
            ctx.hook_ctx.dec_total_jobs(1);
            // Steps that `depends` on this one are waiting for it to finish; with
            // no jobs, nothing else would ever mark it done.
            self.mark_skipped(&ctx, &SkipReason::NoFilesToProcess)?;
            return Ok(());
        }
        // Capture the full set of files this step will actually operate on across all jobs.
        // We'll use this to scope staging so that broad stage globs (e.g., prettier's *.yaml)
        // cannot rope unrelated, non-job files into the index.
        let all_job_files: IndexSet<PathBuf> =
            jobs.iter().flat_map(|j| j.files.iter().cloned()).collect();

        // Set when a job ran its fix. The files jobs return don't tell: a step
        // without file filters also runs with no files, as for a commit that
        // only deletes files, and can still change files that `stage` names.
        let ran_fix = Arc::new(AtomicBool::new(false));

        let mut set = tokio::task::JoinSet::new();
        for job in jobs {
            let ran_fix = ran_fix.clone();
            let ctx = ctx.clone();
            let step = job.step.clone();
            let mut job = job;
            set.spawn(async move {
                // However this job ends, jobs waiting to check its files no
                // longer wait for it.
                let _fixer_job = ctx.fixer_job(&job.files);
                let original_job_files = job.files.clone();
                // A check that keeps seeing new destinations or intervening
                // writes must eventually reach the fixer.
                const MAX_PATCH_RETRIES: usize = 8;
                let mut retried_existing_creations = HashSet::new();
                let mut patch_retries = 0;
                let mut focused_check_failed = false;
                let mut focused_check_output: Option<(String, String, String)> = None;
                if let Some(reason) = &job.skip_reason {
                    step.mark_skipped(&ctx, reason)?;
                    // Skipped jobs reduce the total rather than incrementing completed
                    // This shows actual work remaining vs work done
                    ctx.hook_ctx.dec_total_jobs(1);
                    return Ok(vec![]);
                }
                if job.check_first {
                    let prev_run_type = job.run_type;
                    job.run_type = RunType::Check;
                    let check_first_cmd = step.check_first_cmd();
                    // A patch computed under read locks goes stale if another step
                    // writes its files before this one can lock them for writing;
                    // `check_diff` then runs again, under write locks.
                    'check_first: loop {
                        match step.run(&ctx, &mut job).await {
                            Ok(()) => {
                                debug!("{step}: successfully ran check step first");
                                ctx.hook_ctx.inc_completed_jobs(1);
                                // When check and fix are the same command (a
                                // pre-commit-style fixer), this run was the fix: its
                                // files go to staging like any fixer's.
                                if step.check_is_fix() && !matches!(job.status, StepJobStatus::Pending)
                                {
                                    // `check_diff` or `check_list_files` runs in
                                    // place of the check, and is not the fix.
                                    if matches!(check_first_cmd, Some(CheckFirstCmd::Check(_)))
                                        && !step.skipped_for_deleted_files(&job)
                                    {
                                        ran_fix.store(true, Ordering::Relaxed);
                                    }
                                    return Ok(job.files.clone());
                                }
                                return Ok(vec![]);
                            }
                            Err(e) => {
                                if let Some(Error::CheckListFailed { source: _, stdout, stderr, combined }) =
                                    e.downcast_ref::<Error>()
                                {
                                    debug!("{step}: failed check step first: check list or diff failed");
                                    // Log stderr if present (informational/warnings only)
                                    if !stderr.trim().is_empty() {
                                        debug!("{step}: check stderr output:\n{}", stderr);
                                    }
                                    // The command runner records ordinary diagnostic output, but
                                    // check-first errors return through a dedicated error type.
                                    // Preserve that listing/diff output for structured reporting.
                                    let diagnostic_dir =
                                        step.render_dir(&job.tctx(&ctx.hook_ctx.tctx))?;
                                    ctx.hook_ctx.append_diagnostic_output(
                                        &step.name,
                                        diagnostic_dir.as_deref(),
                                        stdout,
                                        stderr,
                                        combined,
                                    );
                                    // Only `check_diff` prints a patch; a listing is not one.
                                    if matches!(check_first_cmd, Some(CheckFirstCmd::Diff(_))) {
                                        ctx.hook_ctx.record_check_diff_patch(
                                            &step.name,
                                            diagnostic_dir.as_deref(),
                                            stdout,
                                        );
                                    }
                                    if step.check_failed_files
                                        && matches!(prev_run_type, RunType::Check)
                                    {
                                        focused_check_failed = true;
                                        focused_check_output =
                                            Some((stdout.clone(), stderr.clone(), combined.clone()));
                                    }
                                    // Parse according to the check-first command that actually ran.
                                    // Platform-specific Script values can be empty, in which case
                                    // check_first_cmd falls back to the next available command.
                                    let (files, created, extras, outside_job, diff_dir) = if matches!(
                                        check_first_cmd,
                                        Some(CheckFirstCmd::Diff(_))
                                    ) {
                                        let dir = step.render_dir(&job.tctx(&ctx.hook_ctx.tctx))?;
                                        let parsed = step.filter_files_from_check_diff(
                                            &job.files,
                                            stdout,
                                            dir.as_deref(),
                                        );
                                        // Patch application resolves `dir` before writing. Use
                                        // that same destination for locks and staging, including
                                        // when `dir` is a symlink into the repository.
                                        let root = std::env::current_dir()?.canonicalize()?;
                                        let base = PathBuf::from(dir.as_deref().unwrap_or("."));
                                        let base = base.canonicalize().unwrap_or(base);
                                        let created = parsed.created.into_iter().map(|path| {
                                            let path = if path.is_relative() {
                                                base.join(path)
                                            } else {
                                                path
                                            };
                                            path.strip_prefix(&root).unwrap_or(&path).to_path_buf()
                                        }).collect::<Vec<_>>();
                                        // These are paths in `dir` as written, so a symlinked
                                        // `dir` is resolved for them too.
                                        let written_dir = Path::new(dir.as_deref().unwrap_or("."));
                                        let outside_job = parsed.outside_job.into_iter().map(|path| {
                                            let path = match path.strip_prefix(written_dir) {
                                                Ok(in_dir) => base.join(in_dir),
                                                Err(_) => path,
                                            };
                                            path.strip_prefix(&root).unwrap_or(&path).to_path_buf()
                                        }).collect::<Vec<_>>();
                                        (parsed.files, created, parsed.extras, outside_job, dir)
                                    } else if matches!(
                                        check_first_cmd,
                                        Some(CheckFirstCmd::ListFiles(_))
                                    ) {
                                        let dir = step.render_dir(&job.tctx(&ctx.hook_ctx.tctx))?;
                                        let (files, extras) = step.filter_files_from_check_list(
                                            &job.files,
                                            stdout,
                                            dir.as_deref(),
                                        );
                                        (files, Vec::new(), extras, Vec::new(), None)
                                    } else {
                                        (job.files.clone(), Vec::new(), Vec::new(), Vec::new(), None)
                                    };
                                    // Files the output names outside this job, which it
                                    // holds no locks on.
                                    let names_other_files = !extras.is_empty();
                                    // A patch can change these, and a check may
                                    // already have passed on them.
                                    let root = std::env::current_dir()?.canonicalize()?;
                                    // A path can also name a job file from the root and
                                    // another file in the step's `dir`, where a patch is
                                    // applied.
                                    let applies_outside_job = !outside_job.is_empty();
                                    let other_files: Vec<PathBuf> = extras
                                        .iter()
                                        .chain(&outside_job)
                                        .map(|f| f.strip_prefix(&root).unwrap_or(f).to_path_buf())
                                        .collect();
                                    for f in extras {
                                        warn!(
                                            "{step}: file in check output not found in original files: {}",
                                            f.display()
                                        );
                                    }

                                    // A creation header can name a file that was already in
                                    // this job. Keep it among the files sent to the fixer if
                                    // applying the patch fails or is disabled.
                                    let mut files = files;
                                    files.extend(
                                        created
                                            .iter()
                                            .filter(|path| original_job_files.contains(path))
                                            .cloned(),
                                    );
                                    let files: Vec<_> = files.into_iter().collect::<IndexSet<_>>().into_iter().collect();
                                    let patch_job_files = files.clone();
                                    // A creation-only patch still needs the original inputs if
                                    // application is disabled or falls back to the fixer.
                                    if files.is_empty()
                                        && matches!(check_first_cmd, Some(CheckFirstCmd::Diff(_)))
                                    {
                                        debug!("{step}: check_diff named no job files, keeping original files for the fixer");
                                    } else if files.is_empty()
                                        && matches!(check_first_cmd, Some(CheckFirstCmd::ListFiles(_)))
                                    {
                                        // For check_list_files: non-zero exit with no files is an error
                                        // (Tool failed, not "files need fixing")
                                        error!("{step}: check_list_files failed with no files in output");
                                        return Err(e);
                                    } else {
                                        job.files = files;
                                    }

                                    // Try to apply diff directly when check_diff is defined and we're in Fix mode
                                    // (prev_run_type is the original mode; job.run_type was temporarily changed to Check)
                                    // A step with `apply_check_diff = false` runs its fixer on the
                                    // files the diff names instead.
                                    if matches!(check_first_cmd, Some(CheckFirstCmd::Diff(_)))
                                        && prev_run_type == RunType::Fix
                                        && step.applies_check_diff()
                                    {
                                        let mut applied_files = if created.is_empty() {
                                            job.files.clone()
                                        } else {
                                            patch_job_files
                                        };
                                        applied_files.extend(created.iter().cloned());
                                        let fixer_files = job.files.clone();
                                        let newly_created: Vec<_> = created.iter().filter(|path| !original_job_files.contains(path)).cloned().collect();
                                        let under_read_locks = job.diffs_under_read_locks();
                                        // Stomp steps intentionally bypass file locks, so
                                        // there are no locks to upgrade or release here.
                                        if !step.stomp && (under_read_locks || !newly_created.is_empty()) {
                                            // Take every path needed by the patch in one call.
                                            // A write-effect check already holds its original
                                            // files, but must release them before waiting for a
                                            // newly created destination's lock.
                                            let mut named = if under_read_locks {
                                                applied_files.clone()
                                            } else {
                                                original_job_files.clone()
                                            };
                                            // The patch may depend on inputs it does not name.
                                            named.extend(original_job_files.iter().cloned());
                                            if !created.is_empty() {
                                                named.extend(created.iter().cloned());
                                            }
                                            let named: Vec<_> = named.into_iter().collect::<IndexSet<_>>().into_iter().collect();
                                            let locks = &ctx.hook_ctx.file_locks;
                                            let before = locks.write_counts(&named);
                                            job.files = named.clone();
                                            job.relock_for_write(&ctx).await?;
                                            let after = locks.write_counts(&named);
                                            let original_locked: HashSet<_> = original_job_files.iter().collect();
                                            let files_written_meanwhile = named.iter().zip(before.iter().zip(&after)).any(|(path, (&before, &after))| {
                                                // Releasing our own write locks increments their
                                                // counts once; an additional increment means
                                                // another writer ran while we waited.
                                                let own_release = u64::from(!under_read_locks && original_locked.contains(path));
                                                after != before.saturating_add(own_release)
                                            });
                                            let existing_creations: Vec<_> = newly_created.iter()
                                                .filter(|path| path.symlink_metadata().is_ok() && !retried_existing_creations.contains(*path))
                                                .cloned().collect();
                                            let retry_creation = !existing_creations.is_empty()
                                                && retried_existing_creations.len() < MAX_PATCH_RETRIES;
                                            if (under_read_locks && names_other_files) || files_written_meanwhile || retry_creation {
                                                if patch_retries == MAX_PATCH_RETRIES {
                                                    debug!("{step}: patch did not settle after {MAX_PATCH_RETRIES} retries, falling back to fixer");
                                                    job.files = fixer_files;
                                                    break 'check_first;
                                                }
                                                patch_retries += 1;
                                                retried_existing_creations.extend(existing_creations);
                                                debug!("{step}: files written meanwhile, diffing again");
                                                // Diff the job's files again, not just the ones the
                                                // patch named: a tool may derive its patch from all
                                                // of them, as `go mod tidy -diff` does for go.sum.
                                                job.files = original_job_files.clone();
                                                job.relock_for_write(&ctx).await?;
                                                continue 'check_first;
                                            }
                                        }
                                        // Apply where the check_diff command ran.
                                        let dir = step.render_dir(&job.tctx(&ctx.hook_ctx.tctx))?;
                                        let applied = {
                                            // Exclusive access makes the patch wait for every
                                            // running command and holds back every command that
                                            // would start meanwhile. A patch confined to files
                                            // this job holds write locks on changes nothing
                                            // another command or staging can reach, exactly as a
                                            // fixer writing them, so it keeps shared access. A
                                            // stomp step holds no file locks, and a path that
                                            // names a job file from the root can name another
                                            // file in the step's `dir`, where the patch applies.
                                            // The files were matched in `diff_dir`; a `dir`
                                            // template can render differently for the files
                                            // the job was narrowed to.
                                            let confined = !names_other_files
                                                && !applies_outside_job
                                                && diff_dir == dir
                                                && newly_created.is_empty()
                                                && job.holds_write_locks();
                                            let _diff_guard = if confined {
                                                None
                                            } else {
                                                Some(job.lock_diff(&ctx).await?)
                                            };
                                            // The job's own files are watched while
                                            // it holds their locks; watch the others
                                            // the patch changes.
                                            let _watch = ctx
                                                .hook_ctx
                                                .passed_checks
                                                .watch(&step.name, &other_files);
                                            step.apply_diff_output(stdout, dir.as_deref())
                                        };
                                        match applied {
                                            Ok(true) => {
                                                if step.check_after_diff {
                                                    debug!(
                                                        "{step}: diff applied successfully, rerunning check on original files"
                                                    );
                                                    job.files = original_job_files.clone();
                                                    job.run_type = RunType::Check;
                                                    job.check_first = false;
                                                    job.rechecking_after_diff = true;
                                                    step.run(&ctx, &mut job).await?;
                                                } else {
                                                    debug!(
                                                        "{step}: diff applied successfully, skipping fixer"
                                                    );
                                                }
                                                ctx.hook_ctx.inc_completed_jobs(1);
                                                ran_fix.store(true, Ordering::Relaxed);
                                                return Ok(applied_files);
                                            }
                                            Ok(false) => {
                                                // Diff application failed - fall through to run fixer
                                                debug!("{step}: diff application failed, falling back to fixer");
                                            }
                                            // Applying failed and the files couldn't all be
                                            // put back, so the fixer would start from damaged
                                            // files: stop instead.
                                            Err(err) => return Err(err),
                                        }
                                        // Lock acquisition may temporarily widen `job.files`.
                                        // The fixer receives only the files selected by the check.
                                        job.files = fixer_files;
                                    }
                                }
                                // For regular check commands that fail: fall through to run fixer
                                debug!("{step}: failed check step first: {e}");
                            }
                        }
                        break;
                    }
                    job.run_type = prev_run_type;
                    job.check_first = false;
                }
                // The initial auto-batching pass sizes the file-listing
                // command. Reapply it after narrowing so a larger focused
                // check command receives the same ARG_MAX protection.
                let jobs = if focused_check_failed {
                    let batch_error_job = job.clone();
                    match step.auto_batch_jobs(vec![job], &ctx.hook_ctx.tctx) {
                        Ok(jobs) => jobs,
                        Err(err) => {
                            if let Some((stdout, stderr, combined)) = &focused_check_output {
                                step.save_output_summary(
                                    &ctx,
                                    &batch_error_job,
                                    stdout,
                                    stderr,
                                    combined,
                                    true,
                                );
                            }
                            return Err(err);
                        }
                    }
                } else {
                    vec![job]
                };

                let mut files_to_return = IndexSet::new();
                let mut last_job = None;
                for (index, mut job) in jobs.into_iter().enumerate() {
                    // Focused batches run sequentially. Register each
                    // additional batch only when it is about to run so a
                    // failure cannot leave later, unrun batches in progress
                    // totals.
                    if index > 0 {
                        ctx.increment_job_count(1);
                        ctx.hook_ctx.inc_total_jobs(1);
                    }
                    let result = step.run(&ctx, &mut job).await;
                    if let Err(err) = &result {
                        if focused_check_failed
                            && let Some((stdout, stderr, combined)) = &focused_check_output
                        {
                            step.save_output_summary(
                                &ctx, &job, stdout, stderr, combined, true,
                            );
                        }
                        job.status_error(&ctx, err).await?;
                    }
                    ctx.hook_ctx.inc_completed_jobs(1);
                    if !matches!(job.status, StepJobStatus::Pending) {
                        files_to_return.extend(job.files.clone());
                        if !step.skipped_for_deleted_files(&job) {
                            ran_fix.store(true, Ordering::Relaxed);
                        }
                    }
                    result?;
                    last_job = Some(job);
                }

                // The file-listing check is authoritative. If every focused
                // diagnostic command completed successfully, keep the overall
                // step failed and preserve the original output. Cancellation
                // returns Ok without executing a command and must not be
                // reported as a contradictory success.
                if focused_check_failed && !ctx.hook_ctx.failed.is_cancelled() {
                    if let Some((stdout, stderr, combined)) = &focused_check_output
                        && let Some(job) = &last_job
                    {
                        step.save_output_summary(&ctx, job, stdout, stderr, combined, true);
                    }
                    let err = Error::FocusedCheckMismatch {
                        step: step.to_string(),
                    };
                    if let Some(job) = &mut last_job {
                        job.status_errored(&ctx, format!("{err}")).await?;
                    }
                    return Err(err.into());
                }
                Ok(files_to_return.into_iter().collect())
            });
        }
        // Every job is awaited, even after one fails, so a job that already
        // ran its check still records its diagnostics. See `join_jobs`.
        let failure_allowed = |err: &jdx_err::Report| {
            crate::error::is_command_failure(err)
                && self
                    .failure_is_allowed(&ctx.hook_ctx.expr_ctx())
                    .unwrap_or(false)
        };
        let joined = join_jobs(
            set,
            &ctx.hook_ctx.failed,
            CANCELLED_JOBS_GRACE,
            failure_allowed,
            |err| {
                // A cancelled job does not decide the step's outcome: a
                // sibling's real failure may still arrive and must win. The
                // step is settled below once every job has finished.
                if !crate::step_group::is_cancelled_run_error(&ctx.hook_ctx, err) {
                    ctx.status_error(err);
                }
                // A user's Ctrl-C already cancelled everything; it is not a step
                // failure to abort the siblings for.
                (fail_fast
                    && !failure_allowed(err)
                    && !crate::step_group::cancelled_by_user(&ctx.hook_ctx))
                .then(|| crate::step_group::abort_running_steps(&ctx.hook_ctx))
            },
        )
        .await;
        // The token, not the jobs' results, decides a user's Ctrl-C: see
        // `settle_joined_jobs`.
        let job_files =
            match crate::step_group::settle_joined_jobs(&ctx.hook_ctx, joined, failure_allowed) {
                Ok(Some(files)) => files,
                Ok(None) => {
                    // A fail-fast abort: the failing step reports the error.
                    ctx.status_aborted();
                    return Ok(());
                }
                Err(err) => {
                    if crate::error::is_cancellation(&err) {
                        ctx.status_aborted();
                    }
                    return Err(err);
                }
            };
        let actual_job_files: IndexSet<PathBuf> = job_files.into_iter().flatten().collect();
        // Skip staging if no job ran its fix (e.g., all jobs skipped by condition).
        // Without job files there is only something to stage if explicit `stage`
        // patterns name it; the default stages the job's own files.
        let stages_patterns = self
            .stage
            .as_ref()
            .is_some_and(|stage| *stage != *DEFAULT_STAGE);
        let staging_needed =
            !actual_job_files.is_empty() || (stages_patterns && ran_fix.load(Ordering::Relaxed));
        if non_skip_jobs > 0 && staging_needed && matches!(ctx.hook_ctx.run_type, RunType::Fix) {
            self.stage_files(&ctx, &all_job_files, &actual_job_files)
                .await?;
        }
        if non_skip_jobs > 0 {
            ctx.status_finished();
            ctx.depends.mark_done(&self.name)?;
        }
        Ok(())
    }

    /// Run `jobs`, checks of this step that went stale, again under `ctx`, a
    /// context of their own. See [`recheck_stale_checks`].
    async fn recheck_jobs(
        self: Arc<Self>,
        ctx: Arc<StepContext>,
        jobs: Vec<crate::step_job::StepJob>,
        fail_fast: bool,
    ) -> Result<()> {
        ctx.set_jobs_total(jobs.len());
        ctx.hook_ctx.inc_total_jobs(jobs.len());
        let mut set = tokio::task::JoinSet::new();
        for mut job in jobs {
            let ctx = ctx.clone();
            let step = self.clone();
            set.spawn(async move {
                let result = step.run(&ctx, &mut job).await;
                if let Err(err) = &result {
                    job.status_error(&ctx, err).await?;
                }
                ctx.hook_ctx.inc_completed_jobs(1);
                result
            });
        }
        let failure_allowed = |err: &jdx_err::Report| {
            crate::error::is_command_failure(err)
                && self
                    .failure_is_allowed(&ctx.hook_ctx.expr_ctx())
                    .unwrap_or(false)
        };
        let joined = join_jobs(
            set,
            &ctx.hook_ctx.failed,
            CANCELLED_JOBS_GRACE,
            failure_allowed,
            |err| {
                if !crate::step_group::is_cancelled_run_error(&ctx.hook_ctx, err) {
                    ctx.status_error(err);
                }
                (fail_fast
                    && !failure_allowed(err)
                    && !crate::step_group::cancelled_by_user(&ctx.hook_ctx))
                .then(|| crate::step_group::abort_running_steps(&ctx.hook_ctx))
            },
        )
        .await;
        match crate::step_group::settle_joined_jobs(&ctx.hook_ctx, joined, failure_allowed) {
            Ok(Some(_)) => {
                ctx.status_finished();
                Ok(())
            }
            Ok(None) => {
                ctx.status_aborted();
                Ok(())
            }
            Err(err) => {
                if crate::error::is_cancellation(&err) {
                    ctx.status_aborted();
                }
                Err(err)
            }
        }
    }

    /// Wait for dependent steps to complete before running this step.
    ///
    /// Releases the semaphore while waiting so other steps can run.
    async fn wait_for_depends(
        &self,
        ctx: &StepContext,
        mut semaphore: Option<OwnedSemaphorePermit>,
    ) -> Result<OwnedSemaphorePermit> {
        for dep in &self.depends {
            if !ctx.depends.is_done(dep) {
                debug!("{self}: waiting for {dep}");
                semaphore.take(); // release semaphore for another step
            }
            if let Err(err) = wait_for_step(ctx, dep).await {
                debug!("{self}: cancelled while waiting for {dep}");
                // Never started: report it as aborted, not as a failed step.
                ctx.status_aborted();
                return Err(err);
            }
        }
        match semaphore {
            Some(semaphore) => Ok(semaphore),
            None => Ok(ctx.hook_ctx.semaphore().await),
        }
    }

    /// Stage modified files after running fix commands.
    ///
    /// This handles the complex logic of determining which files to stage:
    /// - Respects the `stage` configuration patterns
    /// - Scopes staging to files actually processed by this step
    /// - Handles `<JOB_FILES>` special value
    /// - Shares one `git add` with steps that are staging at the same time
    async fn stage_files(
        &self,
        ctx: &StepContext,
        all_job_files: &IndexSet<PathBuf>,
        actual_job_files: &IndexSet<PathBuf>,
    ) -> Result<()> {
        // Build stage pathspecs; if `dir` is set, stage entries are relative to it.
        // Compute "root" variants for patterns that start with "**/" BEFORE prefixing with `dir`.
        // A step-level stage setting filters paths; it never enables staging.
        // When staging is enabled, explicit patterns win and fixers otherwise
        // default to the files processed by this job.
        let effective_stage: Option<&Vec<String>> = if !ctx.hook_ctx.should_stage {
            None
        } else if self.stage.is_some() {
            self.stage.as_ref()
        } else if self.fix.is_some() || self.check_diff.is_some() {
            Some(&DEFAULT_STAGE)
        } else {
            None
        };

        // Special case: if stage is exactly "<JOB_FILES>", use actual_job_files directly
        let stage_only_job_files = effective_stage
            .map(|v| v.len() == 1 && v[0] == "<JOB_FILES>")
            .unwrap_or(false);

        let rendered_patterns: Vec<String> = if stage_only_job_files {
            // Don't render the template, we'll use actual_job_files directly
            vec![]
        } else {
            effective_stage
                .unwrap_or(&vec![])
                .iter()
                .map(|s| tera::render(s, &ctx.hook_ctx.tctx))
                .collect::<Result<Vec<_>>>()?
        };

        // One root per directory the step's jobs ran in: a templated `dir` needs
        // a pattern per workspace, or `generated/**` would resolve at the repo
        // root and both miss the per-workspace files and match unrelated ones.
        let stage_roots = self.resolved_dirs(&ctx.hook_ctx.tctx, all_job_files)?;
        if !rendered_patterns.is_empty() && self.dir.is_some() && stage_roots.is_empty() {
            warn!(
                "{self}: `stage` patterns are relative to the repo root: `dir` is templated and no workspace matched, so hk cannot scope them"
            );
        }

        let mut stage_globs: Vec<String> = Vec::new();
        for pat in rendered_patterns {
            // Always include the base pattern (under each dir if present)
            push_stage_globs(&mut stage_globs, &stage_roots, &pat);

            // If the original (un-prefixed) pattern starts with "**/", also include a root-level variant
            // without that prefix. When `dir` is set, make the root variant relative to `dir`.
            if let Some(rest) = pat.strip_prefix("**/")
                && !rest.is_empty()
            {
                push_stage_globs(&mut stage_globs, &stage_roots, rest);
            }
        }
        // Guard against empty pathspecs (e.g., when pattern is exactly "**/")
        stage_globs.retain(|g| !g.is_empty());
        // Ignore directory-only patterns (ending with '/'); staging should target files
        stage_globs.retain(|g| !g.ends_with('/'));
        trace!("{}: stage globs: {:?}", self, stage_globs);
        let stage_pathspecs: Vec<OsString> =
            stage_globs.iter().cloned().map(OsString::from).collect();
        if !stage_pathspecs.is_empty() || stage_only_job_files {
            // Other steps may still be fixing files that `status` hashes and `add`
            // reads. Hold read locks on everything the status query can inspect
            // until the add finishes, so git never reads a partially written file
            // (both libgit2 and the git CLI fail when a file changes mid-read).
            // Take the file locks before the git mutex so neither waits on the other.
            // The status query inspects only the files it is asked about, so
            // staging does not wait for steps that write other files.
            let status_files = if stage_only_job_files {
                actual_job_files.iter().cloned().collect_vec()
            } else {
                glob::get_matches(&stage_globs, &ctx.hook_ctx.files())?
            };
            // `git add` writes the index, which re-hashes racily clean entries
            // anywhere in the repository (see `Git::racily_clean_paths`), so it
            // also needs read locks on those. Take every lock in one call, since
            // waiting for file locks while holding others could deadlock, then
            // check under the git mutex that no entry became racy meanwhile.
            // Nothing else writes the index while the mutex is held.
            let mut lock_files: BTreeSet<PathBuf> = status_files.iter().cloned().collect();
            if ctx.hook_ctx.should_stage {
                let git = ctx.hook_ctx.git.lock().await;
                lock_files.extend(racy_hook_files(ctx, &git, &lock_files));
            }
            let (_flocks, _diff_guard, git) = loop {
                let lock_vec = lock_files.iter().cloned().collect_vec();
                let flocks = ctx.hook_ctx.file_locks.read_locks(&lock_vec).await;
                // Patches can write outside their job's declared inputs. Keep
                // shared access through status and the coalesced staging queue.
                // Drop all guards before retrying with additional file locks.
                let diff_guard = ctx.hook_ctx.diff_lock.read().await;
                let git = ctx.hook_ctx.git.lock().await;
                if !ctx.hook_ctx.should_stage {
                    break (flocks, diff_guard, git);
                }
                let racy = racy_hook_files(ctx, &git, &lock_files);
                if racy.is_empty() {
                    break (flocks, diff_guard, git);
                }
                trace!("{self}: more racily clean files to lock: {racy:?}");
                lock_files.extend(racy);
            };
            let status = if stage_only_job_files {
                // Only this job's files can be staged, so only they need a status
                git.status_of_paths(&status_files)?
            } else {
                git.status_of_pathspec(&stage_pathspecs)?
            };

            // Build a scoped candidate set:
            //  - Include files that this step actually operated on (union of job files)
            //  - Include explicit, non-glob stage paths (to allow generators)
            //  - Include files from status that match the stage globs (untracked/unstaged)
            //    since status was filtered by stage_pathspecs
            let is_globlike = |s: &str| s.contains('*') || s.contains('?') || s.contains('[');
            let mut candidates: IndexSet<PathBuf> = if stage_only_job_files {
                // When stage=<JOB_FILES>, use the actual files processed (after check_list_files filtering)
                trace!(
                    "{}: using actual_job_files for stage candidates: {:?}",
                    self, actual_job_files
                );
                actual_job_files.clone()
            } else {
                // Default behavior: start with all files matched by glob
                all_job_files.clone()
            };

            if !stage_only_job_files {
                for pat in &stage_globs {
                    if !is_globlike(pat) {
                        let p = PathBuf::from(pat);
                        if p.exists() {
                            candidates.insert(p);
                        }
                    }
                }

                // status was filtered by stage_pathspecs, so these files already match the globs
                for p in status.untracked_files.iter() {
                    candidates.insert(p.clone());
                }
                for p in status.unstaged_files.iter() {
                    candidates.insert(p.clone());
                }
            }
            // else: when stage=<JOB_FILES>, candidates only contains actual_job_files

            let candidate_vec = candidates.into_iter().collect_vec();
            let matched_candidates = if stage_only_job_files {
                // For <JOB_FILES>, all candidates are already the files we want
                candidate_vec
            } else {
                glob::get_matches(&stage_globs, &candidate_vec)?
            };

            // Now keep only those that are actually unstaged or untracked.
            // When using the default stage=<JOB_FILES>, exclude files that were already
            // untracked before the hook started — only stage untracked files that were
            // newly created by a fixer. Explicit stage globs opt into staging all
            // matching untracked files.
            let unstaged_set: IndexSet<PathBuf> = status.unstaged_files.iter().cloned().collect();
            let untracked_set: IndexSet<PathBuf> = status.untracked_files.iter().cloned().collect();
            let mut filtered = matched_candidates
                .into_iter()
                .filter(|p| {
                    if untracked_set.contains(p) {
                        if stage_only_job_files {
                            // Only stage untracked files that are newly created (not pre-existing)
                            !ctx.hook_ctx.initial_untracked.contains(p)
                        } else {
                            true
                        }
                    } else {
                        unstaged_set.contains(p)
                    }
                })
                .collect_vec();

            trace!(
                "{}: files to stage after filtering/scoping: {:?}",
                self, filtered
            );
            // Only stage matched files when staging is enabled for this hook.
            // Unintended staging caused by stash/apply is handled separately in git.pop_stash().
            if ctx.hook_ctx.should_stage && !filtered.is_empty() {
                // Share one `git add` with the steps staging at the same time.
                // Files one of them already queued are left out of `filtered`:
                // had its `git add` run first, this status would not list them.
                // Every step with queued files keeps its read locks until the
                // queue is staged, and nothing writes the index until then, so
                // the racily clean entries each step checked above are
                // unchanged and locked.
                let hook_ctx = &ctx.hook_ctx;
                hook_ctx
                    .stage_queue
                    .stage(&hook_ctx.git, git, &mut filtered, |git, paths| {
                        git.add(paths)?;
                        hook_ctx.add_files(paths, &[]);
                        Ok(())
                    })
                    .await?;
            }
            if !filtered.is_empty() {
                // Snapshot pre-staging untracked set for classification
                let pre_untracked: BTreeSet<PathBuf> = status.untracked_files.clone();
                // Classify staged files using pre-staging untracked snapshot
                let filtered_set: BTreeSet<PathBuf> = filtered.iter().cloned().collect();
                let created_paths: BTreeSet<PathBuf> =
                    filtered_set.intersection(&pre_untracked).cloned().collect();
                let added_paths: BTreeSet<PathBuf> =
                    filtered_set.difference(&created_paths).cloned().collect();
                let added_paths: Vec<PathBuf> = added_paths.iter().cloned().collect();
                let created_paths: Vec<PathBuf> = created_paths.iter().cloned().collect();
                ctx.add_files(&added_paths, &created_paths);
            }
        }
        Ok(())
    }
}

/// Hook files that an index write may read and that are not in `locked`.
/// If the index can't be read, every hook file counts.
fn racy_hook_files(ctx: &StepContext, git: &Git, locked: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    let hook_files = ctx.hook_ctx.files();
    let racy = match git.racily_clean_paths() {
        Ok(racy) => racy,
        Err(err) => {
            debug!("failed to find racily clean index entries, locking all files: {err:?}");
            return hook_files
                .into_iter()
                .filter(|p| !locked.contains(p))
                .collect();
        }
    };
    let hook_files: HashSet<PathBuf> = hook_files.into_iter().collect();
    racy.into_iter()
        .filter(|p| hook_files.contains(p) && !locked.contains(p))
        .collect()
}

/// Push `pat` once per stage root, or bare when there are none (the repo root).
fn push_stage_globs(globs: &mut Vec<String>, roots: &[String], pat: &str) {
    if roots.is_empty() {
        globs.push(pat.to_string());
        return;
    }
    for root in roots {
        let root = root.trim_end_matches('/');
        if root.is_empty() || root == "." {
            globs.push(pat.to_string());
        } else {
            globs.push(format!("{root}/{pat}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const GRACE: Duration = Duration::from_secs(10);

    /// A job that records something after a delay, standing in for a job whose
    /// command has finished but which has not yet recorded its diagnostics.
    fn recorder(
        set: &mut tokio::task::JoinSet<Result<()>>,
        recorded: &Arc<Mutex<Vec<&'static str>>>,
        name: &'static str,
        delay: Duration,
    ) {
        let recorded = recorded.clone();
        set.spawn(async move {
            tokio::time::sleep(delay).await;
            recorded.lock().unwrap().push(name);
            Ok(())
        });
    }

    #[tokio::test]
    async fn join_jobs_prefers_a_real_failure_over_a_cancelled_job_in_both_orders() {
        for cancelled_first in [true, false] {
            let cancel = CancellationToken::new();
            cancel.cancel();
            let cancelled =
                || jdx_err::Report::new(ensembler::Error::Cancelled).wrap_err("sleep 60");
            let mut set = tokio::task::JoinSet::<Result<()>>::new();
            let delay = |first: bool| Duration::from_millis(if first { 0 } else { 100 });
            set.spawn(async move {
                tokio::time::sleep(delay(cancelled_first)).await;
                Err(cancelled())
            });
            set.spawn(async move {
                tokio::time::sleep(delay(!cancelled_first)).await;
                Err(jdx_err::err!("tool exited 1"))
            });
            let result = join_jobs(
                set,
                &cancel,
                GRACE,
                |_| false,
                |_| None::<std::future::Ready<()>>,
            )
            .await;
            assert_eq!(result.unwrap_err().to_string(), "tool exited 1");
        }
    }

    /// Polls `fut`, and sends on `release` once `delay` has passed since its
    /// first poll, right after a poll of `fut`. A timer `fut` set on that first
    /// poll that ends sooner has then fired, and `fut` has acted on it, before
    /// the release, however late this task runs. `armed` gets the release time.
    async fn release_after<F: Future>(
        fut: F,
        delay: Duration,
        release: std::sync::mpsc::Sender<()>,
        armed: impl FnOnce(tokio::time::Instant),
    ) -> F::Output {
        let mut fut = std::pin::pin!(fut);
        let mut timer: Option<std::pin::Pin<Box<tokio::time::Sleep>>> = None;
        let (mut release, mut armed) = (Some(release), Some(armed));
        std::future::poll_fn(|cx| {
            // Timers fire in deadline order, so checking this one before
            // polling `fut` means `fut` sees any earlier one as fired.
            let due = timer
                .as_mut()
                .is_some_and(|t| t.as_mut().poll(cx).is_ready());
            let out = fut.as_mut().poll(cx);
            if timer.is_none() {
                let at = tokio::time::Instant::now() + delay;
                let mut t = Box::pin(tokio::time::sleep_until(at));
                let _ = t.as_mut().poll(cx);
                timer = Some(t);
                (armed.take().unwrap())(at);
            }
            if due && let Some(release) = release.take() {
                let _ = release.send(());
            }
            out
        })
        .await
    }

    // A task blocked in a synchronous call, as one starting a process is, is
    // waited for rather than left running when hk exits.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn drain_jobs_waits_for_a_task_blocked_in_a_synchronous_call() {
        let grace = Duration::from_millis(50);
        let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mut set = tokio::task::JoinSet::<()>::new();
        let flag = finished.clone();
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
        set.spawn(async move {
            let _ = started_tx.send(());
            if release_rx.recv().is_ok() {
                flag.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        });
        // Abort only once the task is in its call; aborted before it first
        // runs, it would never run at all.
        started_rx.await.unwrap();
        // Release the task only after the drain has aborted it.
        release_after(drain_jobs(&mut set, grace), grace * 2, release_tx, |_| ()).await;
        assert!(finished.load(std::sync::atomic::Ordering::SeqCst));
        assert!(set.is_empty());
    }

    // A step task joins its jobs with `join_jobs`. Draining step tasks with
    // twice that grace lets `join_jobs` abort and wait for a job still in a
    // synchronous call when its grace ends, instead of the step task being
    // aborted at that moment and dropping the job without waiting for it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn drain_jobs_lets_a_step_task_wait_for_its_blocked_job() {
        let grace = Duration::from_millis(500);
        let cancel = CancellationToken::new();
        let finished = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
        let (armed_tx, armed_rx) = tokio::sync::oneshot::channel();
        let (joined_tx, joined_rx) = std::sync::mpsc::channel::<()>();
        let mut steps = tokio::task::JoinSet::<()>::new();
        let (flag, step_cancel) = (finished.clone(), cancel.clone());
        steps.spawn(async move {
            let mut jobs = tokio::task::JoinSet::<Result<()>>::new();
            jobs.spawn(async move {
                let _ = started_tx.send(());
                // Blocks in a synchronous call until it is released.
                if release_rx.recv().is_ok() {
                    flag.store(true, std::sync::atomic::Ordering::SeqCst);
                }
                Ok(())
            });
            // Join only once the run is cancelled, which the test does once the
            // job is in its call, so `join_jobs` starts its grace on its first
            // poll. (Waiting for the job here could leave this task stuck on
            // the worker the job blocks.)
            step_cancel.cancelled().await;
            let join = join_jobs(
                jobs,
                &step_cancel,
                grace,
                |_| false,
                |_| None::<std::future::Ready<()>>,
            );
            // Release the job only after `join_jobs` has aborted it.
            release_after(join, grace + grace / 10, release_tx, |at| {
                let _ = armed_tx.send(at);
            })
            .await
            .ok();
            let _ = joined_tx.send(());
        });
        started_rx.await.unwrap();
        cancel.cancel();
        // The drain starts after the release time is set, so its deadline is
        // 450ms later. Once the release time has passed, wait for the step task
        // to join its job before polling the drain again, so a stall between
        // polls cannot let the drain see its deadline first. Only a stall of
        // this thread inside one poll of the drain longer than those 450ms can.
        let release_at = armed_rx.await.unwrap();
        {
            let mut drain = std::pin::pin!(drain_jobs(&mut steps, grace * 2));
            let mut joined = false;
            std::future::poll_fn(|cx| {
                if !joined && tokio::time::Instant::now() >= release_at {
                    joined = true;
                    joined_rx
                        .recv_timeout(Duration::from_secs(10))
                        .expect("the step task did not join its job");
                }
                drain.as_mut().poll(cx)
            })
            .await;
        }
        assert!(finished.load(std::sync::atomic::Ordering::SeqCst));
        assert!(steps.is_empty());
    }

    #[tokio::test]
    async fn drain_jobs_aborts_a_task_that_outlives_the_grace_period() {
        let mut set = tokio::task::JoinSet::<()>::new();
        set.spawn(std::future::pending());
        set.spawn(async {});
        drain_jobs(&mut set, Duration::from_millis(50)).await;
        assert!(set.is_empty());
    }

    #[tokio::test]
    async fn join_jobs_waits_for_siblings_after_a_failure() {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        set.spawn(async { Err(jdx_err::err!("first failure")) });
        recorder(&mut set, &recorded, "slow", Duration::from_millis(200));
        let result = join_jobs(
            set,
            &CancellationToken::new(),
            GRACE,
            |_| false,
            |_| None::<std::future::Ready<()>>,
        )
        .await;
        assert_eq!(result.unwrap_err().to_string(), "first failure");
        assert_eq!(*recorded.lock().unwrap(), ["slow"]);
    }

    #[tokio::test]
    async fn join_jobs_cancels_siblings_but_lets_them_finish() {
        let recorded = Arc::new(Mutex::new(Vec::new()));
        let cancel = CancellationToken::new();
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        set.spawn(async { Err(jdx_err::err!("first failure")) });
        {
            // Stops waiting as soon as it is cancelled, then still records.
            let (recorded, cancel) = (recorded.clone(), cancel.clone());
            set.spawn(async move {
                tokio::select! {
                    _ = cancel.cancelled() => {}
                    _ = tokio::time::sleep(Duration::from_secs(60)) => {}
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
                recorded.lock().unwrap().push("cancelled");
                Err(jdx_err::err!("cancelled"))
            });
        }
        let started = tokio::time::Instant::now();
        let result = join_jobs(
            set,
            &CancellationToken::new(),
            GRACE,
            |_| false,
            |_| {
                let cancel = cancel.clone();
                Some(async move { cancel.cancel() })
            },
        )
        .await;
        // The first error wins, the cancelled sibling's own error is dropped,
        // and the sibling was not waited for beyond its cancellation.
        assert_eq!(result.unwrap_err().to_string(), "first failure");
        assert_eq!(*recorded.lock().unwrap(), ["cancelled"]);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[tokio::test]
    async fn join_jobs_aborts_siblings_that_ignore_cancellation() {
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        set.spawn(async { Err(jdx_err::err!("first failure")) });
        set.spawn(async {
            std::future::pending::<()>().await;
            Ok(())
        });
        let result = join_jobs(
            set,
            &CancellationToken::new(),
            Duration::from_millis(50),
            |_| false,
            |_| Some(async {}),
        )
        .await;
        assert_eq!(result.unwrap_err().to_string(), "first failure");
    }

    /// Errors named "allowed*" count as allowed command failures.
    async fn first_error(errors: &[&'static str]) -> String {
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        for (i, name) in errors.iter().enumerate() {
            let name = *name;
            set.spawn(async move {
                tokio::time::sleep(Duration::from_millis(50 * i as u64)).await;
                Err(jdx_err::err!(name))
            });
        }
        join_jobs(
            set,
            &CancellationToken::new(),
            GRACE,
            |e| e.to_string().starts_with("allowed"),
            |_| None::<std::future::Ready<()>>,
        )
        .await
        .unwrap_err()
        .to_string()
    }

    #[tokio::test]
    async fn join_jobs_hard_error_beats_earlier_allowed_failure() {
        assert_eq!(
            first_error(&["allowed one", "hard spawn error"]).await,
            "hard spawn error"
        );
    }

    #[tokio::test]
    async fn join_jobs_allowed_failure_does_not_replace_hard_error() {
        assert_eq!(
            first_error(&["hard spawn error", "allowed one"]).await,
            "hard spawn error"
        );
    }

    #[tokio::test]
    async fn join_jobs_first_of_equal_severity_wins() {
        assert_eq!(first_error(&["hard a", "hard b"]).await, "hard a");
        assert_eq!(first_error(&["allowed a", "allowed b"]).await, "allowed a");
    }

    #[tokio::test]
    async fn join_jobs_cancels_when_hard_error_follows_allowed_failure() {
        let cancel = CancellationToken::new();
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        set.spawn(async { Err(jdx_err::err!("allowed one")) });
        {
            let cancel = cancel.clone();
            set.spawn(async move {
                tokio::time::sleep(Duration::from_millis(50)).await;
                Err(jdx_err::err!("hard spawn error"))
            });
            set.spawn(async move {
                cancel.cancelled().await;
                Ok(())
            });
        }
        let result = join_jobs(
            set,
            &CancellationToken::new(),
            GRACE,
            |e| e.to_string().starts_with("allowed"),
            |e| {
                let cancel = cancel.clone();
                (!e.to_string().starts_with("allowed")).then_some(async move { cancel.cancel() })
            },
        )
        .await;
        assert_eq!(result.unwrap_err().to_string(), "hard spawn error");
    }

    #[tokio::test]
    async fn join_jobs_returns_every_result_when_all_succeed() {
        let mut set = tokio::task::JoinSet::new();
        for n in 0..3 {
            set.spawn(async move { Ok(n) });
        }
        let mut done = join_jobs(
            set,
            &CancellationToken::new(),
            GRACE,
            |_| false,
            |_| None::<std::future::Ready<()>>,
        )
        .await
        .unwrap();
        done.sort();
        assert_eq!(done, [0, 1, 2]);
    }

    #[tokio::test]
    async fn join_jobs_bounds_the_wait_after_user_cancel_without_a_failure() {
        // No job fails; the token is cancelled from outside (Ctrl-C) and one
        // job ignores it. The wait ends within the grace and is not an error.
        let cancel = CancellationToken::new();
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        set.spawn(async { Ok(()) });
        set.spawn(async {
            std::future::pending::<()>().await;
            Ok(())
        });
        {
            let cancel = cancel.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(50)).await;
                cancel.cancel();
            });
        }
        let started = tokio::time::Instant::now();
        let done = join_jobs(
            set,
            &cancel,
            Duration::from_millis(200),
            |_| false,
            |_| None::<std::future::Ready<()>>,
        )
        .await
        .unwrap();
        assert_eq!(done.len(), 1);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[tokio::test]
    async fn join_jobs_bounds_the_wait_after_user_cancel_and_keeps_the_flag_clear() {
        // A user cancellation is not a failure to abort siblings for
        // (`on_failure` returns None), yet a stuck sibling is still aborted
        // within the grace and the first error is returned unchanged.
        let cancel = CancellationToken::new();
        let on_failure_called = std::sync::atomic::AtomicBool::new(false);
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        {
            let cancel = cancel.clone();
            set.spawn(async move {
                cancel.cancel();
                Err(jdx_err::err!("cancelled by user"))
            });
        }
        set.spawn(async {
            std::future::pending::<()>().await;
            Ok(())
        });
        let started = tokio::time::Instant::now();
        let result = join_jobs(
            set,
            &cancel,
            Duration::from_millis(200),
            |_| false,
            |_| {
                on_failure_called.store(true, std::sync::atomic::Ordering::SeqCst);
                None::<std::future::Ready<()>>
            },
        )
        .await;
        assert_eq!(result.unwrap_err().to_string(), "cancelled by user");
        assert!(started.elapsed() < Duration::from_secs(5));
        // The callback that would mark `fail_fast_aborted` ran but returned no
        // cancellation, so the flag it guards stays clear.
        assert!(on_failure_called.load(std::sync::atomic::Ordering::SeqCst));
    }

    #[tokio::test]
    async fn user_cancel_with_every_job_ok_is_still_a_cancelled_step() {
        // Row 1: no job started a command (all returned Ok, one was aborted by
        // the grace period). join_jobs reports no error; the token decides (see `step_group::settle_joined_jobs`).
        let cancel = CancellationToken::new();
        let mut set = tokio::task::JoinSet::<Result<()>>::new();
        set.spawn(async { Ok(()) });
        set.spawn(async {
            std::future::pending::<()>().await;
            Ok(())
        });
        cancel.cancel();
        let done = join_jobs(
            set,
            &cancel,
            Duration::from_millis(50),
            |_| false,
            |_| None::<std::future::Ready<()>>,
        )
        .await
        .unwrap();
        assert_eq!(done.len(), 1);
    }

    #[tokio::test]
    async fn dependency_wait_ends_on_cancel_even_if_the_dependency_never_finishes() {
        let depends = StepDepends::new(&["dep"]);
        let cancel = CancellationToken::new();
        {
            let cancel = cancel.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(50)).await;
                cancel.cancel();
            });
        }
        let started = tokio::time::Instant::now();
        let err = wait_for_dependency(&depends, "dep", &cancel)
            .await
            .unwrap_err();
        assert!(crate::error::is_cancellation(&err));
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[tokio::test]
    async fn dependency_wait_does_not_start_a_step_after_cancel() {
        let depends = StepDepends::new(&["dep"]);
        let cancel = CancellationToken::new();
        // The dependency "finished" because it was cancelled.
        cancel.cancel();
        wake_dependents_if_cancelled(&depends, "dep", &cancel);
        assert!(depends.is_done("dep"));
        let err = wait_for_dependency(&depends, "dep", &cancel)
            .await
            .unwrap_err();
        assert!(crate::error::is_cancellation(&err));
    }

    #[tokio::test]
    async fn dependency_wait_passes_when_done_and_not_cancelled() {
        let depends = StepDepends::new(&["dep"]);
        depends.mark_done("dep").unwrap();
        wait_for_dependency(&depends, "dep", &CancellationToken::new())
            .await
            .unwrap();
    }

    #[test]
    fn dependents_are_only_woken_by_cancellation_not_by_failure() {
        // A failure that is not a cancellation must not let dependents start.
        let depends = StepDepends::new(&["dep"]);
        let cancel = CancellationToken::new();
        wake_dependents_if_cancelled(&depends, "dep", &cancel);
        assert!(!depends.is_done("dep"));
        cancel.cancel();
        wake_dependents_if_cancelled(&depends, "dep", &cancel);
        assert!(depends.is_done("dep"));
    }
}
