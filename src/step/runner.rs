//! Single step job execution.
//!
//! This module contains the `run` method that executes a single job.
//! It handles:
//!
//! - Condition evaluation
//! - Profile checking
//! - Template rendering
//! - Command building and execution
//! - Output capture
//! - Error handling and progress updates

use crate::hook::SkipReason;
use crate::step_context::StepContext;
use crate::step_job::{StepJob, StepJobStatus};
use crate::timings::StepTimingGuard;
use crate::{Result, env, tera};
use clx::progress::ProgressStatus;
use ensembler::CmdLineRunner;
use itertools::Itertools;
use jdx_err::WrapErr;
use std::ffi::OsString;
use std::path::PathBuf;

use super::command::argv_runner;
use super::expr_env::eval_condition;
use super::shell::{ShellType, split_shell};
use super::types::{
    CacheScope, CheckFirstCmd, Command, CommandEffect, CommandPrefix, DiagnosticFormat, Pattern,
    RenderedCommand, RunType, Step,
};
use crate::error::Error;

/// Cap on the per-job progress message in printable characters. The
/// rendered run command can be a multi-line shell script or contain
/// inline-generated args; text mode prints every prop update verbatim,
/// so an unbounded message floods CI logs. 2048 is generous for any
/// realistic diagnostic and bounds the pathological case.
const MAX_PROGRESS_MESSAGE_CHARS: usize = 2048;

