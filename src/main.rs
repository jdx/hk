#[macro_use]
extern crate log;
use std::{
    ffi::OsString,
    io::{self, Write},
    panic,
    process::ExitCode,
    thread,
    time::Duration,
};

pub use jdx_err::Result;

mod baseline;
mod builtins;
mod cache;
mod cli;
mod config;
mod diagnostics;
mod diff;
mod env;
mod error;
mod error_report;
mod experimental;
mod file_rw_locks;
mod file_type;
mod git;
mod git_attributes;
mod git_index;
mod git_util;
mod glob;
mod hash;
mod hook;
mod hook_options;
mod lint;
mod logger;
mod merge;
mod mise_env;
mod output_file;
mod par;
mod passed_checks;
mod pkl_git;
mod pkl_modules;
mod plan;
mod sandbox;
mod settings;
mod shutdown;
mod stage_queue;
mod stash_journal;
mod stash_lock;
mod step;
mod step_context;
mod step_depends;
mod step_group;
mod step_job;
mod step_locks;
mod step_test;
mod structured_output;
mod suggest;
mod tera;
mod test_runner;
mod timings;
mod trace;
mod ui;
mod version;

#[cfg(unix)]
use tokio::signal;
#[cfg(unix)]
use tokio::signal::unix::SignalKind;

// pklr's config evaluation is allocation-heavy; mimalloc evaluates hk's own
// config about a third faster than the system allocator.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // Before anything else: the launcher must still have a single thread.
    sandbox::maybe_exec_launcher();
    #[cfg(unix)]
    make_output_blocking();
    let result = run_main();
    error_report::renderer().handle_exit(result)
}

fn run_main() -> Result<()> {
    if is_bare_builtins_invocation(std::env::args_os().skip(1)) {
        return write_builtins(io::stdout().lock());
    }
    let worker_threads = runtime_worker_threads(
        thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
    );
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .worker_threads(worker_threads)
        .build()?
        .block_on(async_main())
}

/// Clear `O_NONBLOCK` on stdout and stderr.
///
/// The flag belongs to the open file, not to this process, so whoever shares it can set it
/// under us: `ssh` does on pipes, and `git push` starts `ssh` before the `pre-push` hook. A
/// write to a full pipe then fails with `EAGAIN` instead of waiting for the reader, which
/// panics the print macros, and the steps that inherit these fds fail the same way. Clearing
/// it, rather than retrying our own writes, covers those steps too. It is left cleared, since
/// hk exits from too many places to restore it reliably.
#[cfg(unix)]
fn make_output_blocking() {
    for fd in [libc::STDOUT_FILENO, libc::STDERR_FILENO] {
        // SAFETY: reading and setting status flags has no memory-safety preconditions, and
        // fails harmlessly on a closed fd.
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            if flags != -1 && flags & libc::O_NONBLOCK != 0 {
                libc::fcntl(fd, libc::F_SETFL, flags & !libc::O_NONBLOCK);
            }
        }
    }
}

fn is_bare_builtins_invocation(mut args: impl Iterator<Item = OsString>) -> bool {
    args.next().is_some_and(|arg| arg == "builtins") && args.next().is_none()
}

fn write_builtins(mut writer: impl Write) -> Result<()> {
    for builtin in builtins::BUILTINS {
        if let Err(err) = writeln!(writer, "{builtin}") {
            if err.kind() == io::ErrorKind::BrokenPipe {
                return Ok(());
            }
            return Err(err.into());
        }
    }
    Ok(())
}

async fn async_main() -> Result<()> {
    #[cfg(unix)]
    handle_epipe();
    clx::progress::set_interval(Duration::from_millis(200));
    handle_panic();
    let result = cli::run().await;
    clx::progress::flush();
    // Stopped by SIGINT, SIGTERM or SIGHUP: leave as a process killed by it would
    if let Some(code) = shutdown::exit_code() {
        std::process::exit(code);
    }
    match result {
        Ok(Some(status)) => std::process::exit(status.code().unwrap_or(1)),
        Ok(None) => Ok(()),
        // The hook already logged this error (with its cause chain).
        Err(_) if hook::ERROR_REPORTED.load(std::sync::atomic::Ordering::Relaxed) => {
            std::process::exit(1)
        }
        Err(e) if !log::log_enabled!(log::Level::Debug) => friendly_error(e),
        Err(e) => Err(e),
    }
}

fn runtime_worker_threads(available_parallelism: usize) -> usize {
    available_parallelism.clamp(1, 16)
}

/// Suppress the error report for ScriptFailed errors.
/// The output_by_step summary in hook.rs already displayed per-step output,
/// so we just need a clean exit without the full error chain.
fn friendly_error(e: jdx_err::Report) -> Result<()> {
    if let Some(ensembler::Error::ScriptFailed(err)) =
        e.chain().find_map(|e| e.downcast_ref::<ensembler::Error>())
    {
        output_file::write_failed_command(&err.3);
        std::process::exit(err.3.status.code().unwrap_or(1));
    }
    Err(e)
}

