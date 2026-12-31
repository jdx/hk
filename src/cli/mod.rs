use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::{Result, env, logger, settings::Settings};
use clx::progress::ProgressOutput;
use jdx_err::WrapErr;

mod agent;
mod builtins;
mod cache;
mod check;
#[cfg(test)]
mod command_effects;
mod completion;
mod config;
mod fix;
mod init;
mod install;
mod lsp;
mod mcp;
mod migrate;
mod read;
mod run;
mod sponsors;
mod test;
mod uninstall;
mod usage;
mod util;
mod validate;
mod version;

#[derive(usage_rs::Cli)]
#[usage(name = "hk", version, unknown_flags = "error", completion)]
struct Cli {
    /// Run as if hk was started in this directory
    #[usage(long, global, value_name = "DIRECTORY", value_hint = ValueHint::DirPath)]
    cd: Option<PathBuf>,
    /// Select human or machine-readable execution output
    #[usage(
        long,
        value_enum,
        default_value_t = crate::structured_output::OutputFormat::default(),
        default = "human"
    )]
    format: crate::structured_output::OutputFormat,
    /// Number of jobs to run in parallel
    #[usage(short, long, global)]
    jobs: Option<NonZero<usize>>,
    /// Profiles to enable or disable. Prefix a profile with ! to disable it, e.g. --profile slow --profile !fast
    #[usage(short, long, global)]
    profile: Vec<String>,
    /// Shorthand for --profile=slow
    #[usage(short, long, global)]
    slow: bool,
    /// Enable verbose (debug) output. Pass twice for trace output
    #[usage(short, long, global, count, overrides("--quiet", "--silent"))]
    verbose: u8,
    /// Disable progress output
    #[usage(short, long, global)]
    no_progress: bool,
    /// Suppress non-essential output (info messages, progress indicators). Failed-step diagnostics are still shown
    #[usage(short, long, global, overrides("--verbose", "--silent"))]
    quiet: bool,
    /// Suppress all output except errors, including warnings
    #[usage(long, global, overrides("--quiet", "--verbose"))]
    silent: bool,
    /// Enable tracing spans and performance diagnostics
    #[usage(long, global)]
    trace: bool,
    /// Output in JSON format
    #[usage(long, global)]
    json: bool,
    /// Removed in hk v2; retained only to report migration guidance
    #[usage(long, global, hide, value_name = "PATH", value_hint = ValueHint::FilePath)]
    hkrc: Option<PathBuf>,
    #[usage(subcommand)]
    command: Commands,
}

/// Re-execute hk in the directory selected by `--cd`.
///
/// `std::process::Command::current_dir` applies the directory at process creation
/// time, avoiding a process-global `set_current_dir` while preserving all of the
/// existing cwd-based config and repository discovery.
fn reexec_for_cd(cd: &Path) -> Result<std::process::ExitStatus> {
    // The child is already rooted correctly, so remove --cd while copying its
    // arguments. This avoids a process-global cwd change and avoids a marker
    // environment variable that would incorrectly affect nested hk commands.
    let mut args = std::env::args_os().skip(1);
    let mut child_args = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--" {
            child_args.push(arg);
            child_args.extend(args);
            break;
        }
        if arg == "--cd" {
            let _ = args.next();
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            if arg.as_bytes().starts_with(b"--cd=") {
                continue;
            }
        }
        #[cfg(not(unix))]
        if arg.to_str().is_some_and(|arg| arg.starts_with("--cd=")) {
            continue;
        }
        child_args.push(arg);
    }

    let mut command = std::process::Command::new(std::env::current_exe()?);
    command.args(child_args).current_dir(cd);

    // Replace this process so signals and the exit status go straight to the
    // real hk instead of stopping at a wrapper process.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let err = command.exec();
        Err(err).wrap_err_with(|| format!("failed to run hk in {}", cd.display()))
    }
    #[cfg(not(unix))]
    command
        .status()
        .wrap_err_with(|| format!("failed to run hk in {}", cd.display()))
}