/// Truncate a progress message to `max_chars` printable characters with
/// a trailing `…`. ANSI-aware via `console::truncate_str` so escape
/// sequences don't get split mid-cluster or counted toward the budget.
/// Returns the input unchanged if it fits.
/// Set by `hk check --check-diff-only`: check runs run each step's
/// `check_diff` and skip steps without one, so the patches they print can be
/// read from the structured result. `hk lsp` uses it to format a file
/// without writing it.
static CHECK_DIFF_ONLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn set_check_diff_only() {
    CHECK_DIFF_ONLY.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn check_diff_only() -> bool {
    CHECK_DIFF_ONLY.load(std::sync::atomic::Ordering::Relaxed)
}

fn truncate_progress_message(s: &str, max_chars: usize) -> String {
    if console::measure_text_width(s) <= max_chars {
        return s.to_string();
    }
    console::truncate_str(s, max_chars, "…").into_owned()
}

/// Exit status POSIX shells use when the command to run is not found.
const COMMAND_NOT_FOUND_EXIT_CODE: i32 = 127;

/// The tool an `hk util` wrapper runs: the program after its `--`.
fn wrapped_program(argv: &[String]) -> Option<&str> {
    match argv {
        [hk, util, rest @ ..] if hk == "hk" && util == "util" => {
            let end = rest.iter().position(|arg| arg == "--")?;
            rest.get(end + 1).map(String::as_str)
        }
        _ => None,
    }
}

/// Whether `err` is a command that exited non-zero after printing a whole
/// report in `format`: findings, not a failure to produce them.
fn printed_report(format: DiagnosticFormat, err: &jdx_err::Report) -> bool {
    let reported = |stdout: &str, combined: &str| {
        crate::diagnostics::reports_findings(
            format,
            crate::diagnostics::parsed_text(format, stdout, combined),
        )
    };
    err.chain().any(|err| {
        match (
            err.downcast_ref::<ensembler::Error>(),
            err.downcast_ref::<Error>(),
        ) {
            (Some(ensembler::Error::ScriptFailed(e)), _) => {
                reported(&e.3.stdout, &e.3.combined_output)
            }
            // A check that ran first, before a fixer, fails with this instead.
            (
                _,
                Some(Error::CheckListFailed {
                    stdout, combined, ..
                }),
            ) => reported(stdout, combined),
            _ => false,
        }
    })
}

impl Step {
    pub fn commands_for_jobs<'a>(
        &'a self,
        run_type: RunType,
        jobs: &[StepJob],
    ) -> Vec<(&'static str, &'a Command)> {
        let mut commands = Vec::new();
        for job in jobs.iter().filter(|job| job.skip_reason.is_none()) {
            let first = if job.check_first {
                self.check_first_cmd().map(|command| command.command())
            } else {
                self.run_cmd(run_type)
            };

            // A failed check-first command falls through to the command for the
            // requested run type. Include every possible command in plans and
            // safe-mode preflight even though only one fallback or recheck may
            // be needed at runtime.
            let fallback = job.check_first.then(|| self.run_cmd(run_type)).flatten();
            let recheck =
                (job.check_first && matches!(run_type, RunType::Fix) && self.check_after_diff)
                    .then_some(self.check.as_ref())
                    .flatten();
            for command in [first, fallback, recheck]
                .into_iter()
                .flatten()
                .filter(|command| !command.is_empty())
            {
                let field = self.command_field(command);
                if !commands.iter().any(|(existing, _)| *existing == field) {
                    commands.push((field, command));
                }
            }
        }
        commands
    }

    fn command_field(&self, command: &Command) -> &'static str {
        if self
            .check
            .as_ref()
            .is_some_and(|candidate| std::ptr::eq(candidate, command))
        {
            "check"
        } else if self
            .check_diff
            .as_ref()
            .is_some_and(|candidate| std::ptr::eq(candidate, command))
        {
            "check_diff"
        } else if self
            .check_list_files
            .as_ref()
            .is_some_and(|candidate| std::ptr::eq(candidate, command))
        {
            "check_list_files"
        } else {
            "fix"
        }
    }

    /// Execute a single job.
    ///
    /// This is the core execution function that runs a command for a step.
    /// It handles the full lifecycle from condition checking through command
    /// execution and result handling.
    ///
    /// # Execution Flow
    ///
    /// 1. Check if hook has already failed (abort early)
    /// 2. Evaluate condition expression (if configured)
    /// 3. Check profile requirements
    /// 4. Filter out deleted files
    /// 5. Acquire file locks and a job slot, then start the job
    /// 6. Render command template
    /// 7. Execute command
    /// 8. Handle success/failure
    /// 9. Update progress
    ///
    /// # Arguments
    ///
    /// * `ctx` - The step execution context
    /// * `job` - The job to execute (modified in place)
    ///
    /// # Returns
    ///
    /// `Ok(())` on success, `Err` if the command fails
    pub(crate) async fn run(&self, ctx: &StepContext, job: &mut StepJob) -> Result<()> {
        let owed = self.owed_report(job);
        let result = self.run_command(ctx, job).await;
        // A `check` whose format is one whole document prints it with or without
        // findings. A job that fails without it, whether the tool exited
        // non-zero or never started (a missing `dir`, a template that does not
        // render, a program that is not installed), leaves the step's findings
        // unknown, not absent. A cancelled job says nothing about the tool.
        if let (Some(format), Err(err)) = (owed, &result)
            && !crate::error::is_cancellation(err)
            && !printed_report(format, err)
        {
            ctx.hook_ctx.mark_report_missing(&self.name);
        }
        // A check that failed before its command ran (a missing `dir`, a
        // template that does not render, a cancellation) leaves the step's
        // findings unknown, so the baseline keeps its entries.
        if result.is_err()
            && !job.baseline_judged
            && let Some(baseline) = &ctx.hook_ctx.baseline
            && self.baseline_owed(ctx, job)
        {
            baseline.mark_unknown(&self.name);
        }
        result
    }

    /// Whether the findings baseline judges what `job` prints: the job runs
    /// this step's `check` in a check run.
    fn baseline_owed(&self, ctx: &StepContext, job: &StepJob) -> bool {
        self.baseline_applies()
            && ctx.hook_ctx.run_type == RunType::Check
            && job.run_type == RunType::Check
            && !job.check_first
            && self
                .run_cmd(job.run_type)
                .is_some_and(|command| self.command_field(command) == "check")
    }

    /// The single-document format (see
    /// [`crate::diagnostics::single_document_name`]) whose report `job` must
    /// print: set when the job runs this step's `check`, not its `check_diff`
    /// or `check_list_files`, which print diffs and file lists.
    fn owed_report(&self, job: &StepJob) -> Option<DiagnosticFormat> {
        if !matches!(job.run_type, RunType::Check) {
            return None;
        }
        let format = self
            .diagnostic_format
            .filter(|format| crate::diagnostics::single_document_name(*format).is_some())?;
        let command = if job.check_first {
            self.check_first_cmd().map(|command| command.command())
        } else {
            self.run_cmd(job.run_type)
        }?;
        (self.command_field(command) == "check").then_some(format)
    }

    /// Whether `job`, once started, runs no command because its files were all
    /// deleted while it waited. A step without file filters runs regardless.
    pub(super) fn skipped_for_deleted_files(&self, job: &StepJob) -> bool {
        job.files.is_empty() && self.has_filters()
    }

    async fn run_command(&self, ctx: &StepContext, job: &mut StepJob) -> Result<()> {
        if ctx.hook_ctx.failed.is_cancelled() {
            trace!("{self}: skipping step due to previous failure");
            if let Some(baseline) = &ctx.hook_ctx.baseline
                && self.baseline_owed(ctx, job)
            {
                baseline.mark_unknown(&self.name);
            }
            // Hide the job progress if it was created
            if let Some(progress) = &job.progress {
                progress.set_status(ProgressStatus::Hide);
            }
            return Ok(());
        }
        if let Some(job_condition) = &self.job_condition {
            let val = eval_condition(job_condition, &ctx.hook_ctx.expr_ctx())?;
            debug!("{self}: condition: {job_condition} = {val}");
            if val == expr::Value::Bool(false) {
                self.mark_skipped(ctx, &SkipReason::ConditionFalse)?;
                return Ok(());
            }
        }
        // After evaluating the condition, check profiles so condition-false wins over profiles
        if let Some(reason) = self.profile_skip_reason() {
            self.mark_skipped(ctx, &reason)?;
            return Ok(());
        }
        // Checked once every skip has been ruled out (`--skip-step`, profiles,
        // conditions), so a step that does not run never fails for lack of a range.
        if self.requires_ref_range
            && ctx
                .hook_ctx
                .tctx
                .string("from_ref")
                .is_none_or(|from| from.is_empty())
        {
            return Err(jdx_err::err!(
                "{}: needs a ref range (pre-push, --from-ref, or --pr)",
                self.name
            ));
        }
        if self.requires_ref_range && ctx.hook_ctx.ref_ranges.len() > 1 {
            let ranges = ctx
                .hook_ctx
                .ref_ranges
                .iter()
                .map(|(from, to)| format!("{from}..{to}"))
                .join(", ");
            return Err(jdx_err::err!(
                "{}: needs a single ref range, but this push updates several ({ranges}); push the refs one at a time",
                self.name
            ));
        }
        job.progress = Some(job.build_progress(ctx));
        // Every command starts with fresh file locks and shared diff access,
        // including a fallback fixer or the check after applying a diff.
        job.status = StepJobStatus::Pending;
        let semaphore = job.semaphore.take();
        job.status_start(ctx, semaphore).await?;
        // Filter out files that no longer exist (e.g., deleted by parallel tasks)
        // Use symlink_metadata to check if the path exists as a file/symlink (even if broken)
        crate::par::retain(&mut job.files, |f| f.symlink_metadata().is_ok());
        // Skip this job if all files were deleted
        if self.skipped_for_deleted_files(job) {
            debug!("{self}: all files deleted before execution");
            self.mark_skipped(ctx, &SkipReason::NoFilesToProcess)?;
            return Ok(());
        }
        let mut tctx = job.tctx(&ctx.hook_ctx.tctx);
        // `{{globs}}` contains every positive glob/regex pattern. Type-only
        // selectors are represented by the already-filtered `{{files}}` list.
        let patterns = if let Some(selectors) = &self.match_any {
            selectors
                .iter()
                .filter_map(|selector| selector.glob.as_ref())
                .collect::<Vec<_>>()
        } else {
            self.glob.iter().collect()
        };
        let globs = patterns
            .into_iter()
            .flat_map(|pattern| match pattern {
                Pattern::Globs(globs) => globs.clone(),
                Pattern::Regex { pattern, .. } => vec![pattern.clone()],
            })
            .collect::<Vec<_>>();
        tctx.with_globs(&globs);
        let file_msg = |files: &[PathBuf]| {
            format!(
                "{} file{}",
                files.len(),
                if files.len() == 1 { "" } else { "s" }
            )
        };
        let check_first_cmd = if job.check_first {
            self.check_first_cmd()
        } else {
            None
        };
        let run_cmd = if let Some(check_first_cmd) = check_first_cmd {
            Some(check_first_cmd.command())
        } else {
            self.run_cmd(job.run_type)
        };
        let ran_check_list_files = matches!(check_first_cmd, Some(CheckFirstCmd::ListFiles(_)))
            || (check_first_cmd.is_none() && run_cmd == self.check_list_files.as_ref());
        let ran_check_diff = matches!(check_first_cmd, Some(CheckFirstCmd::Diff(_)))
            || (check_first_cmd.is_none() && run_cmd == self.check_diff.as_ref());
        let Some(run_cmd) = run_cmd.filter(|command| !command.is_empty()) else {
            jdx_err::bail!("{self}: no run command");
        };
        // Render twice: once with the full file list for execution, and
        // once with the display context — which truncates `files` /
        // `workspace_files` to `first_file …` when there are multiple
        // files. A 98-file step would otherwise emit ~4KB of paths in the
        // progress message; this keeps the command shape and one
        // concrete example path visible without unbounded expansion.
        let run_for_display = run_cmd
            .render(
                &tctx.for_user(self.shell_type()).for_display(),
                self.prefix.as_ref(),
            )
            .map(|command| command.display_user(self.shell_type()))
            .unwrap_or_else(|_| run_cmd.to_string());
        let rendered_command = run_cmd
            .render(&tctx, self.prefix.as_ref())
            .wrap_err_with(|| format!("{self}: failed to render command template"))?;
        let run = rendered_command.display(self.shell_type());
        let rendered_dir = self
            .render_dir(&tctx)
            .wrap_err_with(|| format!("{self}: failed to render dir template"))?;
        let current_dir = std::env::current_dir()?;
        let worktree_root = current_dir.clone();
        // Where mise would be asked for this job's tools and env vars, when
        // that is somewhere other than the directory hk runs from.
        let mise_dir = self.mise_env_dir(
            &current_dir,
            rendered_dir.as_deref(),
            job.workspace_indicator().map(PathBuf::as_path),
        );
        let command_dir = rendered_dir
            .as_deref()
            .map(PathBuf::from)
            .map(|dir| {
                if dir.is_absolute() {
                    dir
                } else {
                    current_dir.join(dir)
                }
            })
            .unwrap_or(current_dir);
        if let Some(dir) = &rendered_dir {
            if !command_dir.exists() {
                jdx_err::bail!("{self}: working directory does not exist: {dir}");
            }
            if !command_dir.is_dir() {
                jdx_err::bail!("{self}: working directory is not a directory: {dir}");
            }
        }
        let mise_dir = mise_dir.filter(|_| *env::HK_MISE);
        // hk runs from the root of the worktree.
        let cache_repository = if self.cache && self.cache_scope == CacheScope::Repository {
            env::REPO_DIRS.as_ref().and_then(|repo| {
                super::result_cache::Repository::new(&repo.common_dir, &worktree_root)
            })
        } else {
            None
        };
        let mise_env = if let Some(mise_dir) = &mise_dir {
            // Keeps the directory the environment came from with it: the result
            // cache is keyed on where it came from, not where it was asked for.
            let lookup = async {
                if let Some(env) = crate::mise_env::mise_env_for_dir(mise_dir).await {
                    return Some((mise_dir.clone(), env));
                }
                // A workspace whose lookup fails still gets `dir`'s environment.
                if rendered_dir.is_none() || *mise_dir == command_dir {
                    return None;
                }
                let env = crate::mise_env::mise_env_for_dir(&command_dir).await?;
                Some((command_dir.clone(), env))
            };
            // Stop waiting if the run is cancelled (Ctrl-C, fail-fast) so a
            // stalled `mise env` cannot keep this job, and the run, alive.
            tokio::select! {
                env = lookup => env,
                _ = ctx.hook_ctx.failed.cancelled() => {
                    // No command ran, so report the same cancellation a command
                    // killed by the cancel would. Returning Ok here would let
                    // a user's Ctrl-C finish as success.
                    trace!("{self}: cancelled while resolving the mise environment");
                    return Err(jdx_err::Report::new(ensembler::Error::Cancelled).wrap_err(run));
                }
            }
        } else {
            None
        };
        // A step's own `env` replaces the ref range. The replaced value must
        // not stay in the list, which also keys the result cache.
        let mut rendered_env = ["from_ref", "to_ref"]
            .into_iter()
            .map(|var| {
                let key = format!("HK_{}", var.to_uppercase());
                (key, tctx.string(var).unwrap_or_default())
            })
            .filter(|(name, _)| !self.env_sets(name))
            .collect::<Vec<_>>();
        for (key, value) in &self.env {
            rendered_env.push((key.clone(), tera::render(value, &tctx)?));
        }
        let child_env = |name: &str| {
            rendered_env
                .iter()
                .rev()
                .find(|(key, _)| key.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
                .or_else(|| {
                    mise_env.as_ref().and_then(|(_, env)| {
                        env.iter()
                            .rev()
                            .find(|(key, _)| key.eq_ignore_ascii_case(name))
                            .map(|(_, value)| value.as_str())
                    })
                })
        };
        let display_pattern = |pattern: &Pattern| match pattern {
            Pattern::Globs(globs) => globs.join(" "),
            Pattern::Regex { pattern, .. } => format!("regex: {pattern}"),
        };
        let pattern_display = if let Some(selectors) = &self.match_any {
            selectors
                .iter()
                .map(|selector| {
                    let mut parts = Vec::new();
                    if let Some(pattern) = &selector.glob {
                        parts.push(display_pattern(pattern));
                    }
                    if let Some(types) = &selector.types {
                        parts.push(format!("types: {}", types.join(", ")));
                    }
                    format!("({})", parts.join(" AND "))
                })
                .join(" OR ")
        } else {
            self.glob.as_ref().map(display_pattern).unwrap_or_default()
        };
        // Cap the full progress message: a `check =` value can be a
        // multi-line shell script or an inline-generated command, and
        // text mode prints every render verbatim. 2KB is generous for
        // any realistic diagnostic and bounds the pathological case
        // (e.g. a 200-line embedded script dumped on every prop update).
        let raw_message = format!(
            "{} – {} – {}",
            file_msg(&job.files),
            pattern_display,
            run_for_display
        );
        let raw_message = match &job.recheck_after {
            Some(fixers) => format!("{raw_message} (again, {fixers} changed its files)"),
            None => raw_message,
        };
        let message = truncate_progress_message(&raw_message, MAX_PROGRESS_MESSAGE_CHARS);
        job.progress.as_ref().unwrap().prop("message", &message);
        job.progress.as_ref().unwrap().update();
        if log::log_enabled!(log::Level::Trace) {
            for file in &job.files {
                trace!("{self}: {}", file.display());
            }
        }
        // A check that already passed on the same contents is not run again.
        // Only a read-only check is keyed: a fixer always runs.
        let cache_inputs = || {
            // A stdin that fails to render is not cached: the run reports the error.
            let stdin = match &self.stdin {
                Some(stdin) => Some(tera::render(stdin, &tctx).ok()?),
                None => None,
            };
            super::result_cache::key(&super::result_cache::Inputs {
                step: &self.name,
                command: &run,
                repository: cache_repository.as_ref(),
                dir: &command_dir,
                mise_dir: mise_env.as_ref().map(|(dir, _)| dir.as_path()),
                env: &rendered_env,
                clean_git_env: self.clean_git_env,
                shell: self.shell.as_ref().map(|s| s.to_string()),
                stdin: stdin.as_deref(),
                files: &job.files,
                cache_inputs: self.cache_inputs.as_deref(),
            })
        };
        // Updating or pruning the baseline needs every check to report its
        // findings, so none is skipped as already passed.
        let records_baseline = ctx.hook_ctx.baseline.as_ref().is_some_and(|baseline| {
            matches!(
                baseline.mode,
                crate::baseline::Mode::Update | crate::baseline::Mode::Prune
            )
        });
        // A diff-only run must run `check_diff` to read its patch, so it
        // neither reads nor records a cached pass.
        let cache_key = if self.cache
            && job.run_type == RunType::Check
            && !self.interactive
            && !records_baseline
            && !check_diff_only()
        {
            let key = cache_inputs();
            if let Some(key) = &key
                && super::result_cache::hit(key)
            {
                debug!("{self}: skipping, this check already passed on the same files");
                job.progress
                    .as_ref()
                    .unwrap()
                    .prop("message", &format!("{message} (passed before, unchanged)"));
                job.progress.as_ref().unwrap().update();
                self.record_passed_check(ctx, job);
                ctx.decrement_job_count();
                job.status_finished()?;
                return Ok(());
            }
            key
        } else {
            None
        };
        // Under --sandbox, a command declared `read` runs in the OS sandbox.
        let sandbox = if ctx.hook_ctx.sandbox && run_cmd.effect() == Some(CommandEffect::Read) {
            let root = std::env::current_dir()?;
            Some(
                crate::sandbox::CommandSandbox::new(
                    &root,
                    &[&root],
                    &self.sandbox_writable,
                    self.sandbox_network,
                )
                .wrap_err_with(|| format!("{self}: cannot set up the sandbox"))?,
            )
        } else {
            None
        };
        // On Windows, `cmd.exe` has its own quoting rules that collide with
        // Rust's MSVCRT-style argv escaping. `ShellType::Cmd::quote` produces
        // cmd-appropriate quoting for rendered `{{files}}` / `{{workspace_files}}`
        // strings, so we must append the final command line verbatim via
        // `raw_arg` — otherwise Rust re-escapes the already-quoted payload and
        // cmd.exe delivers tools arguments with literal `"` characters embedded.
        let mut cmd = match &rendered_command {
            _ if sandbox.is_some() => {
                let (program, args) = self.unix_launch(&rendered_command);
                let (program, args) = sandbox.as_ref().unwrap().wrap(program, args)?;
                CmdLineRunner::new_direct(program).args(args)
            }
            RenderedCommand::Argv(argv) => {
                argv_runner(argv, &command_dir, child_env("PATH"), child_env("PATHEXT"))?
            }
            RenderedCommand::Shell(run) => {
                let use_raw_cmd = cfg!(windows) && matches!(self.shell_type(), ShellType::Cmd);
                if let Some(shell) = &self.shell {
                    let shell = split_shell(&shell.to_string());
                    // Start the shell itself. `CmdLineRunner::new` would wrap it in
                    // `cmd.exe /c` on Windows, which ends a script at its first
                    // newline and re-parses its quotes.
                    let mut cmd = CmdLineRunner::new_direct(&shell[0]);
                    for arg in shell[1..].iter() {
                        cmd = cmd.arg(arg);
                    }
                    if use_raw_cmd {
                        cmd.raw_arg(run)
                    } else {
                        cmd.arg(run)
                    }
                } else if use_raw_cmd {
                    CmdLineRunner::new_direct("cmd.exe").arg("/c").raw_arg(run)
                } else {
                    CmdLineRunner::new_direct("sh")
                        .arg("-o")
                        .arg("errexit")
                        .arg("-c")
                        .arg(run)
                }
            }
        };
        // Before any `cmd.env` below: this discards variables already set.
        if self.clean_git_env {
            cmd = super::git_env::without_local_git_env(cmd);
        }
        cmd = cmd
            .with_pr(job.progress.as_ref().unwrap().clone())
            .with_cancel_token(ctx.hook_ctx.failed.clone())
            .show_stderr_on_error(false)
            .stderr_to_progress(true);
        if let Some(stdin) = &self.stdin {
            let rendered_stdin = tera::render(stdin, &tctx)?;
            cmd = cmd.stdin_string(rendered_stdin);
        }

        if self.interactive {
            clx::progress::pause();
            // Inherits the terminal and stays in hk's process group, so TUIs
            // (helix, fzf, gimoji) can enter raw mode instead of being stopped by
            // SIGTTOU/SIGTTIN in a background group.
            cmd = cmd.interactive(true);
        }
        // Git invokes hooks from the work-tree root, so GIT_DIR alone is
        // sufficient until hk scopes a step to a subdirectory. Make the root
        // explicit only in the child process for such scoped steps, keeping the
        // temporary index from GIT_INDEX_FILE without mutating the environment
        // shared by workers. Unscoped steps keep the environment git gave the
        // hook: with GIT_WORK_TREE set, a `git init` elsewhere in a step would
        // re-initialize the repository at GIT_DIR and write core.worktree.
        // A clean step finds the repository from its own directory, and git
        // rejects `init` with a GIT_WORK_TREE and no GIT_DIR.
        if !self.clean_git_env
            && rendered_dir.is_some()
            && std::env::var_os("GIT_DIR").is_some()
            && std::env::var_os("GIT_WORK_TREE").is_none()
        {
            let root = std::env::current_dir()?;
            if root.join(".git").exists() {
                cmd = cmd.env("GIT_WORK_TREE", root);
            }
        }
        if rendered_dir.is_some() {
            cmd = cmd.current_dir(&command_dir);
        }
        // With HK_MISE enabled, tools/env from the mise config of the step's
        // directory or the job's workspace (e.g. a subproject's mise.toml) are
        // available even when hk was started from the repo root. Explicit step
        // env still wins below.
        if let Some((_, mise_env)) = &mise_env {
            for (key, value) in mise_env.iter() {
                // mise must not put back what `clean_git_env` removed.
                if self.clean_git_env && super::git_env::is_local_git_env(key.as_ref()) {
                    continue;
                }
                cmd = cmd.env(key, value);
            }
        }
        // Before the step's own `env`, which may point `TMPDIR` elsewhere.
        if let Some(sandbox) = &sandbox {
            for (key, value) in sandbox.env() {
                cmd = cmd.env(key, value);
            }
        }
        let reserve_cmd_percent = cfg!(windows)
            && matches!(rendered_command, RenderedCommand::Shell(_))
            && matches!(self.shell_type(), ShellType::Cmd);
        for (key, value) in
            super::shell::with_cmd_percent(rendered_env.clone(), reserve_cmd_percent)
        {
            cmd = cmd.env(key, value);
        }
        // Each concurrent step owns its child's parent, including after a
        // clean Git environment. Never mutate the process-wide environment.
        #[cfg(unix)]
        if !self.interactive
            && let Some(vars) = ctx.progress.child_env()
        {
            for (key, value) in vars {
                cmd = cmd.env(key, value);
            }
        } else if clx::progress::pipe::attached() {
            // A hidden or interactive step has no public parent. Its
            // children must not fall back to the hook's inherited pipe.
            cmd = cmd.env("CLX_PROGRESS_FD", "").env("CLX_PARENT_ID", "");
        }
        let timing_guard = StepTimingGuard::new(ctx.hook_ctx.timing.clone(), self);
        let exec_result = cmd.execute().await;
        timing_guard.finish();
        // Record only commands that reached a running process. Template,
        // environment, mise, or spawn failures must not claim an effect that
        // never occurred. Script failures, cancellation, and timeouts all
        // happen after the child started and therefore do count.
        if matches!(
            &exec_result,
            Ok(_)
                | Err(ensembler::Error::ScriptFailed(_))
                | Err(ensembler::Error::Cancelled)
                | Err(ensembler::Error::TimedOut)
        ) {
            ctx.hook_ctx.record_step_effect(
                &self.name,
                self.command_field(run_cmd),
                run_cmd.effect(),
            );
        }
        if self.interactive {
            clx::progress::resume();
        }
        let baseline_pass =
            self.judge_baseline(ctx, job, run_cmd, rendered_dir.as_deref(), &exec_result);
        if self.baseline_owed(ctx, job) {
            job.baseline_judged = true;
        }
        match exec_result {
            // The check failed only on findings the baseline holds. It is not
            // recorded in the result cache: that would outlive the baseline.
            Err(ensembler::Error::ScriptFailed(e)) if baseline_pass => {
                debug!("{self}: every finding is in the baseline, passing");
                ctx.hook_ctx.append_diagnostic_output(
                    &self.name,
                    rendered_dir.as_deref(),
                    &e.3.stdout,
                    &e.3.stderr,
                    &e.3.combined_output,
                );
                self.save_output_summary(
                    ctx,
                    job,
                    &e.3.stdout,
                    &e.3.stderr,
                    &e.3.combined_output,
                    false,
                );
            }
            Ok(result) => {
                // A `check_list_files` that exits 0 but lists files is
                // misconfigured; do not remember it as a pass.
                // Record only if nothing the check reads changed while it ran
                // (a parallel step may have written a `cache_inputs` file).
                if let Some(key) = &cache_key
                    && (!ran_check_list_files || result.stdout.trim().is_empty())
                    && cache_inputs().as_ref() == Some(key)
                {
                    super::result_cache::record(key);
                }
                if ran_check_diff {
                    ctx.hook_ctx.record_check_diff_patch(
                        &self.name,
                        rendered_dir.as_deref(),
                        &result.stdout,
                    );
                }
                if self.diagnostic_format.is_some() && matches!(job.run_type, RunType::Check) {
                    ctx.hook_ctx.append_diagnostic_output(
                        &self.name,
                        rendered_dir.as_deref(),
                        &result.stdout,
                        &result.stderr,
                        &result.combined_output,
                    );
                }
                // For both check_list_files and check_diff: stderr is informational only
                // Files are read from stdout; stderr may contain warnings, debug info, etc.
                if ran_check_list_files {
                    debug!(
                        "{self}: check_list_files succeeded (exit 0), stdout len={}, stderr len={}",
                        result.stdout.len(),
                        result.stderr.len()
                    );
                    if !result.stderr.trim().is_empty() {
                        debug!("{self}: check_list_files stderr output:\n{}", result.stderr);
                    }
                    // Warn if exit 0 but stdout has content (misconfigured tool)
                    if !result.stdout.trim().is_empty() {
                        warn!(
                            "{self}: check_list_files exited 0 (success) but returned files in stdout. This may indicate misconfiguration - the tool should exit non-zero when files need fixing."
                        );
                    }
                } else if ran_check_diff {
                    // For check_diff, stderr with exit 0 is just informational (e.g., "N files already formatted")
                    debug!(
                        "{self}: check_diff succeeded (exit 0), stdout len={}, stderr len={}",
                        result.stdout.len(),
                        result.stderr.len()
                    );
                }
                // Save output for end-of-run summary based on configured mode
                self.save_output_summary(
                    ctx,
                    job,
                    &result.stdout,
                    &result.stderr,
                    &result.combined_output,
                    false, // not a failure
                );
                self.record_passed_check(ctx, job);
            }
            Err(err) => {
                if let ensembler::Error::ScriptFailed(e) = &err {
                    if ran_check_diff {
                        ctx.hook_ctx.record_check_diff_patch(
                            &self.name,
                            rendered_dir.as_deref(),
                            &e.3.stdout,
                        );
                    }
                    if self.diagnostic_format.is_some() && matches!(job.run_type, RunType::Check) {
                        ctx.hook_ctx.append_diagnostic_output(
                            &self.name,
                            rendered_dir.as_deref(),
                            &e.3.stdout,
                            &e.3.stderr,
                            &e.3.combined_output,
                        );
                    }
                    self.collect_failure_hint(ctx, &e.3.combined_output);
                    if sandbox.is_some() && crate::sandbox::looks_denied(&e.3.combined_output) {
                        ctx.hook_ctx.mark_sandbox_denial(&self.name);
                    }
                    // The shell exits 127 with a "not found" message when the
                    // tool is missing. Record it before a check-first command
                    // returns, so that run ends with the install hint too.
                    let tool_missing = (e.3.status.code() == Some(COMMAND_NOT_FOUND_EXIT_CODE)
                        && e.3.combined_output.contains("not found"))
                        || (sandbox.is_some()
                            && crate::sandbox::program_not_found(
                                e.3.status.code(),
                                &e.3.combined_output,
                            ));
                    if tool_missing {
                        // A sandboxed argv command is started by the sandbox
                        // launcher, which reports its program as not found.
                        let program = match &rendered_command {
                            RenderedCommand::Argv(argv) => wrapped_program(argv)
                                .or_else(|| sandbox.is_some().then(|| argv[0].as_str())),
                            _ => None,
                        };
                        ctx.hook_ctx.mark_missing_tool(&self.name, program);
                    }
                    if job.check_first && matches!(job.run_type, RunType::Check) {
                        Err(Error::CheckListFailed {
                            source: jdx_err::err!("{}", err),
                            stdout: e.3.stdout.clone(),
                            stderr: e.3.stderr.clone(),
                            combined: e.3.combined_output.clone(),
                        })?;
                    }
                    // Save output from a failed command as well
                    self.save_output_summary(
                        ctx,
                        job,
                        &e.3.stdout,
                        &e.3.stderr,
                        &e.3.combined_output,
                        true, // is a failure
                    );

                    // If we're in check mode and a fix command exists, collect a helpful
                    // suggestion. Skip it when the check never ran because its tool
                    // is missing: the files were not found to need fixing.
                    if !tool_missing {
                        self.collect_fix_suggestion(ctx, job, Some(run_cmd), Some(&e.3));
                    }
                }
                if job.check_first && job.run_type == RunType::Check {
                    ctx.progress.set_status(ProgressStatus::Warn);
                } else if matches!(err, ensembler::Error::Cancelled) {
                    // Not a failure: the step reports itself cancelled.
                } else {
                    ctx.progress.set_status(ProgressStatus::Failed);
                }
                // Show the command as a user could run it, not hk's internal
                // cmd.exe placeholder.
                let shown = run_cmd
                    .render(&tctx.for_user(self.shell_type()), self.prefix.as_ref())
                    .map(|command| command.display_user(self.shell_type()))
                    .unwrap_or(run);
                if let (ensembler::Error::Io(io), RenderedCommand::Argv(argv)) =
                    (&err, &rendered_command)
                    && io.kind() == std::io::ErrorKind::NotFound
                {
                    // ENOENT from spawning an argv command is either the
                    // program or the working directory. The shell form prints
                    // "<tool>: not found" itself; argv has no shell to say so.
                    if !command_dir.exists() {
                        jdx_err::bail!(
                            "{self}: working directory does not exist: {}",
                            command_dir.display()
                        );
                    }
                    let program = &argv[0];
                    ctx.hook_ctx.mark_missing_tool(&self.name, Some(program));
                    return Err(jdx_err::err!(
                        "{program}: command not found; is it installed and on PATH?"
                    ))
                    .wrap_err(shown);
                }
                return Err(err).wrap_err(shown);
            }
        }
        ctx.decrement_job_count();
        job.status_finished()?;
        Ok(())
    }
}

