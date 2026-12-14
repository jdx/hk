//! Running `hk check` for the language server: one subprocess per request,
//! read as a stream of JSONL events, and stopped when it is superseded.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};

use serde_json::Value;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, BufReader},
    process::Command,
};
use tokio_util::sync::CancellationToken;

/// How long a superseded or cancelled run gets to stop its steps before it is killed.
const STOP_GRACE: Duration = Duration::from_secs(5);

/// How long to keep reading output after hk has exited, in case a step that
/// outlived it still holds the pipe open.
const DRAIN_GRACE: Duration = Duration::from_secs(2);

/// Most bytes of hk's stderr kept to explain a run that produced no result.
const MAX_STDERR_BYTES: usize = 64 * 1024;

/// How a run of `hk check` ended.
pub(super) enum Outcome {
    /// hk finished and wrote its result: the `run_completed` event's data.
    Completed(Value),
    /// The run was superseded or cancelled and stopped.
    Cancelled,
    /// hk could not run, or exited without a result, usually because its
    /// configuration failed to load.
    Failed(String),
}

/// The `hk` arguments that check `file` (absolute) with the check hook,
/// running only check commands, never fixes. Nothing is stashed, so steps
/// read the saved file and other files' unstaged changes stay in place, and
/// a failing step does not stop the others, whose findings and patches the
/// editor needs too.
pub(super) fn check_args(
    profiles: &[OsString],
    file: &Path,
    check_diff_only: bool,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = profiles.to_vec();
    args.extend(
        [
            "--no-progress",
            "check",
            "--check",
            "--no-stage",
            "--stash",
            "none",
            "--no-fail-fast",
            "--format",
            "jsonl",
        ]
        .into_iter()
        .map(OsString::from),
    );
    if check_diff_only {
        args.push("--check-diff-only".into());
    }
    args.push("--".into());
    args.push(file.into());
    args
}

/// The `hk` executable to run: this one.
fn hk_executable() -> std::io::Result<PathBuf> {
    std::env::current_exe()
}

/// Run hk with `args` in `dir`, calling `on_event` with each JSONL event's
/// name and data as it arrives, until it exits or `cancel` fires. `config`,
/// when given, is passed as `HK_FILE`, so a relative `HK_FILE` the server was
/// started with does not resolve differently from `dir`.
pub(super) async fn run_hk(
    dir: &Path,
    config: Option<&Path>,
    args: &[OsString],
    cancel: &CancellationToken,
    mut on_event: impl FnMut(&str, &Value),
) -> Outcome {
    let executable = match hk_executable() {
        Ok(executable) => executable,
        Err(err) => return Outcome::Failed(format!("failed to locate the hk executable: {err}")),
    };
    let mut command = Command::new(executable);
    command
        .current_dir(dir)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    if let Some(config) = config {
        command.env("HK_FILE", config);
    }
    // Its own process group, so a run that does not stop can be killed with its steps.
    #[cfg(unix)]
    command.process_group(0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(err) => return Outcome::Failed(format!("failed to start hk: {err}")),
    };
    let mut stdout = BufReader::new(child.stdout.take().unwrap()).lines();
    let stderr = child.stderr.take().unwrap();
    // Read stderr to the end, so hk never writes to a closed pipe, but keep
    // only the start of it.
    let stderr_task = tokio::spawn(async move {
        let mut stderr = stderr;
        let mut kept = Vec::new();
        let mut buffer = [0_u8; 8192];
        while let Ok(count) = stderr.read(&mut buffer).await {
            if count == 0 {
                break;
            }
            let room = MAX_STDERR_BYTES.saturating_sub(kept.len());
            kept.extend_from_slice(&buffer[..count.min(room)]);
        }
        String::from_utf8_lossy(&kept).into_owned()
    });
    // A process that outlives hk can hold its stderr open; stop reading when
    // this run ends, whichever way it does.
    let _stop_stderr = AbortOnDrop(stderr_task.abort_handle());
    let mut result = None;
    let mut handle_line = |line: &str| {
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            return;
        };
        let (Some(name), Some(data)) = (event["event"].as_str(), event.get("data")) else {
            return;
        };
        if name == "run_completed" {
            result = Some(data.clone());
        }
        on_event(name, data);
    };
    let mut exited = false;
    loop {
        tokio::select! {
            line = stdout.next_line() => match line {
                Ok(Some(line)) => handle_line(&line),
                Ok(None) | Err(_) => break,
            },
            _ = child.wait(), if !exited => exited = true,
            _ = cancel.cancelled() => {
                let _ = super::super::mcp::stop_child(&mut child, STOP_GRACE).await;
                return Outcome::Cancelled;
            }
        }
        if exited {
            // Read what hk wrote before it exited, but do not wait on a pipe
            // that a step outliving hk keeps open.
            let _ = tokio::time::timeout(DRAIN_GRACE, async {
                while let Ok(Some(line)) = stdout.next_line().await {
                    handle_line(&line);
                }
            })
            .await;
            break;
        }
    }
    let status = tokio::select! {
        status = child.wait() => status,
        _ = cancel.cancelled() => {
            let _ = super::super::mcp::stop_child(&mut child, STOP_GRACE).await;
            return Outcome::Cancelled;
        }
    };
    if let Some(result) = result {
        // A run that failed before any step started, such as one whose
        // configuration does not load, says why in `failure`.
        let no_steps = result["steps"].as_array().is_none_or(Vec::is_empty);
        if no_steps && let Some(failure) = result["failure"].as_str() {
            return Outcome::Failed(failure.to_string());
        }
        return Outcome::Completed(result);
    }
    let stderr = tokio::time::timeout(DRAIN_GRACE, stderr_task)
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_default();
    let reason = first_paragraph(&stderr).unwrap_or_else(|| match status {
        Ok(status) => format!("hk exited ({status}) without a result"),
        Err(err) => format!("failed to wait for hk: {err}"),
    });
    Outcome::Failed(reason)
}

/// Aborts a task when dropped.
struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// The first blank-line-separated paragraph of `text`, without terminal colors.
fn first_paragraph(text: &str) -> Option<String> {
    let text = console::strip_ansi_codes(text);
    let paragraph = text.trim().split("\n\n").next()?.trim();
    (!paragraph.is_empty()).then(|| paragraph.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_args_never_fix_and_end_options_before_the_file() {
        let args = check_args(&["--slow".into()], Path::new("/p/-odd name.rs"), false);
        assert_eq!(
            args,
            [
                "--slow",
                "--no-progress",
                "check",
                "--check",
                "--no-stage",
                "--stash",
                "none",
                "--no-fail-fast",
                "--format",
                "jsonl",
                "--",
                "/p/-odd name.rs"
            ]
            .map(OsString::from)
        );
        let args = check_args(&[], Path::new("/p/a.rs"), true);
        assert!(args.contains(&OsString::from("--check-diff-only")));
    }

    #[test]
    fn first_paragraph_strips_colors() {
        assert_eq!(
            first_paragraph("\n\x1b[31mError\x1b[0m: bad config\nmore\n\ndetail").as_deref(),
            Some("Error: bad config\nmore")
        );
        assert_eq!(first_paragraph("  \n"), None);
    }
}