#[derive(usage_rs::Subcommands)]
enum Commands {
    Agent(Box<agent::Agent>),
    Builtins(Box<builtins::Builtins>),
    #[usage(hide)]
    Cache(Box<cache::Cache>),
    #[usage(alias = "c")]
    Check(Box<check::Check>),
    Completion(Box<completion::Completion>),
    #[usage(alias = "cfg")]
    Config(Box<config::Config>),
    #[usage(alias = "f")]
    Fix(Box<fix::Fix>),
    #[usage(hide)]
    Generate(Box<RemovedGenerate>),
    Init(Box<init::Init>),
    #[usage(alias = "i")]
    Install(Box<install::Install>),
    Lsp(Box<lsp::Lsp>),
    Mcp(Box<mcp::Mcp>),
    Migrate(Box<migrate::Migrate>),
    Read(Box<read::Read>),
    #[usage(alias = "r")]
    Run(Box<run::Run>),
    Sponsors(Box<sponsors::Sponsors>),
    Test(Box<test::Test>),
    Uninstall(Box<uninstall::Uninstall>),
    #[usage(hide)]
    Usage(Box<usage::Usage>),
    Util(Box<util::Util>),
    Validate(Box<validate::Validate>),
    Version(Box<version::Version>),
}

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
struct RemovedGenerate {}

impl Commands {
    fn output_format(&self) -> Option<crate::structured_output::OutputFormat> {
        match self {
            Self::Check(command) => command.hook.format,
            Self::Fix(command) => command.hook.format,
            Self::Run(command) => command.output_format(),
            Self::Validate(command) if command.json => {
                Some(crate::structured_output::OutputFormat::Json)
            }
            Self::Agent(command) if command.is_stop_hook() => {
                Some(crate::structured_output::OutputFormat::Json)
            }
            _ => None,
        }
    }
}

impl Commands {
    /// Reports and annotations a check, fix or run command asked for.
    fn requested_reports(
        &self,
        format: crate::structured_output::OutputFormat,
    ) -> crate::structured_output::RequestedReports {
        use crate::structured_output::RequestedReports;
        match self {
            Self::Check(command) => RequestedReports::from_options(&command.hook, format),
            Self::Fix(command) => RequestedReports::from_options(&command.hook, format),
            Self::Run(command) => RequestedReports::from_options(command.hook_options(), format),
            _ => RequestedReports::default(),
        }
    }

    /// Whether a check, fix or run command was given `--safe`.
    fn safe(&self) -> bool {
        match self {
            Self::Check(command) => command.hook.safe,
            Self::Fix(command) => command.hook.safe,
            Self::Run(command) => command.hook_options().safe,
            _ => false,
        }
    }

    /// The hook a check, fix or run command executes, for labelling the
    /// structured result of a run that fails before the hook starts.
    fn hook_name(&self) -> Option<String> {
        match self {
            Self::Check(_) => Some("check".into()),
            Self::Fix(_) => Some("fix".into()),
            Self::Run(command) => command.hook_name().map(str::to_string),
            _ => None,
        }
    }
}

pub async fn run() -> Result<Option<std::process::ExitStatus>> {
    let args = Cli::parse();
    let format = args.command.output_format().unwrap_or(args.format);
    let hook = args.command.hook_name();
    let reports = args.command.requested_reports(format);
    let started_at = chrono::Utc::now().to_rfc3339();
    let started = std::time::Instant::now();
    let result = run_command(args).await;
    // Machine consumers wait for a final result, and CI waits for the reports
    // and annotations it asked for. A failure before the hook starts (a broken
    // config, say) would otherwise leave both empty.
    if let (Err(err), Some(hook)) = (&result, hook)
        && (format != crate::structured_output::OutputFormat::Human || reports.paths().any())
        && !crate::structured_output::result_emitted()
        && !crate::structured_output::reports_written()
        && let Err(report_err) = crate::structured_output::emit_error_run(
            format,
            &hook,
            started_at,
            started.elapsed().as_millis(),
            format!("{err:#}"),
            reports.paths(),
        )
    {
        // Report the run's own failure; the report error is secondary.
        log::error!("failed to write reports: {report_err:#}");
    }
    result
}