impl Step {
    /// The program and arguments that run `rendered` on Unix, before any
    /// wrapping: the argv itself, or the step's shell (default
    /// `sh -o errexit -c`) with the script.
    pub(crate) fn unix_launch(&self, rendered: &RenderedCommand) -> (OsString, Vec<OsString>) {
        match rendered {
            RenderedCommand::Argv(argv) => (
                argv[0].clone().into(),
                argv[1..].iter().map(OsString::from).collect(),
            ),
            RenderedCommand::Shell(run) => {
                // An empty `shell` is treated as unset rather than indexed.
                let shell = self
                    .shell
                    .as_ref()
                    .map(|shell| split_shell(&shell.to_string()))
                    .filter(|shell| !shell.is_empty())
                    .unwrap_or_else(|| ["sh", "-o", "errexit", "-c"].map(String::from).to_vec());
                let mut args: Vec<OsString> = shell[1..].iter().map(OsString::from).collect();
                args.push(run.into());
                (shell[0].clone().into(), args)
            }
        }
    }

    /// Whether the findings baseline covers this step: it parses diagnostics
    /// from its `check` command, and that command decides its result in a
    /// check run. A step that runs `check_diff` or `check_list_files` first to
    /// focus `check` (`check_failed_files`) fails on that command's result
    /// whatever `check` reports, so the baseline cannot cover it.
    pub(crate) fn baseline_applies(&self) -> bool {
        self.diagnostic_format.is_some()
            && self.check.as_ref().is_some_and(|check| !check.is_empty())
            && !(self.check_failed_files
                && matches!(
                    self.check_first_cmd(),
                    Some(CheckFirstCmd::Diff(_) | CheckFirstCmd::ListFiles(_))
                ))
    }

