//! `hk lsp`: a Language Server Protocol server over stdio that reports the
//! diagnostics of the project's `check` hook and formats files with its
//! steps' `check_diff` patches.
//!
//! Each check is a separate `hk check` process, as `hk mcp` runs them, so a
//! changed `hk.pkl` is read by the next run, and a run that is superseded can
//! be stopped with its steps. Steps read files from disk, so only saved
//! content is checked.

mod convert;
mod run;

use std::{
    collections::{HashMap, HashSet},
    ffi::OsString,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    time::Duration,
};

use indexmap::IndexMap;
use lsp_server::{Connection, ErrorCode, Message, Notification, Request, RequestId, Response};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::{Result, config::Config, settings::Settings};
use convert::Encoding;
use run::Outcome;

/// Run a language server that shows hk's diagnostics in an editor (experimental)
///
/// Speaks the Language Server Protocol on standard input and output. When a
/// file is opened or saved, the server runs the check commands of the `check`
/// hook's steps that select that file, as `hk check <file>` would, and
/// publishes the findings of steps that set `diagnostic_format`. A failing step
/// without a `diagnostic_format` shows as one diagnostic on the first line,
/// with the step's output. Formatting a file returns the edits of the
/// `check_diff` patches of the steps that select it; the server never writes
/// files.
///
/// Only saved content is checked or formatted, because steps read files from
/// disk. Steps in the `slow` profile are skipped unless that profile is
/// enabled: by `--slow` or `--profile slow`, or by `HK_PROFILE` or the
/// `profiles` setting. The project is found from each file's directory,
/// as hk finds `hk.pkl` from the current directory, and changes to `.pkl` files
/// re-check the open files.
#[derive(usage_rs::Args)]
pub struct Lsp {
    /// Accepted and ignored: standard input and output is the only transport.
    /// Some editor clients pass it when they start a server
    #[usage(long)]
    stdio: bool,
}

impl Lsp {
    pub async fn run(self) -> Result<()> {
        let _ = self.stdio;
        let (profiles, slow) = Settings::cli_profiles();
        let mut profile_args: Vec<OsString> = Vec::new();
        for profile in profiles {
            profile_args.push("--profile".into());
            profile_args.push(profile.into());
        }
        if slow {
            profile_args.push("--slow".into());
        }
        let runtime = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            let (connection, io_threads) = Connection::stdio();
            serve(connection, runtime, profile_args)?;
            io_threads.join()?;
            Ok(())
        })
        .await?
    }
}

/// Run the server on `connection` until the client asks it to exit.
fn serve(
    connection: Connection,
    runtime: tokio::runtime::Handle,
    profile_args: Vec<OsString>,
) -> Result<()> {
    let (id, params) = connection.initialize_start()?;
    let encoding = Encoding::negotiate(&params);
    let watch_files =
        params["capabilities"]["workspace"]["didChangeWatchedFiles"]["dynamicRegistration"]
            .as_bool()
            .unwrap_or(false);
    let versioned_edits = params["capabilities"]["workspace"]["workspaceEdit"]["documentChanges"]
        .as_bool()
        .unwrap_or(false);
    let resolve_code_actions =
        params["capabilities"]["textDocument"]["codeAction"]["resolveSupport"]["properties"]
            .as_array()
            .is_some_and(|properties| properties.iter().any(|p| p == "edit"));
    connection.initialize_finish(
        id,
        json!({
            "capabilities": {
                "positionEncoding": encoding.name(),
                "textDocumentSync": {
                    "openClose": true,
                    "change": 1,
                    "save": {"includeText": false},
                },
                "documentFormattingProvider": true,
                "codeActionProvider": {
                    "codeActionKinds": [FIX_ALL_KIND],
                    "resolveProvider": resolve_code_actions,
                },
            },
            "serverInfo": {"name": "hk", "version": env!("CARGO_PKG_VERSION")},
        }),
    )?;
    let connection = Arc::new(connection);
    let server = Server {
        inner: Arc::new(Inner {
            connection: connection.clone(),
            encoding,
            versioned_edits,
            profile_args,
            state: Mutex::new(State::default()),
            active_runs: (Mutex::new(0), Condvar::new()),
        }),
        runtime,
        resolve_code_actions,
    };
    server.inner.log(
        3,
        &format!(
            "{} is experimental: its behavior may change in a minor release",
            crate::experimental::LSP.what
        ),
    );
    if watch_files {
        // Re-check open files when any Pkl file changes, since `hk.pkl` can
        // import others.
        server.inner.send(Message::Request(Request::new(
            RequestId::from("hk/watch-config".to_string()),
            "client/registerCapability".into(),
            json!({"registrations": [{
                "id": "hk/watch-config",
                "method": "workspace/didChangeWatchedFiles",
                "registerOptions": {"watchers": [{"globPattern": "**/*.pkl"}]},
            }]}),
        )));
    }
    for message in &connection.receiver {
        match message {
            Message::Request(request) => {
                if connection.handle_shutdown(&request)? {
                    break;
                }
                server.on_request(request);
            }
            Message::Notification(notification) => server.on_notification(notification),
            Message::Response(_) => {}
        }
    }
    server.inner.stop_all_runs();
    Ok(())
}