#[cfg(unix)]
fn handle_epipe() {
    let mut pipe_stream = signal::unix::signal(SignalKind::pipe()).unwrap();
    tokio::spawn(async move {
        pipe_stream.recv().await;
        debug!("received SIGPIPE");
    });
}

fn handle_panic() {
    jdx_err::PanicHook::new()
        .app("hk", env!("CARGO_PKG_VERSION"))
        .issues_url("https://github.com/jdx/hk/issues")
        .on_panic(clx::progress::flush)
        .install();
    let jdx_panic = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        // `print!`/`eprint!` panic when the reader has gone away (`hk --version | true`, a
        // cancelled completion). Release builds abort on panic, so without this every closed
        // pipe dumps core. Leave the way a process killed by SIGPIPE would instead, and before
        // flushing progress, which would write to the same closed pipe.
        if panic_info
            .payload_as_str()
            .is_some_and(is_broken_pipe_print)
        {
            exit_on_broken_pipe();
        }
        jdx_panic(panic_info);
    }));
}

/// Whether a panic message is std's report of a print macro writing to a closed pipe.
///
/// Compared against the rendered OS errors rather than a literal, because that text comes
/// from the platform's `strerror` and differs between platforms.
fn is_broken_pipe_print(message: &str) -> bool {
    let Some(error) = ["failed printing to stdout: ", "failed printing to stderr: "]
        .iter()
        .find_map(|prefix| message.strip_prefix(prefix))
    else {
        return false;
    };
    broken_pipe_errors().any(|broken_pipe| error == broken_pipe.to_string())
}

/// The OS errors a write to a closed pipe fails with, as std renders them in a print panic.
fn broken_pipe_errors() -> impl Iterator<Item = io::Error> {
    #[cfg(unix)]
    let codes = [libc::EPIPE];
    // ERROR_BROKEN_PIPE, which a write to an anonymous pipe whose reader closed reports, and
    // ERROR_NO_DATA, for a named pipe being closed. std maps both to `ErrorKind::BrokenPipe`.
    #[cfg(windows)]
    let codes = [109, 232];
    codes.into_iter().map(io::Error::from_raw_os_error)
}

/// Terminate as if killed by SIGPIPE: no panic report, no core dump, and a status (141 in a
/// shell) that does not read as success, since a check may have been failing when the pipe
/// closed.
fn exit_on_broken_pipe() -> ! {
    #[cfg(unix)]
    // SAFETY: restoring the default disposition and raising a signal on the current process
    // have no memory-safety preconditions.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
        libc::raise(libc::SIGPIPE);
    }
    std::process::exit(128 + 13);
}

#[cfg(test)]
mod tests {
    use super::{
        broken_pipe_errors, is_bare_builtins_invocation, is_broken_pipe_print,
        runtime_worker_threads, write_builtins,
    };
    use std::ffi::OsString;
    use std::io::{self, Write};

    #[test]
    fn bare_builtins_can_skip_runtime_and_command_tree_setup() {
        assert!(is_bare_builtins_invocation(
            ["builtins"].into_iter().map(OsString::from)
        ));
        assert!(!is_bare_builtins_invocation(
            ["builtins", "--quiet"].into_iter().map(OsString::from)
        ));
    }

    struct FailingWriter(io::ErrorKind);

    impl Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(self.0))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn bare_builtins_treats_broken_pipe_as_success() {
        write_builtins(FailingWriter(io::ErrorKind::BrokenPipe)).unwrap();
        assert!(write_builtins(FailingWriter(io::ErrorKind::Other)).is_err());
    }

    #[test]
    fn recognizes_only_broken_pipe_print_panics() {
        #[cfg(unix)]
        let expected_codes = vec![libc::EPIPE];
        #[cfg(windows)]
        let expected_codes = vec![109, 232];
        let codes: Vec<_> = broken_pipe_errors()
            .map(|error| error.raw_os_error().unwrap())
            .collect();
        assert_eq!(codes, expected_codes);
        for broken_pipe in broken_pipe_errors() {
            assert_eq!(broken_pipe.kind(), io::ErrorKind::BrokenPipe);
            assert!(is_broken_pipe_print(&format!(
                "failed printing to stdout: {broken_pipe}"
            )));
            assert!(is_broken_pipe_print(&format!(
                "failed printing to stderr: {broken_pipe}"
            )));
            assert!(!is_broken_pipe_print(&format!("{broken_pipe}")));
        }
        let other = io::Error::from_raw_os_error(28);
        assert!(!is_broken_pipe_print(&format!(
            "failed printing to stdout: {other}"
        )));
    }

    #[test]
    fn runtime_workers_are_bounded() {
        assert_eq!(runtime_worker_threads(0), 1);
        assert_eq!(runtime_worker_threads(4), 4);
        assert_eq!(runtime_worker_threads(32), 16);
    }
}