    /// Match the findings of a finished job against the run's baseline, and
    /// return whether the job failed only on findings the baseline holds, so
    /// that it passes.
    ///
    /// Only a job running this step's `check` in a check run is matched. A
    /// failed job passes only when hk read at least one finding from its
    /// output with no parse warnings, the command exited with a status (not a
    /// signal) other than the shell's "not executable" and "not found", a
    /// single-document format printed its whole report, and every finding is
    /// in the baseline. Any other failure fails as it would without one.
    fn judge_baseline(
        &self,
        ctx: &StepContext,
        job: &StepJob,
        run_cmd: &Command,
        dir: Option<&str>,
        result: &std::result::Result<ensembler::CmdResult, ensembler::Error>,
    ) -> bool {
        let Some(baseline) = &ctx.hook_ctx.baseline else {
            return false;
        };
        let Some(format) = self.diagnostic_format else {
            return false;
        };
        if !self.baseline_applies()
            || ctx.hook_ctx.run_type != RunType::Check
            || job.run_type != RunType::Check
            || job.check_first
            || self.command_field(run_cmd) != "check"
        {
            return false;
        }
        let output = match result {
            Ok(output) => output,
            Err(ensembler::Error::ScriptFailed(e)) => &e.3,
            // Stopped, timed out, or never started: its findings are unknown.
            Err(_) => {
                baseline.mark_unknown(&self.name);
                return false;
            }
        };
        // Cargo prints its JSON on stdout and its progress (`Checking ...`)
        // on stderr, which would read as lines that are not Cargo JSON.
        let text = if format == DiagnosticFormat::CargoJson {
            output.stdout.as_str()
        } else {
            crate::diagnostics::parsed_text(format, &output.stdout, &output.combined_output)
        };
        let tool = self.diagnostic_tool.as_deref().unwrap_or(&self.name);
        let parsed = crate::diagnostics::parse_segments(
            format,
            &self.name,
            tool,
            [(dir, text)],
            self.diagnostic_severity.clone(),
        );
        let judged = baseline.judge(&self.name, &parsed.diagnostics);
        // A single-document format must print its document even with no
        // findings; `{"runs":[{}]}` says nothing about what was analyzed.
        let complete = parsed.warnings.is_empty()
            && (crate::diagnostics::single_document_name(format).is_none()
                || crate::diagnostics::reports_findings(format, text));
        if result.is_ok() {
            // Output hk could not fully read (a report cut short in a
            // pipeline, say) may hide findings, so the files' entries stay.
            if complete {
                baseline.record_checked(&self.name, &job.files);
            } else {
                baseline.mark_unknown(&self.name);
            }
            return false;
        }
        const NOT_EXECUTABLE_EXIT_CODE: i32 = 126;
        let only_findings = !parsed.diagnostics.is_empty()
            && complete
            && output.status.code().is_some_and(|code| {
                code != NOT_EXECUTABLE_EXIT_CODE && code != COMMAND_NOT_FOUND_EXIT_CODE
            });
        if !only_findings {
            debug!("{self}: failed without findings hk could read; the baseline does not apply");
            baseline.mark_unknown(&self.name);
            return false;
        }
        baseline.record_checked(&self.name, &job.files);
        let pass = judged.new == 0;
        if pass && baseline.mode == crate::baseline::Mode::Update {
            baseline.mark_accepted(&self.name);
        }
        pass
    }