async fn run_command(args: Cli) -> Result<Option<std::process::ExitStatus>> {
    if args.hkrc.is_some() {
        return Err(jdx_err::err!(
            "--hkrc was removed in hk v2; use {}/config.pkl for global config or hk.local.pkl for project overrides\n\nSee {}",
            env::HK_CONFIG_DIR.display(),
            crate::config::V2_MIGRATION_URL
        ));
    }
    if matches!(args.command, Commands::Generate(_)) {
        return Err(jdx_err::err!(
            "`hk generate` was removed in hk v2; use `hk init`\n\nSee {}",
            crate::config::V2_MIGRATION_URL
        ));
    }
    if let Some(cd) = &args.cd {
        return reexec_for_cd(cd).map(Some);
    }
    // pkl reads only protocol messages from `hk read`'s stdout, so it starts
    // before logging or tracing can write anything there.
    if let Commands::Read(cmd) = &args.command {
        cmd.run().await?;
        return Ok(None);
    }

    let output_format = args.command.output_format().unwrap_or(args.format);
    // `--safe` runs only declared commands, so loading the configuration must
    // not start `git` (and the credential helpers and SSH it may run) to
    // fetch a `hk:/git/` module. A repository fetched before still loads.
    if args.command.safe() {
        crate::pkl_git::forbid_fetch(
            "--safe does not fetch configuration; run hk once without --safe (`hk validate`) to fetch it",
        );
    }

    // Determine effective log level from CLI flags (env default applied by logger if None)
    let mut level: Option<log::LevelFilter> = None;
    // Derive verbosity overrides first
    Settings::set_cli_snapshot(crate::settings::CliSnapshot {
        jobs: args.jobs.map(|n| n.get()),
        profiles: args.profile.clone(),
        slow: args.slow,
        quiet: args.quiet,
        silent: args.silent,
        verbose: args.verbose > 0,
        trace: args.trace,
        output_format,
    });

    // A parent such as mise owns the display. stdout and stderr remain
    // available for hook output and diagnostics.
    #[cfg(unix)]
    if !args.no_progress {
        clx::progress::pipe::attach();
    }
    if is_ci::cached() || !console::user_attended_stderr() || args.no_progress {
        clx::progress::set_output(ProgressOutput::Text);
    }
    if args.verbose > 1 {
        clx::progress::set_output(ProgressOutput::Text);
        level = Some(log::LevelFilter::Trace);
    }
    if args.verbose == 1 {
        clx::progress::set_output(ProgressOutput::Text);
        level = Some(log::LevelFilter::Debug);
    }
    // `HK_QUIET` and `hk.quiet` let git hooks, which cannot take `--quiet`,
    // run quietly. An explicit `--verbose` or `--silent` wins over them.
    let quiet_from_env_or_git = Settings::pin_quiet_from_env_or_git();
    let quiet = args.quiet || (args.verbose == 0 && !args.silent && quiet_from_env_or_git);
    if quiet {
        clx::progress::set_output(ProgressOutput::Quiet);
        level = Some(log::LevelFilter::Warn);
    }
    if args.silent {
        clx::progress::set_output(ProgressOutput::Quiet);
        level = Some(log::LevelFilter::Error);
    }

    // Decide tracing enablement and output format
    // Support: --trace, HK_TRACE mode (Text/Json), or effective log level TRACE
    // Structured execution output owns stdout. Keep trace records on stderr so
    // JSON remains a single document and JSONL contains only lifecycle events.
    let json_trace = args.json || *env::HK_JSON || matches!(*env::HK_TRACE, env::TraceMode::Json);

    let mut trace_enabled =
        args.trace || matches!(*env::HK_TRACE, env::TraceMode::Text | env::TraceMode::Json);

    let effective_level = level.unwrap_or(*env::HK_LOG);
    if effective_level == log::LevelFilter::Trace {
        trace_enabled = true;
    }

    // Set text progress output for debug/trace levels to prevent interference
    if effective_level == log::LevelFilter::Debug || effective_level == log::LevelFilter::Trace {
        clx::progress::set_output(ProgressOutput::Text);
    }

    // Initialize logger first so regular log records are handled by our logger (and not forwarded to tracing)
    logger::init(level);
    if trace_enabled {
        clx::progress::set_output(ProgressOutput::Text);
        // Stdio protocol servers own stdout: a JSON trace line there would
        // corrupt the stream the editor or agent host reads.
        let stdio_server = matches!(args.command, Commands::Lsp(_) | Commands::Mcp(_));
        crate::trace::init_tracing(
            json_trace,
            stdio_server || output_format != crate::structured_output::OutputFormat::Human,
        )?;
    }

    // Skip config loading for commands that don't need it
    // - Init: may be run before hk.pkl exists or when existing one is invalid
    // - Migrate: avoid errors during migration with potentially invalid configs
    // - Completion/Usage: shell completion generation shouldn't require valid config
    // - Version: just prints version info
    // - Builtins: just lists compiled-in builtin names, no project config needed
    // - Util: standalone file utilities must not recursively load hk config
    let settings = if matches!(
        args.command,
        Commands::Agent(_)
            | Commands::Builtins(_)
            | Commands::Init(_)
            | Commands::Lsp(_)
            | Commands::Mcp(_)
            | Commands::Migrate(_)
            | Commands::Completion(_)
            | Commands::Sponsors(_)
            | Commands::Usage(_)
            | Commands::Util(_)
            | Commands::Version(_)
    ) {
        Arc::new(crate::settings::generated::settings::Settings::default())
    } else {
        Settings::try_get().wrap_err("Failed to load configuration")?
    };
    if !settings.terminal_progress {
        clx::osc::configure(settings.terminal_progress);
    }

    // CLI settings snapshot applied above; settings are built from snapshot
    match args.command {
        Commands::Agent(cmd) => cmd.run().await,
        Commands::Builtins(cmd) => cmd.run().await,
        Commands::Cache(cmd) => cmd.run().await,
        Commands::Check(cmd) => cmd.run().await,
        Commands::Completion(cmd) => cmd.run().await,
        Commands::Config(cmd) => cmd.run().await,
        Commands::Fix(cmd) => cmd.hook.run("fix").await,
        Commands::Generate(_) => unreachable!("removed command handled after parsing"),
        Commands::Init(cmd) => cmd.run().await,
        Commands::Install(cmd) => cmd.run().await,
        Commands::Lsp(cmd) => cmd.run().await,
        Commands::Mcp(cmd) => cmd.run().await,
        Commands::Migrate(cmd) => cmd.run().await,
        Commands::Read(_) => unreachable!("hk read is served before logging starts"),
        Commands::Run(cmd) => cmd.run().await,
        Commands::Sponsors(cmd) => cmd.run().await,
        Commands::Uninstall(cmd) => cmd.run().await,
        Commands::Usage(cmd) => cmd.run().await,
        Commands::Util(cmd) => cmd.run().await,
        Commands::Validate(cmd) => cmd.run().await,
        Commands::Version(cmd) => cmd.run().await,
        Commands::Test(cmd) => cmd.run().await,
    }?;
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subcommands_are_sorted() {
        fn assert_sorted(cmd: &usage_rs::spec::CommandMeta<'_>) {
            let names: Vec<_> = cmd
                .subcommands
                .iter()
                .map(|subcommand| subcommand.cmd.name)
                .collect();
            let mut sorted = names.clone();
            sorted.sort();
            assert_eq!(
                names, sorted,
                "subcommands below {} are not sorted",
                cmd.cmd.name
            );
            for subcmd in cmd.subcommands {
                assert_sorted(subcmd);
            }
        }
        assert_sorted(Cli::spec().root);
    }
}