/// The code action kind of applying every step's `check_diff` patch.
const FIX_ALL_KIND: &str = "source.fixAll.hk";

/// How long shutdown waits for stopped runs to exit.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(10);

struct Server {
    inner: Arc<Inner>,
    runtime: tokio::runtime::Handle,
    resolve_code_actions: bool,
}

/// How many times a check runs when the file keeps changing on disk under it.
const MAX_CHECK_ATTEMPTS: usize = 3;

/// What the message loop and the running checks share.
struct Inner {
    connection: Arc<Connection>,
    encoding: Encoding,
    /// Whether the client takes a versioned `documentChanges` edit, which it
    /// refuses to apply to a newer version of the document.
    versioned_edits: bool,
    /// `--profile` and `--slow` as `hk lsp` was given them, for each run.
    profile_args: Vec<OsString>,
    state: Mutex<State>,
    /// Runs still going, and a signal when one ends, so shutdown can wait
    /// for them to stop their steps.
    active_runs: (Mutex<usize>, Condvar),
}

#[derive(Default)]
struct State {
    documents: HashMap<String, Document>,
    /// Numbers checks, so a superseded check's late results are dropped.
    next_generation: u64,
    /// Cancellation of formatting and code action requests still running.
    requests: HashMap<RequestId, CancellationToken>,
    /// Errors already shown to the user, shown once each.
    shown_errors: HashSet<String>,
}

struct Document {
    path: PathBuf,
    text: String,
    version: i64,
    /// The check running for this document: its generation and cancellation.
    check: Option<(u64, CancellationToken)>,
    /// The diagnostics last published, by step.
    diagnostics: IndexMap<String, Vec<Value>>,
}

/// Where a file's checks run.
struct Project {
    /// Where `hk.pkl` is; hk runs from here.
    root: PathBuf,
    /// The git work tree root hk changes to, which diagnostic and patch paths
    /// are relative to.
    base: PathBuf,
    /// The configuration file found, passed to hk when the server was started
    /// with `HK_FILE`, which may be relative to another directory.
    config: Option<PathBuf>,
}

impl Project {
    fn of(file: &Path) -> Option<Project> {
        let (config, root) = Config::project_config_and_root_from(file.parent()?)?;
        let root = root.canonicalize().unwrap_or(root);
        let config = crate::env::HK_FILE
            .is_some()
            .then(|| config.canonicalize().unwrap_or(config));
        let base = xx::file::find_up(&root, &[".git"])
            .and_then(|git| git.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| root.clone());
        Some(Project { root, base, config })
    }
}

/// The path of a `file:` URI, canonicalized so it compares with the paths hk reports.
fn file_path(uri: &str) -> Option<PathBuf> {
    let path = url::Url::parse(uri).ok()?.to_file_path().ok()?;
    Some(path.canonicalize().unwrap_or(path))
}