    /// Leave out `check_diff` or `check_list_files` when it can't run with the
    /// step's `prefix` or `shell`, such as a builtin's shell script under an
    /// argv `prefix`.
    ///
    /// Both only make a step faster: without them hk runs `check` and `fix`.
    /// So an otherwise valid step keeps working rather than failing to load.
    /// A step with neither `check` nor `fix` keeps them, and fails validation
    /// below.
    fn drop_incompatible_optional_commands(&mut self, name: &str) {
        if self.check.is_none() && self.fix.is_none() {
            return;
        }
        let shell_prefix = matches!(self.prefix, Some(CommandPrefix::Shell(_)));
        let argv_prefix = matches!(self.prefix, Some(CommandPrefix::Argv(_)));
        let custom_shell = self.shell.is_some();
        let incompatible = |command: &Option<Command>| {
            command.as_ref().is_some_and(|command| {
                if command.is_argv() {
                    shell_prefix || custom_shell
                } else {
                    argv_prefix
                }
            })
        };
        let mut dropped = false;
        if incompatible(&self.check_diff) {
            debug!(
                "{name}: `check_diff` can't run with this step's prefix or shell, so hk runs `fix`"
            );
            self.check_diff = None;
            self.check_after_diff = false;
            dropped = true;
        }
        if incompatible(&self.check_list_files) {
            debug!("{name}: `check_list_files` can't run with this step's prefix or shell");
            self.check_list_files = None;
            dropped = true;
        }
        // Only a setting this left without its command; one that never had
        // it is still rejected below.
        if dropped && self.check_diff.is_none() && self.check_list_files.is_none() {
            self.check_failed_files = false;
        }
    }

    /// Initialize the step with its name and validate configuration.
    ///
    /// Must be called after deserialization to set the step name and
    /// validate that incompatible options aren't set together.
    ///
    /// # Arguments
    ///
    /// * `name` - The step name from the configuration
    ///
    /// # Errors
    ///
    /// Returns an error if both `stdin` and `interactive` are set.
    pub(crate) fn init(&mut self, name: &str) -> Result<()> {
        if self.stdin.is_some() && self.interactive {
            jdx_err::bail!(
                "Step '{}' can't have both `stdin` and `interactive = true`.",
                name
            );
        }
        self.drop_incompatible_optional_commands(name);
        if self.check_failed_files
            && (self.check.is_none()
                || (self.check_diff.is_none() && self.check_list_files.is_none()))
        {
            jdx_err::bail!(
                "Step '{name}' with `check_failed_files = true` requires `check` and at least one \
                 of `check_diff` or `check_list_files`."
            );
        }
        if self.check_after_diff && (self.check.is_none() || self.check_diff.is_none()) {
            jdx_err::bail!(
                "Step '{name}' with `check_after_diff = true` requires both `check` and `check_diff`."
            );
        }
        let commands = [
            self.check.as_ref(),
            self.check_list_files.as_ref(),
            self.check_diff.as_ref(),
            self.fix.as_ref(),
        ];
        let has_argv = commands.iter().flatten().any(|command| command.is_argv());
        let has_shell = commands.iter().flatten().any(|command| !command.is_argv());
        if has_argv {
            if self.shell.is_some() {
                jdx_err::bail!(
                    "Step '{name}' can't combine structured argv commands with `shell`."
                );
            }
            if matches!(self.prefix, Some(CommandPrefix::Shell(_))) {
                jdx_err::bail!(
                    "Step '{name}' can't combine structured argv commands with a shell `prefix`."
                );
            }
        }
        if has_shell && matches!(self.prefix, Some(CommandPrefix::Argv(_))) {
            jdx_err::bail!("Step '{name}' can't combine shell commands with an argv `prefix`.");
        }
        self.name = name.to_string();
        if self.interactive {
            self.exclusive = true;
        }
        Ok(())
    }