impl Server {
    fn on_notification(&self, notification: Notification) {
        let params = &notification.params;
        let uri = params["textDocument"]["uri"].as_str().map(str::to_string);
        match notification.method.as_str() {
            "textDocument/didOpen" => {
                let Some(uri) = uri else { return };
                let Some(path) = file_path(&uri) else { return };
                let document = Document {
                    path,
                    text: params["textDocument"]["text"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    version: params["textDocument"]["version"].as_i64().unwrap_or(0),
                    check: None,
                    diagnostics: IndexMap::new(),
                };
                self.inner
                    .state
                    .lock()
                    .unwrap()
                    .documents
                    .insert(uri.clone(), document);
                self.check(&uri);
            }
            "textDocument/didChange" => {
                let Some(uri) = uri else { return };
                let mut state = self.inner.state.lock().unwrap();
                let Some(document) = state.documents.get_mut(&uri) else {
                    return;
                };
                if let Some(version) = params["textDocument"]["version"].as_i64() {
                    document.version = version;
                }
                // Full sync: the last change holds the whole text.
                if let Some(text) = params["contentChanges"]
                    .as_array()
                    .and_then(|changes| changes.last())
                    .and_then(|change| change["text"].as_str())
                {
                    document.text = text.to_string();
                }
            }
            "textDocument/didSave" => {
                let Some(uri) = uri else { return };
                if let Some(text) = params["text"].as_str()
                    && let Some(document) = self.inner.state.lock().unwrap().documents.get_mut(&uri)
                {
                    document.text = text.to_string();
                }
                if uri.ends_with(".pkl") {
                    self.check_all();
                } else {
                    self.check(&uri);
                }
            }
            "textDocument/didClose" => {
                let Some(uri) = uri else { return };
                let removed = self.inner.state.lock().unwrap().documents.remove(&uri);
                if let Some(Document {
                    check: Some((_, cancel)),
                    ..
                }) = removed
                {
                    cancel.cancel();
                }
                self.inner.publish(&uri, vec![]);
            }
            "workspace/didChangeWatchedFiles" => self.check_all(),
            "$/cancelRequest" => {
                let id = match &params["id"] {
                    Value::Number(n) => n.as_i64().map(|n| RequestId::from(n as i32)),
                    Value::String(s) => Some(RequestId::from(s.clone())),
                    _ => None,
                };
                if let Some(id) = id
                    && let Some(cancel) = self.inner.state.lock().unwrap().requests.get(&id)
                {
                    cancel.cancel();
                }
            }
            _ => {}
        }
    }

    fn on_request(&self, request: Request) {
        match request.method.as_str() {
            "textDocument/formatting" => {
                let uri = request.params["textDocument"]["uri"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                self.spawn_request(request.id, move |inner, cancel| async move {
                    let formatted = inner.format(&uri, &cancel).await?;
                    Ok(json!(formatted.map(|formatted| formatted.edits)))
                });
            }
            "textDocument/codeAction" => {
                let uri = request.params["textDocument"]["uri"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                let only: Vec<String> = request.params["context"]["only"]
                    .as_array()
                    .map(|kinds| {
                        kinds
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                let asked = only.iter().any(|kind| {
                    FIX_ALL_KIND == kind || FIX_ALL_KIND.starts_with(&format!("{kind}."))
                });
                if asked {
                    // Asked for by kind, as on save or from a source action
                    // menu: work out the edit now.
                    self.spawn_request(request.id, move |inner, cancel| async move {
                        // Errors, such as a buffer with unsaved changes, mean
                        // no action: code actions on save are asked for
                        // before the buffer is written, and an error there
                        // would interrupt every save.
                        Ok(match inner.format(&uri, &cancel).await {
                            Ok(Some(formatted)) if !formatted.edits.is_empty() => {
                                json!([inner.fix_all_action(&uri, Some(&formatted))])
                            }
                            _ => json!([]),
                        })
                    });
                } else if self.resolve_code_actions && only.is_empty() && self.is_checked(&uri) {
                    // Offered without its edit, which `codeAction/resolve`
                    // works out if the action is picked.
                    self.inner.respond(Response::new_ok(
                        request.id,
                        json!([self.inner.fix_all_action(&uri, None)]),
                    ));
                } else {
                    self.inner.respond(Response::new_ok(request.id, json!([])));
                }
            }
            "codeAction/resolve" => {
                let uri = request.params["data"]["uri"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
                self.spawn_request(request.id, move |inner, cancel| async move {
                    let formatted = inner.format(&uri, &cancel).await?.unwrap_or_default();
                    Ok(inner.fix_all_action(&uri, Some(&formatted)))
                });
            }
            _ => self.inner.respond(Response::new_err(
                request.id,
                ErrorCode::MethodNotFound as i32,
                format!("hk lsp does not support {}", request.method),
            )),
        }
    }

    /// Whether `uri` is an open file in an hk project.
    fn is_checked(&self, uri: &str) -> bool {
        let state = self.inner.state.lock().unwrap();
        state
            .documents
            .get(uri)
            .is_some_and(|document| Project::of(&document.path).is_some())
    }

    /// Answer `id` with what `handler` returns, without blocking the message
    /// loop. A `$/cancelRequest` for it fires the token `handler` is given.
    fn spawn_request<F, Fut>(&self, id: RequestId, handler: F)
    where
        F: FnOnce(Arc<Inner>, CancellationToken) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = std::result::Result<Value, ResponseError>> + Send,
    {
        let cancel = CancellationToken::new();
        self.inner
            .state
            .lock()
            .unwrap()
            .requests
            .insert(id.clone(), cancel.clone());
        let inner = self.inner.clone();
        let guard = RunGuard::new(inner.clone());
        self.runtime.spawn(async move {
            let _guard = guard;
            let result = handler(inner.clone(), cancel).await;
            inner.state.lock().unwrap().requests.remove(&id);
            inner.respond(match result {
                Ok(value) => Response::new_ok(id, value),
                Err(error) => Response::new_err(id, error.code as i32, error.message),
            });
        });
    }

    /// Check every open document again, after the configuration changed.
    fn check_all(&self) {
        let uris: Vec<String> = self
            .inner
            .state
            .lock()
            .unwrap()
            .documents
            .keys()
            .cloned()
            .collect();
        for uri in uris {
            self.check(&uri);
        }
    }

    /// Check the saved contents of `uri`, stopping a check of it still running.
    fn check(&self, uri: &str) {
        let (path, generation, cancel) = {
            let mut state = self.inner.state.lock().unwrap();
            state.next_generation += 1;
            let generation = state.next_generation;
            let Some(document) = state.documents.get_mut(uri) else {
                return;
            };
            let cancel = CancellationToken::new();
            if let Some((_, previous)) = document.check.replace((generation, cancel.clone())) {
                previous.cancel();
            }
            (document.path.clone(), generation, cancel)
        };
        let Some(project) = Project::of(&path) else {
            self.inner
                .finish_check(uri, generation, Some(IndexMap::new()));
            self.inner.log(
                4,
                &format!("{}: not in an hk project, not checked", path.display()),
            );
            return;
        };
        let inner = self.inner.clone();
        let uri = uri.to_string();
        let guard = RunGuard::new(inner.clone());
        self.runtime.spawn(async move {
            let _guard = guard;
            inner
                .run_check(&uri, &path, &project, generation, &cancel)
                .await;
        });
    }
}

/// The edits that format a document, and the version they were made for.
#[derive(Default)]
struct Formatted {
    edits: Vec<Value>,
    version: i64,
}

struct ResponseError {
    code: ErrorCode,
    message: String,
}

impl ResponseError {
    fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// Counts a run as active while it lives.
struct RunGuard(Arc<Inner>);

impl RunGuard {
    fn new(inner: Arc<Inner>) -> Self {
        *inner.active_runs.0.lock().unwrap() += 1;
        Self(inner)
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        let (count, ended) = &self.0.active_runs;
        *count.lock().unwrap() -= 1;
        ended.notify_all();
    }
}

impl Inner {
    /// The code action that applies every step's `check_diff` patch;
    /// `formatted` is `None` until it is resolved. A client that supports it
    /// gets an edit for the version formatted, which it does not apply to a
    /// newer one; other clients get plain changes.
    fn fix_all_action(&self, uri: &str, formatted: Option<&Formatted>) -> Value {
        let mut action = json!({
            "title": "Apply hk check_diff fixes",
            "kind": FIX_ALL_KIND,
            "data": {"uri": uri},
        });
        if let Some(Formatted { edits, version }) = formatted {
            action["edit"] = if self.versioned_edits {
                json!({"documentChanges": [{
                    "textDocument": {"uri": uri, "version": version},
                    "edits": edits,
                }]})
            } else {
                json!({"changes": {uri: edits}})
            };
        }
        action
    }

    fn send(&self, message: Message) {
        let _ = self.connection.sender.send(message);
    }

    fn respond(&self, response: Response) {
        self.send(Message::Response(response));
    }

    fn notify(&self, method: &str, params: Value) {
        self.send(Message::Notification(Notification::new(
            method.to_string(),
            params,
        )));
    }

    /// `window/logMessage`: 1 error, 2 warning, 3 info, 4 log.
    fn log(&self, kind: u8, message: &str) {
        self.notify(
            "window/logMessage",
            json!({"type": kind, "message": message}),
        );
    }

    fn publish(&self, uri: &str, diagnostics: Vec<Value>) {
        self.notify(
            "textDocument/publishDiagnostics",
            json!({"uri": uri, "diagnostics": diagnostics}),
        );
    }

    /// Stop every check and request, and wait a while for them to end.
    fn stop_all_runs(&self) {
        {
            let state = self.state.lock().unwrap();
            for document in state.documents.values() {
                if let Some((_, cancel)) = &document.check {
                    cancel.cancel();
                }
            }
            for cancel in state.requests.values() {
                cancel.cancel();
            }
        }
        let (count, ended) = &self.active_runs;
        let _ = ended.wait_timeout_while(count.lock().unwrap(), SHUTDOWN_GRACE, |count| *count > 0);
    }

    /// Replace the diagnostics of the steps in `update` and publish the
    /// document's diagnostics, if `generation` is still its latest check.
    /// `None` publishes what is there; an empty map clears every step.
    fn update_diagnostics(
        &self,
        uri: &str,
        generation: u64,
        update: IndexMap<String, Vec<Value>>,
        replace_all: bool,
    ) {
        let mut state = self.state.lock().unwrap();
        let Some(document) = state.documents.get_mut(uri) else {
            return;
        };
        if document.check.as_ref().map(|(g, _)| *g) != Some(generation) {
            return;
        }
        if replace_all {
            document.diagnostics = update;
        } else {
            document.diagnostics.extend(update);
        }
        let diagnostics = document.diagnostics.values().flatten().cloned().collect();
        // Published under the lock, so a newer check's results cannot be
        // overtaken by these.
        self.publish(uri, diagnostics);
    }

    /// End check `generation` of `uri`, publishing `diagnostics` (all steps)
    /// if given.
    /// How the error a check of a file in `project` failed with begins.
    fn check_error_prefix(project: &Project) -> String {
        format!("hk could not check files in {}: ", project.root.display())
    }

    /// Run `f` on the state if `generation` is still the latest check of
    /// `uri`, deciding and acting under one lock.
    fn if_current<R>(
        &self,
        uri: &str,
        generation: u64,
        f: impl FnOnce(&mut State) -> R,
    ) -> Option<R> {
        let mut state = self.state.lock().unwrap();
        let current = state
            .documents
            .get(uri)
            .is_some_and(|document| document.check.as_ref().map(|(g, _)| *g) == Some(generation));
        current.then(|| f(&mut state))
    }

    fn finish_check(
        &self,
        uri: &str,
        generation: u64,
        diagnostics: Option<IndexMap<String, Vec<Value>>>,
    ) {
        if let Some(diagnostics) = diagnostics {
            self.update_diagnostics(uri, generation, diagnostics, true);
        }
        let mut state = self.state.lock().unwrap();
        if let Some(document) = state.documents.get_mut(uri)
            && document.check.as_ref().map(|(g, _)| *g) == Some(generation)
        {
            document.check = None;
        }
    }

    /// The LSP diagnostics `step` (a step result) reports for `path`, or
    /// `None` when its status says nothing about the file yet. A failed step
    /// without findings in the file is reported from the `final` result,
    /// since only it carries the step's output.
    fn step_diagnostics(
        &self,
        step: &Value,
        path: &Path,
        project: &Project,
        text: &str,
        is_final: bool,
    ) -> Option<Vec<Value>> {
        let status = step["status"].as_str().unwrap_or_default();
        if !matches!(status, "passed" | "failed" | "skipped") {
            return None;
        }
        let mut diagnostics: Vec<Value> = step["diagnostics"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|diagnostic| convert::names_file(diagnostic, &project.base, path))
            .map(|diagnostic| convert::diagnostic(diagnostic, text, self.encoding))
            .collect();
        if status == "failed" && diagnostics.is_empty() {
            if !is_final {
                return None;
            }
            diagnostics.push(convert::failed_step(step, text, self.encoding));
        }
        Some(diagnostics)
    }

    async fn run_check(
        &self,
        uri: &str,
        path: &Path,
        project: &Project,
        generation: u64,
        cancel: &CancellationToken,
    ) {
        let args = run::check_args(&self.profile_args, path, false);
        // Positions are worked out from the saved contents the steps read.
        // When the file changes on disk while they run, without a save the
        // server hears of (another program wrote it), the findings are stale:
        // the file is checked again, a few times at most.
        let mut attempts = 0;
        let (outcome, checked, still_saved) = loop {
            attempts += 1;
            // An unreadable file gives no positions to map findings to, so
            // nothing is published for it.
            let bytes = std::fs::read(path).ok();
            let readable = bytes.is_some();
            let checked =
                String::from_utf8_lossy(bytes.as_deref().unwrap_or_default()).into_owned();
            let still_saved = move || bytes.is_some() && std::fs::read(path).ok() == bytes;
            let outcome = run::run_hk(
                &project.root,
                project.config.as_deref(),
                &args,
                cancel,
                |event, data| {
                    if event != "step_completed" || !still_saved() {
                        return;
                    }
                    let Some(name) = data["name"].as_str() else {
                        return;
                    };
                    if let Some(diagnostics) =
                        self.step_diagnostics(data, path, project, &checked, false)
                    {
                        let update = IndexMap::from([(name.to_string(), diagnostics)]);
                        self.update_diagnostics(uri, generation, update, false);
                    }
                },
            )
            .await;
            let changed = readable && matches!(outcome, Outcome::Completed(_)) && !still_saved();
            if !changed || attempts == MAX_CHECK_ATTEMPTS || cancel.is_cancelled() {
                break (outcome, checked, still_saved);
            }
        };
        let prefix = Self::check_error_prefix(project);
        match outcome {
            Outcome::Completed(result) => {
                // The project loads again, so a later failure is shown again;
                // a run that a newer check replaced says nothing about that.
                self.if_current(uri, generation, |state| {
                    state
                        .shown_errors
                        .retain(|message| !message.starts_with(&prefix));
                });
                if !still_saved() {
                    // Still changing after every attempt, or unreadable:
                    // clear what this check published for other contents.
                    // Only the latest check can, so a newer one keeps its own.
                    self.finish_check(uri, generation, Some(IndexMap::new()));
                    return;
                }
                let diagnostics = result["steps"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|step| {
                        let name = step["name"].as_str()?.to_string();
                        Some((
                            name,
                            self.step_diagnostics(step, path, project, &checked, true)?,
                        ))
                    })
                    .collect();
                self.finish_check(uri, generation, Some(diagnostics));
            }
            Outcome::Cancelled => {}
            Outcome::Failed(reason) => {
                // Usually the configuration failed to load, which every file
                // of the project hits, so the error names the project. A run
                // a later save or reload replaced says nothing about the
                // current state, so it shows nothing.
                let message = format!("{prefix}{reason}");
                let shown = self.if_current(uri, generation, |state| {
                    if state.shown_errors.insert(message.clone()) {
                        // Sent under the lock, so a newer check cannot
                        // clear the error before it is shown.
                        self.notify("window/showMessage", json!({"type": 1, "message": message}));
                    }
                });
                if shown.is_some() {
                    self.log(1, &message);
                    self.finish_check(uri, generation, Some(IndexMap::new()));
                }
            }
        }
    }

    /// The edits that apply the `check_diff` patches of the steps selecting
    /// `uri`, computed from its saved contents. `None` for a file outside any
    /// hk project. Refused when the editor's text differs from the saved file,
    /// so edits are never applied to contents they were not made for.
    async fn format(
        &self,
        uri: &str,
        cancel: &CancellationToken,
    ) -> std::result::Result<Option<Formatted>, ResponseError> {
        let (path, text, version) = {
            let state = self.state.lock().unwrap();
            let document = state.documents.get(uri).ok_or_else(|| {
                ResponseError::new(ErrorCode::InvalidParams, "the document is not open")
            })?;
            (
                document.path.clone(),
                document.text.clone(),
                document.version,
            )
        };
        let Some(project) = Project::of(&path) else {
            return Ok(None);
        };
        let saved = std::fs::read_to_string(&path).map_err(|err| {
            ResponseError::new(
                ErrorCode::RequestFailed,
                format!("failed to read {}: {err}", path.display()),
            )
        })?;
        if saved != text {
            return Err(ResponseError::new(
                ErrorCode::RequestFailed,
                "hk formats the saved file: save it, then format again",
            ));
        }
        let args = run::check_args(&self.profile_args, &path, true);
        let run = run::run_hk(
            &project.root,
            project.config.as_deref(),
            &args,
            cancel,
            |_, _| {},
        );
        let result = match run.await {
            Outcome::Completed(result) => result,
            Outcome::Cancelled => {
                return Err(ResponseError::new(
                    ErrorCode::RequestCanceled,
                    "the request was cancelled",
                ));
            }
            Outcome::Failed(reason) => {
                return Err(ResponseError::new(
                    ErrorCode::RequestFailed,
                    format!("hk could not run: {reason}"),
                ));
            }
        };
        let real_path = path.canonicalize().unwrap_or_else(|_| path.clone());
        let mut formatted = saved.clone();
        let mut failures = Vec::new();
        for step in result["steps"].as_array().into_iter().flatten() {
            let name = step["name"].as_str().unwrap_or("step");
            let patches = step["patches"].as_array().map_or(&[][..], Vec::as_slice);
            // `check_diff` exits non-zero when it prints a patch; failing
            // without one means it could not format the file, such as one
            // it cannot parse. Other steps' patches still apply, and the
            // failure of a step with `allow_failure` is not reported.
            let allowed = step["failure_allowed"].as_bool().unwrap_or(false);
            if step["status"] == "failed" && patches.is_empty() && !allowed {
                let output = step["output"].as_str().unwrap_or_default().trim();
                let mut message = format!("hk: step `{name}` failed without a patch");
                if !output.is_empty() {
                    message.push_str(": ");
                    message.extend(output.chars().take(2000));
                }
                self.log(2, &message);
                failures.push(message);
                continue;
            }
            // Each patch is read in the directory its `check_diff` ran in.
            for patch in patches {
                let dir = project.base.join(patch["dir"].as_str().unwrap_or_default());
                let dir = dir.canonicalize().unwrap_or(dir);
                let text = patch["patch"].as_str().unwrap_or_default();
                match crate::step::patch_file_in_memory(text, &dir, &real_path, &formatted) {
                    Ok(Some(patched)) => formatted = patched,
                    Ok(None) => {}
                    Err(reason) => self.log(
                        2,
                        &format!("{name}: its check_diff output was not applied: {reason}"),
                    ),
                }
            }
        }
        // The edits are for the text the request was made on.
        let unchanged = {
            let state = self.state.lock().unwrap();
            state
                .documents
                .get(uri)
                .is_some_and(|document| document.version == version && document.text == text)
        };
        if !unchanged || std::fs::read_to_string(&path).ok().as_deref() != Some(saved.as_str()) {
            return Err(ResponseError::new(
                ErrorCode::ContentModified,
                "the file changed while hk was formatting it",
            ));
        }
        // With nothing to apply, a failed formatter is the answer, not a
        // file that is already formatted.
        if formatted == saved && !failures.is_empty() {
            return Err(ResponseError::new(
                ErrorCode::RequestFailed,
                failures.join("\n"),
            ));
        }
        Ok(Some(Formatted {
            edits: convert::text_edits(&saved, &formatted, self.encoding),
            version,
        }))
    }
}