    /// Remember a check that passed in a fix run, while `job` still holds its
    /// file locks, so a fixer that changes its files afterwards sends it
    /// through again. A job that is already checking again is not recorded:
    /// the hook reruns stale checks once.
    fn record_passed_check(&self, ctx: &StepContext, job: &StepJob) {
        if ctx.hook_ctx.recheck_after_fix
            && job.only_checks_in_fix_run()
            && job.recheck_after.is_none()
        {
            ctx.hook_ctx.passed_checks.record(job);
        }
    }

    /// Get the command to run for the given run type.
    ///
    /// For Fix mode, returns the fix command if available, otherwise falls back to check.
    /// For Check mode, returns check, check_diff, or check_list_files (in that preference order),
    /// or only check_diff under [`check_diff_only`].
    pub fn run_cmd(&self, run_type: RunType) -> Option<&Command> {
        match run_type {
            RunType::Fix => {
                self.fix
                    .as_ref()
                    // NB: Even if we don't have a fix command,
                    // we still can run the `check` command.
                    .or(self.run_cmd(RunType::Check))
            }
            RunType::Check if check_diff_only() => self.check_diff.as_ref(),
            RunType::Check => self
                .check
                .as_ref()
                .or(self.check_diff.as_ref())
                .or(self.check_list_files.as_ref()),
        }
    }

    /// Get the command to run in "check first" mode.
    ///
    /// Prefers check_diff, then check_list_files, then check.
    pub fn check_first_cmd(&self) -> Option<CheckFirstCmd<'_>> {
        let is_present = |command: &&Command| !command.is_empty();
        self.check_diff
            .as_ref()
            .filter(is_present)
            .map(CheckFirstCmd::Diff)
            .or_else(|| {
                self.check_list_files
                    .as_ref()
                    .filter(is_present)
                    .map(CheckFirstCmd::ListFiles)
            })
            .or_else(|| {
                self.check
                    .as_ref()
                    .filter(is_present)
                    .map(CheckFirstCmd::Check)
            })
    }

    /// Check if this step has a command for the given run type.
    pub fn has_command_for(&self, run_type: RunType) -> bool {
        self.run_cmd(run_type)
            .map(|command| !command.is_empty())
            .unwrap_or(false)
    }

    /// Whether this step has no command for any run type, so it can never do
    /// anything.
    pub(crate) fn has_no_command(&self) -> bool {
        self.check.is_none()
            && self.fix.is_none()
            && self.check_list_files.is_none()
            && self.check_diff.is_none()
    }

    /// Warn when `reason` skipped this step for want of a command and it has none
    /// for any run type. A step that only lacks a command for this run type is
    /// normal; one with none is a mistake that would otherwise look like success.
    pub(crate) fn warn_if_no_command(&self, reason: &SkipReason) {
        if matches!(reason, SkipReason::NoCommandForRunType(_)) && self.has_no_command() {
            warn!(
                "Step '{}' has no check, fix, check_list_files or check_diff command, so it does nothing.",
                self.name
            );
        }
    }

    /// Get the shell type for this step.
    ///
    /// Parses the shell configuration to determine the shell type,
    /// defaulting to Sh on Unix or Cmd on Windows if not specified.
    pub fn shell_type(&self) -> ShellType {
        let shell = self
            .shell
            .as_ref()
            .map(|s| s.to_string())
            .unwrap_or_default();
        let shell = split_shell(&shell).into_iter().next().unwrap_or_default();
        let shell = shell.split(['/', '\\']).next_back().unwrap_or_default();
        // Use case-insensitive matching for shell names
        // Include .exe variants for Windows environments (Git Bash, MSYS2, Cygwin)
        let shell_lower = shell.to_lowercase();
        match shell_lower.as_str() {
            "bash" | "bash.exe" => ShellType::Bash,
            "dash" | "dash.exe" => ShellType::Dash,
            "fish" | "fish.exe" => ShellType::Fish,
            "sh" | "sh.exe" => ShellType::Sh,
            "zsh" | "zsh.exe" => ShellType::Zsh,
            "cmd" | "cmd.exe" => ShellType::Cmd,
            "powershell" | "powershell.exe" | "pwsh" | "pwsh.exe" => ShellType::PowerShell,
            "" if cfg!(windows) => ShellType::Cmd,
            "" => ShellType::Sh,
            _ => ShellType::Other(shell.to_string()),
        }
    }

    /// Mark this step as skipped with the given reason.
    ///
    /// Updates the progress display and marks dependencies as satisfied.
    pub fn mark_skipped(&self, ctx: &StepContext, reason: &SkipReason) -> Result<()> {
        // Track all skip reasons for potential future use
        ctx.hook_ctx.track_skip(&self.name, reason.clone());
        self.warn_if_no_command(reason);

        if reason.should_display() {
            ctx.progress.prop("message", &reason.message());
            let status =
                ProgressStatus::DoneCustom(crate::ui::style::eblue("⇢").bold().to_string());
            ctx.progress.set_status(status);
        } else {
            // Step is skipped but message shouldn't be displayed
            ctx.progress.set_status(ProgressStatus::Hide);
        }
        ctx.depends.mark_done(&self.name)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::step::Script;
    use crate::step::types::ArgvCommand;

    #[test]
    fn wrapped_program_is_the_tool_behind_hk_util() {
        let argv = |args: &[&str]| args.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        let wrapped = argv(&[
            "hk",
            "util",
            "kingfisher-commits",
            "--",
            "kingfisher",
            "scan",
        ]);
        assert_eq!(wrapped_program(&wrapped), Some("kingfisher"));
        let unwrapped = argv(&["hk", "util", "check-symlinks", "a"]);
        assert_eq!(wrapped_program(&unwrapped), None);
        assert_eq!(wrapped_program(&argv(&["ruff", "--", "a.py"])), None);
    }

    #[test]
    fn truncate_progress_message_passes_short_input() {
        assert_eq!(truncate_progress_message("hello", 100), "hello");
    }

    #[test]
    fn truncate_progress_message_caps_long_input() {
        let s = "a".repeat(5000);
        let out = truncate_progress_message(&s, 2048);
        assert_eq!(console::measure_text_width(&out), 2048);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn truncate_progress_message_preserves_ansi_escapes() {
        // Color escape + long plain run; truncation must be width-aware
        // so the ANSI bytes don't count toward the budget.
        let s = format!("\x1b[31m{}\x1b[0m", "a".repeat(100));
        let out = truncate_progress_message(&s, 50);
        assert_eq!(console::measure_text_width(&out), 50);
    }

    #[test]
    fn truncate_progress_message_at_exact_length_unchanged() {
        let s = "x".repeat(2048);
        assert_eq!(truncate_progress_message(&s, 2048), s);
    }

    #[test]
    fn a_shell_check_diff_is_dropped_under_an_argv_prefix() {
        let argv = |args: &[&str]| {
            Some(Command::Argv(ArgvCommand {
                argv: args.iter().map(|a| a.to_string()).collect(),
            }))
        };
        let mut step = Step {
            check: argv(&["fmt", "--check"]),
            check_diff: Some(Command::Shell(Script {
                linux: None,
                macos: None,
                windows: None,
                other: Some("fmt --diff && fmt --check".to_string()),
            })),
            check_after_diff: true,
            fix: argv(&["fmt"]),
            prefix: Some(CommandPrefix::Argv(vec![
                "mise".into(),
                "x".into(),
                "--".into(),
            ])),
            ..Default::default()
        };
        step.init("fmt").unwrap();
        assert!(step.check_diff.is_none());
        assert!(!step.check_after_diff);
        assert!(step.check.is_some() && step.fix.is_some());
    }

    #[test]
    fn check_failed_files_without_a_file_reporting_command_still_fails() {
        let mut step = Step {
            check: Some(Command::Argv(ArgvCommand {
                argv: vec!["lint".into()],
            })),
            check_failed_files: true,
            ..Default::default()
        };
        assert!(step.init("lint").is_err());
    }

    #[test]
    fn required_commands_that_cannot_run_with_the_prefix_still_fail() {
        let mut step = Step {
            check: Some(Command::Shell(Script {
                linux: None,
                macos: None,
                windows: None,
                other: Some("fmt --check".to_string()),
            })),
            prefix: Some(CommandPrefix::Argv(vec!["mise".into()])),
            ..Default::default()
        };
        assert!(step.init("fmt").is_err());
    }

    #[test]
    fn unix_launch_uses_the_default_shell_for_an_empty_one() {
        let step = Step {
            name: "test_step".to_string(),
            shell: Some(Script {
                linux: None,
                macos: None,
                windows: None,
                other: Some(String::new()),
            }),
            ..Default::default()
        };
        let (program, args) = step.unix_launch(&RenderedCommand::Shell("true".to_string()));
        assert_eq!(program, "sh");
        assert_eq!(args, ["-o", "errexit", "-c", "true"].map(OsString::from));
    }

    #[test]
    fn test_has_command_for_empty_command() {
        // Mirror the nix_fmt.pkl pattern: windows is empty, other has the real command.
        // On Windows the empty string should make has_command_for return false;
        // on every other platform the `other` fallback provides a valid command.
        let step = Step {
            name: "test_step".to_string(),
            check: Some(Command::Shell(Script {
                linux: None,
                macos: None,
                windows: Some("".to_string()),
                other: Some("other_cmd".to_string()),
            })),
            fix: None,
            ..Default::default()
        };

        #[cfg(target_os = "windows")]
        {
            assert!(!step.has_command_for(RunType::Check));
        }

        #[cfg(not(target_os = "windows"))]
        {
            assert!(step.has_command_for(RunType::Check));
        }
    }

    #[test]
    fn test_has_command_for_valid_command() {
        // Test that has_command_for returns true when command is valid
        let step = Step {
            name: "test_step".to_string(),
            check: Some(Command::Shell(Script {
                linux: Some("cmd".to_string()),
                macos: Some("cmd".to_string()),
                windows: Some("cmd".to_string()),
                other: Some("cmd".to_string()),
            })),
            fix: None,
            ..Default::default()
        };

        // Should have a command on all platforms
        assert!(step.has_command_for(RunType::Check));
    }

    #[test]
    fn test_has_command_for_no_command() {
        // Test that has_command_for returns false when no command is defined
        let step = Step {
            name: "test_step".to_string(),
            check: None,
            fix: None,
            ..Default::default()
        };

        assert!(!step.has_command_for(RunType::Check));
        assert!(!step.has_command_for(RunType::Fix));
    }

    #[test]
    fn init_rejects_shell_prefix_for_structured_command() {
        let mut step = Step {
            check: Some(Command::Argv(ArgvCommand {
                argv: vec!["tool".to_string()],
            })),
            prefix: Some(CommandPrefix::Shell("mise x --".to_string())),
            ..Default::default()
        };

        let err = step.init("test").unwrap_err();

        assert!(err.to_string().contains("shell `prefix`"));
    }

    #[test]
    fn init_rejects_argv_prefix_for_shell_command() {
        let mut step = Step {
            check: Some("tool".parse().unwrap()),
            prefix: Some(CommandPrefix::Argv(vec!["mise".to_string()])),
            ..Default::default()
        };

        let err = step.init("test").unwrap_err();

        assert!(err.to_string().contains("argv `prefix`"));
    }
}
