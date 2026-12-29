//! A findings baseline: the findings a project already has, recorded in a
//! committed file so that `hk check` fails only on findings that are not in it.
//!
//! A finding is matched by its step, its file, its rule and the first line of
//! its message, never by its line or column, so code that moves keeps matching.
//! The file holds how many findings share each key; a run that finds more of
//! them than that has new ones.
//!
//! Only a step with a `diagnostic_format` whose `check` command runs in a check
//! run is matched (see `Step::baseline_applies`). A job of such a step that
//! exits non-zero passes when hk parsed at least one finding from its output,
//! the parse was clean and every finding is in the baseline. Anything else
//! keeps failing as it did without a baseline.

use crate::Result;
use crate::diagnostics::{Diagnostic, uri};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The version of the file format written by this hk.
const VERSION: u32 = 1;

/// What a check run does with the baseline file.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    /// Pass a check whose failure is only findings the baseline holds.
    #[default]
    Check,
    /// Accept every finding, then record this run's findings in the file.
    Update,
    /// Match as in `Check`, then drop entries this run no longer finds.
    Prune,
    /// Ignore the baseline file.
    Off,
}

/// What a finding is matched by. Line and column are left out so a finding
/// that moves keeps matching.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Key {
    pub step: String,
    /// Relative to the repository root, with `/` separators.
    pub path: Option<String>,
    pub rule: Option<String>,
    /// The first non-blank line of the message, trimmed.
    pub message: String,
}

impl Key {
    /// The key of `diagnostic`, or `None` when its file is outside the
    /// repository, which a committed baseline cannot name.
    pub fn of(diagnostic: &Diagnostic) -> Option<Key> {
        let path = match &diagnostic.path {
            Some(path) => Some(repo_path(path)?),
            None => None,
        };
        Some(Key {
            step: diagnostic.step.clone(),
            path,
            rule: diagnostic.rule.clone(),
            message: first_line(&diagnostic.message).to_string(),
        })
    }

    fn render(&self, count: usize) -> String {
        #[derive(Serialize)]
        struct Line<'a> {
            step: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            path: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            rule: Option<&'a str>,
            message: &'a str,
            #[serde(skip_serializing_if = "is_one")]
            count: usize,
        }
        serde_json::to_string(&Line {
            step: &self.step,
            path: self.path.as_deref(),
            rule: self.rule.as_deref(),
            message: &self.message,
            count,
        })
        .expect("a baseline entry serializes")
    }
}

fn is_one(count: &usize) -> bool {
    *count == 1
}

fn one() -> usize {
    1
}

fn first_line(message: &str) -> &str {
    message
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("")
}

/// `path` relative to the repository root with `/` separators, or `None` for
/// a path outside it: absolute, or relative with more `..` than directories
/// before them (`../shared/a.py`).
fn repo_path(path: &str) -> Option<String> {
    let as_path = Path::new(path);
    let mut path = if as_path.is_absolute() {
        uri::repo_relative(as_path)?.to_string_lossy().into_owned()
    } else {
        path.to_string()
    };
    if cfg!(windows) {
        path = path.replace('\\', "/");
    }
    let mut rest = path.as_str();
    while let Some(stripped) = rest.strip_prefix("./") {
        rest = stripped;
    }
    let mut depth = 0usize;
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." => depth = depth.checked_sub(1)?,
            _ => depth += 1,
        }
    }
    Some(rest.to_string())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileEntry {
    step: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    rule: Option<String>,
    message: String,
    #[serde(default = "one")]
    count: usize,
}

#[derive(Deserialize)]
struct File {
    version: u32,
    #[serde(default)]
    findings: Vec<FileEntry>,
}

/// The recorded findings: how many of each key a run may report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Baseline {
    pub entries: BTreeMap<Key, usize>,
}

impl Baseline {
    pub fn parse(text: &str) -> Result<Self> {
        let file: File = serde_json::from_str(text)?;
        if file.version != VERSION {
            jdx_err::bail!(
                "unsupported baseline version {} (this hk reads version {VERSION})",
                file.version
            );
        }
        let mut entries = BTreeMap::new();
        for entry in file.findings.into_iter().filter(|entry| entry.count > 0) {
            let key = Key {
                step: entry.step,
                path: entry.path,
                rule: entry.rule,
                message: entry.message,
            };
            let count: &mut usize = entries.entry(key).or_default();
            *count = count
                .checked_add(entry.count)
                .ok_or_else(|| jdx_err::err!("finding counts are too large"))?;
        }
        let baseline = Self { entries };
        baseline
            .entries
            .values()
            .try_fold(0usize, |sum, count| sum.checked_add(*count))
            .ok_or_else(|| jdx_err::err!("finding counts are too large"))?;
        Ok(baseline)
    }

    /// The file's text: sorted, one finding per line, no timestamps.
    pub fn render(&self) -> String {
        let mut out = format!("{{\n  \"version\": {VERSION},\n  \"findings\": [");
        let lines = self
            .entries
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(key, count)| format!("\n    {}", key.render(*count)))
            .collect::<Vec<_>>();
        if lines.is_empty() {
            out.push_str("]\n}\n");
        } else {
            out.push_str(&lines.join(","));
            out.push_str("\n  ]\n}\n");
        }
        out
    }

    /// The baseline at `path`, or `None` when there is no file.
    pub fn load(path: &Path) -> Result<Option<Self>> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text)
                .map(Some)
                .map_err(|err| jdx_err::err!("failed to read baseline {}: {err}", path.display())),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(jdx_err::err!(
                "failed to read baseline {}: {err}",
                path.display()
            )),
        }
    }

    /// Write the file whole or not at all: the text goes to a temporary
    /// file next to the baseline, which then replaces it. A symlink is
    /// written through, and an existing file keeps its permissions.
    pub fn write(&self, path: &Path) -> Result<()> {
        use std::io::Write;
        self.entries
            .values()
            .try_fold(0usize, |sum, count| sum.checked_add(*count))
            .ok_or_else(|| {
                jdx_err::err!(
                    "failed to write baseline {}: finding counts are too large",
                    path.display()
                )
            })?;
        let write = || -> std::io::Result<()> {
            let target = write_target(path)?;
            let dir = match target.parent().filter(|p| !p.as_os_str().is_empty()) {
                Some(parent) => {
                    std::fs::create_dir_all(parent)?;
                    parent
                }
                None => Path::new("."),
            };
            #[cfg_attr(not(unix), allow(unused_mut))]
            let mut builder = tempfile::Builder::new();
            // tempfile creates files owner-only; a new baseline gets the
            // umask's mode instead, as `std::fs::write` would give it, and
            // an existing one keeps its mode. (On Windows the only
            // permission is read-only, which would keep the replace from
            // working, so none is copied.)
            #[cfg(unix)]
            let existing = {
                use std::os::unix::fs::PermissionsExt;
                builder.permissions(std::fs::Permissions::from_mode(0o666));
                std::fs::metadata(&target)
                    .ok()
                    .map(|meta| meta.permissions())
            };
            let mut file = builder.tempfile_in(dir)?;
            #[cfg(unix)]
            if let Some(permissions) = existing {
                file.as_file().set_permissions(permissions)?;
            }
            file.write_all(self.render().as_bytes())?;
            file.as_file().sync_all()?;
            // On Windows a scanner can hold the old file open for a moment;
            // the replace is retried then. A failed rename drops the
            // temporary file.
            let temp = file.into_temp_path();
            crate::cache::rename_over(&temp, &target)?;
            let _ = temp.keep();
            Ok(())
        };
        write().map_err(|err| jdx_err::err!("failed to write baseline {}: {err}", path.display()))
    }

    pub fn total(&self) -> usize {
        self.entries
            .values()
            .fold(0usize, |sum, count| sum.saturating_add(*count))
    }
}

/// A finished job's findings after matching.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Judged {
    pub new: usize,
    pub baselined: usize,
}

#[derive(Debug, Default)]
struct StepState {
    /// How many findings of each key this run may still report.
    remaining: HashMap<Key, usize>,
    /// Every finding matched so far, and whether the baseline held it. A
    /// finding two jobs both print is matched once.
    seen: IndexMap<Diagnostic, bool>,
    /// Files whose check finished with its findings known.
    checked: BTreeSet<String>,
    /// Files this run reported findings in, as their keys name them.
    reported: HashSet<String>,
    /// The keys of findings with no file that this run reported.
    reported_pathless: HashSet<Key>,
    /// A check of this step failed without findings hk could read, or was
    /// stopped, so its findings are not all known.
    unknown: bool,
    /// Whether an update passed a failed check of this step on findings it
    /// would record.
    accepted: bool,
    /// Findings outside the repository, which the file cannot record.
    outside: usize,
}

impl StepState {
    /// Whether this run says what the findings of `key` are now: its file was
    /// checked, or reported on. A finding with no file is in scope when every
    /// file was selected, or when this run reported that same finding.
    fn in_scope(&self, key: &Key, all_files: bool) -> bool {
        match &key.path {
            Some(path) => self.checked.contains(path) || self.reported.contains(path),
            None => all_files || self.reported_pathless.contains(key),
        }
    }
}

/// The baseline of one hook run and what the run found.
#[derive(Debug)]
pub struct Run {
    pub path: PathBuf,
    pub mode: Mode,
    baseline: Baseline,
    /// Whether the run selected every file (`--all`).
    all_files: bool,
    steps: Mutex<IndexMap<String, StepState>>,
    /// Held from reading the file to writing it in an update or prune, so
    /// two of them do not overwrite each other's changes.
    _lock: Option<std::fs::File>,
}

impl Run {
    pub fn new(path: PathBuf, mode: Mode, baseline: Baseline, all_files: bool) -> Self {
        Self {
            path,
            mode,
            baseline,
            all_files,
            steps: Mutex::new(IndexMap::new()),
            _lock: None,
        }
    }

    /// Keep `lock` until the run ends.
    pub fn holding(mut self, lock: Option<std::fs::File>) -> Self {
        self._lock = lock;
        self
    }

    /// The baseline as the run read it.
    pub fn recorded(&self) -> &Baseline {
        &self.baseline
    }

    fn with_state<T>(&self, step: &str, f: impl FnOnce(&mut StepState) -> T) -> T {
        let mut steps = self.steps.lock().unwrap();
        let state = steps.entry(step.to_string()).or_insert_with(|| StepState {
            remaining: self
                .baseline
                .entries
                .iter()
                .filter(|(key, _)| key.step == step)
                .map(|(key, count)| (key.clone(), *count))
                .collect(),
            ..Default::default()
        });
        f(state)
    }

    /// Match `diagnostics`, one job's findings, against what is left of the
    /// baseline for `step`, using up an entry for each finding it holds.
    pub fn judge(&self, step: &str, diagnostics: &[Diagnostic]) -> Judged {
        let update = self.mode == Mode::Update;
        self.with_state(step, |state| {
            let mut judged = Judged::default();
            for diagnostic in diagnostics {
                let held = match state.seen.get(diagnostic) {
                    Some(held) => *held,
                    None => {
                        let key = Key::of(diagnostic);
                        match &key {
                            None => state.outside += 1,
                            Some(Key {
                                path: Some(path), ..
                            }) => {
                                state.reported.insert(path.clone());
                            }
                            Some(key) => {
                                state.reported_pathless.insert(key.clone());
                            }
                        }
                        // An update holds every finding it can record; one
                        // with no key (outside the repository) stays new.
                        let held = key.is_some_and(|key| {
                            update
                                || state
                                    .remaining
                                    .get_mut(&key)
                                    .filter(|left| **left > 0)
                                    .map(|left| *left -= 1)
                                    .is_some()
                        });
                        state.seen.insert(diagnostic.clone(), held);
                        held
                    }
                };
                if held {
                    judged.baselined += 1;
                } else {
                    judged.new += 1;
                }
            }
            judged
        })
    }

    /// Record that the check of `files` finished and its findings are known.
    pub fn record_checked(&self, step: &str, files: &[PathBuf]) {
        self.with_state(step, |state| {
            state.checked.extend(
                files
                    .iter()
                    .filter_map(|file| repo_path(&file.to_string_lossy())),
            );
        });
    }

    /// Record that a check of `step` ended without its findings known.
    pub fn mark_unknown(&self, step: &str) {
        self.with_state(step, |state| state.unknown = true);
    }

    /// Split a step's findings into the new ones and the ones the baseline
    /// holds, as the run's jobs judged them.
    pub fn partition(
        &self,
        step: &str,
        diagnostics: Vec<Diagnostic>,
    ) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
        let mut new = Vec::new();
        let mut baselined = Vec::new();
        for diagnostic in diagnostics {
            let held = self
                .steps
                .lock()
                .unwrap()
                .get(step)
                .and_then(|state| state.seen.get(&diagnostic).copied());
            // A finding no job judged (from output kept some other way) is
            // judged now, against what the jobs left.
            let held = held
                .unwrap_or_else(|| self.judge(step, std::slice::from_ref(&diagnostic)).new == 0);
            if held {
                baselined.push(diagnostic);
            } else {
                new.push(diagnostic);
            }
        }
        (new, baselined)
    }

    /// How many findings the baseline held, per step, in run order.
    pub fn baselined_counts(&self) -> Vec<(String, usize)> {
        self.steps
            .lock()
            .unwrap()
            .iter()
            .map(|(step, state)| (step.clone(), state.seen.values().filter(|h| **h).count()))
            .filter(|(_, count)| *count > 0)
            .collect()
    }

    /// Steps whose findings this run did not all learn.
    /// Record that an update passed a failed check of `step` because it
    /// would record the check's findings.
    pub fn mark_accepted(&self, step: &str) {
        self.with_state(step, |state| state.accepted = true);
    }

    /// Steps an update passed a failed check of without recording its
    /// findings, as the step's findings are not all known and its entries
    /// are kept.
    pub fn unrecorded_steps(&self) -> Vec<String> {
        self.steps
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, state)| state.unknown && state.accepted)
            .map(|(step, _)| step.clone())
            .collect()
    }

    pub fn unknown_steps(&self) -> Vec<String> {
        self.steps
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, state)| state.unknown)
            .map(|(step, _)| step.clone())
            .collect()
    }

    /// Findings outside the repository, which the file cannot record.
    pub fn outside_count(&self) -> usize {
        self.steps
            .lock()
            .unwrap()
            .values()
            .map(|state| state.outside)
            .sum()
    }

    /// Entries this run shows no longer occur, with how many of each: their
    /// file is gone, or the run checked it and found fewer. Entries of steps
    /// or files the run did not check are not judged.
    pub fn stale(&self) -> Vec<(Key, usize)> {
        let steps = self.steps.lock().unwrap();
        self.baseline
            .entries
            .iter()
            .filter_map(|(key, count)| {
                if is_gone(&steps, key) {
                    return Some((key.clone(), *count));
                }
                let state = steps.get(&key.step).filter(|state| !state.unknown)?;
                if !state.in_scope(key, self.all_files) {
                    return None;
                }
                let left = state.remaining.get(key).copied().unwrap_or(0);
                (left > 0).then(|| (key.clone(), left))
            })
            .collect()
    }

    /// The baseline to write after an update or prune, or `None` in a run
    /// that only checks.
    ///
    /// Only what the run checked changes: the entries of a step and file
    /// it checked are replaced with what it found (update), or cut down to
    /// what it found (prune). Entries for files that no longer exist are
    /// dropped. A step whose findings are not all known keeps its entries.
    pub fn updated(&self) -> Option<Baseline> {
        if !matches!(self.mode, Mode::Update | Mode::Prune) {
            return None;
        }
        let mut out = self.baseline.clone();
        let steps = self.steps.lock().unwrap();
        out.entries.retain(|key, _| !is_gone(&steps, key));
        for (step, state) in steps.iter().filter(|(_, state)| !state.unknown) {
            let in_scope = |key: &Key| key.step == *step && state.in_scope(key, self.all_files);
            match self.mode {
                Mode::Update => {
                    out.entries.retain(|key, _| !in_scope(key));
                    for key in state.seen.keys().filter_map(Key::of) {
                        *out.entries.entry(key).or_default() += 1;
                    }
                }
                Mode::Prune => {
                    for (key, count) in out.entries.iter_mut().filter(|(key, _)| in_scope(key)) {
                        let left = state.remaining.get(key).copied().unwrap_or(0);
                        *count = count.saturating_sub(left);
                    }
                    out.entries.retain(|_, count| *count > 0);
                }
                Mode::Check | Mode::Off => unreachable!(),
            }
        }
        Some(out)
    }
}

/// The file a write of `path` replaces: `path` itself, or the file at the
/// end of its chain of symlinks, which a write creates if it does not exist
/// yet, keeping every link.
fn write_target(path: &Path) -> std::io::Result<PathBuf> {
    // As many links as Linux follows before it gives up on a loop.
    const MAX_LINKS: usize = 40;
    if !path
        .symlink_metadata()
        .is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return Ok(path.to_path_buf());
    }
    // The system resolves a chain that ends at a file best (on Windows,
    // `read_link` can give a verbatim path that a lookup takes literally).
    if let Ok(target) = std::fs::canonicalize(path) {
        return Ok(target);
    }
    // The chain ends at a file that does not exist yet: follow it by hand.
    let mut target = path.to_path_buf();
    for followed in 0..=MAX_LINKS {
        match target.symlink_metadata() {
            Ok(meta) if meta.file_type().is_symlink() && followed < MAX_LINKS => {
                let link = std::fs::read_link(&target)?;
                target = match target.parent() {
                    Some(parent) if link.is_relative() => parent.join(link),
                    _ => link,
                };
            }
            Ok(meta) if meta.file_type().is_symlink() => break,
            _ => return Ok(target),
        }
    }
    Err(std::io::Error::other(format!(
        "too many levels of symbolic links at {}",
        path.display()
    )))
}

/// The line a step's summary ends with when `count` of its findings were in
/// the baseline (or, in an update, recorded in it).
pub fn summary_note(run: &Run, count: usize) -> String {
    let findings = if count == 1 { "finding" } else { "findings" };
    let path = run.path.display();
    match run.mode {
        Mode::Update => format!("{count} {findings} recorded in the baseline ({path})"),
        _ => format!("{count} {findings} in the baseline ({path}) not shown"),
    }
}

/// Whether the file of `key` no longer exists. A file this run reported
/// findings in still counts, as a tool may read it from somewhere other
/// than the work tree (the index, say). A step whose findings are not all
/// known keeps every entry, so none of its files count as gone.
fn is_gone(steps: &IndexMap<String, StepState>, key: &Key) -> bool {
    if steps.get(&key.step).is_some_and(|state| state.unknown) {
        return false;
    }
    key.path.as_deref().is_some_and(|path| {
        // Only a file confirmed missing is gone (on Unix, a path through
        // what is now a file is "not a directory"); one hk cannot look at
        // (a directory it may not search, say) keeps its entries.
        Path::new(path).symlink_metadata().is_err_and(|err| {
            matches!(
                err.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            )
        }) && !steps.values().any(|state| state.reported.contains(path))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::{Position, Range, Severity};

    fn finding(path: &str, line: u64, rule: &str, message: &str) -> Diagnostic {
        Diagnostic {
            step: "lint".into(),
            tool: "lint".into(),
            severity: Severity::Error,
            message: message.into(),
            path: Some(path.into()),
            range: Some(Range {
                start: Position { line, column: 1 },
                end: None,
            }),
            rule: Some(rule.into()),
            help_url: None,
            rule_title: None,
            security_severity: None,
            fix: None,
        }
    }

    fn baseline_of(findings: &[Diagnostic]) -> Baseline {
        let mut baseline = Baseline::default();
        for finding in findings {
            *baseline
                .entries
                .entry(Key::of(finding).unwrap())
                .or_default() += 1;
        }
        baseline
    }

    fn run(findings: &[Diagnostic], mode: Mode) -> Run {
        Run::new("b.json".into(), mode, baseline_of(findings), false)
    }

    #[test]
    fn moved_findings_still_match() {
        let run = run(&[finding("a.rs", 10, "r", "bad")], Mode::Check);
        let judged = run.judge("lint", &[finding("a.rs", 42, "r", "bad")]);
        assert_eq!(
            judged,
            Judged {
                new: 0,
                baselined: 1
            }
        );
    }

    #[test]
    fn one_more_duplicate_than_recorded_is_new() {
        let run = run(
            &[
                finding("a.rs", 1, "r", "bad"),
                finding("a.rs", 2, "r", "bad"),
            ],
            Mode::Check,
        );
        let judged = run.judge(
            "lint",
            &[
                finding("a.rs", 5, "r", "bad"),
                finding("a.rs", 6, "r", "bad"),
                finding("a.rs", 7, "r", "bad"),
            ],
        );
        assert_eq!(
            judged,
            Judged {
                new: 1,
                baselined: 2
            }
        );
    }

    #[test]
    fn counts_are_shared_across_jobs() {
        let run = run(&[finding("a.rs", 1, "r", "bad")], Mode::Check);
        assert_eq!(run.judge("lint", &[finding("a.rs", 1, "r", "bad")]).new, 0);
        // A second job reporting another copy finds the entry used up...
        assert_eq!(run.judge("lint", &[finding("a.rs", 9, "r", "bad")]).new, 1);
        // ...but the same finding printed again by another job is not a new one.
        assert_eq!(
            run.judge("lint", &[finding("a.rs", 1, "r", "bad")]),
            Judged {
                new: 0,
                baselined: 1
            }
        );
    }

    #[test]
    fn step_file_rule_and_message_all_count() {
        let run = run(&[finding("a.rs", 1, "r", "bad")], Mode::Check);
        let mut other_step = finding("a.rs", 1, "r", "bad");
        other_step.step = "other".into();
        for diagnostic in [
            finding("b.rs", 1, "r", "bad"),
            finding("a.rs", 1, "s", "bad"),
            finding("a.rs", 1, "r", "worse"),
            other_step.clone(),
        ] {
            let step = diagnostic.step.clone();
            assert_eq!(run.judge(&step, &[diagnostic]).new, 1);
        }
    }

    #[test]
    fn only_the_first_message_line_counts() {
        let run = run(
            &[finding("a.rs", 1, "r", "bad thing\n  10 | let x = 1;")],
            Mode::Check,
        );
        let judged = run.judge("lint", &[finding("a.rs", 3, "r", "  bad thing\n  12 | x")]);
        assert_eq!(judged.new, 0);
    }

    #[test]
    fn render_is_sorted_and_parses_back() {
        let mut baseline = baseline_of(&[
            finding("b.rs", 1, "r", "z"),
            finding("a.rs", 1, "r", "say \"hi\""),
            finding("a.rs", 2, "r", "say \"hi\""),
        ]);
        let mut pathless = finding("x", 1, "r", "whole project");
        pathless.path = None;
        pathless.rule = None;
        *baseline
            .entries
            .entry(Key::of(&pathless).unwrap())
            .or_default() += 1;
        let text = baseline.render();
        assert_eq!(
            text,
            r#"{
  "version": 1,
  "findings": [
    {"step":"lint","message":"whole project"},
    {"step":"lint","path":"a.rs","rule":"r","message":"say \"hi\"","count":2},
    {"step":"lint","path":"b.rs","rule":"r","message":"z"}
  ]
}
"#
        );
        assert_eq!(Baseline::parse(&text).unwrap(), baseline);
        assert_eq!(
            Baseline::default().render(),
            "{\n  \"version\": 1,\n  \"findings\": []\n}\n"
        );
    }

    #[test]
    fn parse_rejects_other_versions_and_merges_repeats() {
        assert!(Baseline::parse(r#"{"version":2,"findings":[]}"#).is_err());
        let baseline = Baseline::parse(
            r#"{"version":1,"findings":[
                {"step":"s","path":"a","message":"m"},
                {"step":"s","path":"a","message":"m","count":2},
                {"step":"s","path":"b","message":"m","count":0}]}"#,
        )
        .unwrap();
        assert_eq!(baseline.total(), 3);
        assert_eq!(baseline.entries.len(), 1);
    }

    #[test]
    fn paths_are_relative_with_forward_slashes() {
        let mut diagnostic = finding("./src/a.rs", 1, "r", "m");
        assert_eq!(
            Key::of(&diagnostic).unwrap().path.as_deref(),
            Some("src/a.rs")
        );
        let cwd = std::env::current_dir().unwrap();
        diagnostic.path = Some(cwd.join("src").join("a.rs").to_string_lossy().into_owned());
        assert_eq!(
            Key::of(&diagnostic).unwrap().path.as_deref(),
            Some("src/a.rs")
        );
        let outside = if cfg!(windows) {
            r"Z:\elsewhere\a.rs"
        } else {
            "/elsewhere/a.rs"
        };
        diagnostic.path = Some(outside.into());
        assert!(Key::of(&diagnostic).is_none());
        for escapes in ["../shared/a.py", "./../a.py", "src/../../a.py", ".."] {
            diagnostic.path = Some(escapes.into());
            assert!(Key::of(&diagnostic).is_none(), "{escapes}");
        }
        diagnostic.path = Some("src/../a.py".into());
        assert_eq!(
            Key::of(&diagnostic).unwrap().path.as_deref(),
            Some("src/../a.py")
        );
    }

    // These use files in the crate (`src/...`) because entries for files that
    // no longer exist are always stale.
    const FILE_A: &str = "src/baseline.rs";
    const FILE_B: &str = "src/main.rs";

    #[test]
    fn stale_entries_only_for_checked_files() {
        let run = run(
            &[finding(FILE_A, 1, "r", "m"), finding(FILE_B, 1, "r", "m")],
            Mode::Check,
        );
        // Only FILE_A was checked (a partial selection), and it is clean now.
        run.judge("lint", &[]);
        run.record_checked("lint", &[PathBuf::from(FILE_A)]);
        let stale = run.stale();
        assert_eq!(stale.len(), 1);
        assert_eq!(stale[0].0.path.as_deref(), Some(FILE_A));
    }

    #[test]
    fn entries_of_missing_files_are_stale() {
        let run = run(&[finding("no/such/file.rs", 1, "r", "m")], Mode::Check);
        assert_eq!(run.stale().len(), 1);
        let run = Run::new(
            "b.json".into(),
            Mode::Prune,
            baseline_of(&[finding("no/such/file.rs", 1, "r", "m")]),
            false,
        );
        assert_eq!(run.updated().unwrap().total(), 0);
    }

    #[test]
    fn unknown_steps_keep_their_entries() {
        let run = run(&[finding(FILE_A, 1, "r", "m")], Mode::Prune);
        run.record_checked("lint", &[PathBuf::from(FILE_A)]);
        run.mark_unknown("lint");
        assert!(run.stale().is_empty());
        assert_eq!(run.updated().unwrap().total(), 1);
    }

    #[test]
    fn prune_cuts_counts_to_what_was_found() {
        let run = run(
            &[
                finding(FILE_A, 1, "r", "m"),
                finding(FILE_A, 2, "r", "m"),
                finding(FILE_A, 3, "r", "gone"),
                finding(FILE_B, 1, "r", "unchecked"),
            ],
            Mode::Prune,
        );
        let judged = run.judge(
            "lint",
            &[finding(FILE_A, 7, "r", "m"), finding(FILE_A, 8, "r", "new")],
        );
        assert_eq!(
            judged,
            Judged {
                new: 1,
                baselined: 1
            }
        );
        run.record_checked("lint", &[PathBuf::from(FILE_A)]);
        let updated = run.updated().unwrap();
        let messages = updated
            .entries
            .iter()
            .map(|(key, count)| (key.message.as_str(), *count))
            .collect::<Vec<_>>();
        // `new` is not added by a prune, `gone` is dropped, `m` drops to one,
        // and FILE_B, not checked, keeps its entry.
        assert_eq!(messages, vec![("m", 1), ("unchecked", 1)]);
    }

    #[test]
    fn update_replaces_only_what_was_checked() {
        let run = run(
            &[
                finding(FILE_A, 1, "r", "old"),
                finding(FILE_B, 1, "r", "unchecked"),
            ],
            Mode::Update,
        );
        let judged = run.judge(
            "lint",
            &[
                finding(FILE_A, 1, "r", "new"),
                finding(FILE_A, 2, "r", "new"),
            ],
        );
        // An update accepts every finding.
        assert_eq!(
            judged,
            Judged {
                new: 0,
                baselined: 2
            }
        );
        run.record_checked("lint", &[PathBuf::from(FILE_A)]);
        let updated = run.updated().unwrap();
        let messages = updated
            .entries
            .iter()
            .map(|(key, count)| (key.message.as_str(), *count))
            .collect::<Vec<_>>();
        assert_eq!(messages, vec![("new", 2), ("unchecked", 1)]);
    }

    #[test]
    fn files_reported_on_are_in_scope_without_being_checked() {
        let run = run(
            &[
                finding(FILE_A, 1, "r", "old"),
                finding(FILE_B, 1, "r", "kept"),
            ],
            Mode::Update,
        );
        // A tool that reports on files outside its job's list.
        run.judge("lint", &[finding(FILE_A, 1, "r", "new")]);
        let updated = run.updated().unwrap();
        let messages = updated
            .entries
            .keys()
            .map(|key| key.message.as_str())
            .collect::<Vec<_>>();
        assert_eq!(messages, vec!["new", "kept"]);
    }

    #[test]
    fn a_partial_run_keeps_other_pathless_entries() {
        let mut one = finding("x", 1, "r", "one");
        one.path = None;
        let mut two = finding("x", 1, "r", "two");
        two.path = None;
        let run = run(&[one.clone(), two.clone()], Mode::Update);
        run.judge("lint", &[one]);
        let updated = run.updated().unwrap();
        assert_eq!(updated.total(), 2);
        assert!(updated.entries.keys().any(|key| key.message == "two"));
    }

    #[test]
    fn a_missing_file_the_run_reported_on_is_not_gone() {
        let run = run(&[finding("no/such/file.rs", 1, "r", "m")], Mode::Prune);
        run.judge("lint", &[finding("no/such/file.rs", 4, "r", "m")]);
        assert!(run.stale().is_empty());
        assert_eq!(run.updated().unwrap().total(), 1);
    }

    #[test]
    fn counts_that_overflow_are_rejected() {
        let max = usize::MAX;
        let same = format!(
            r#"{{"version":1,"findings":[{{"step":"s","message":"m","count":{max}}},{{"step":"s","message":"m"}}]}}"#
        );
        assert!(Baseline::parse(&same).is_err());
        let apart = format!(
            r#"{{"version":1,"findings":[{{"step":"s","message":"m","count":{max}}},{{"step":"s","message":"n"}}]}}"#
        );
        assert!(Baseline::parse(&apart).is_err());
        let fine = r#"{"version":1,"findings":[{"step":"s","message":"m","count":2},{"step":"s","message":"m"}]}"#;
        assert_eq!(Baseline::parse(fine).unwrap().total(), 3);
    }

    #[test]
    fn write_replaces_the_file_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("b.json");
        std::fs::write(&path, "old").unwrap();
        let baseline = baseline_of(&[finding(FILE_A, 1, "r", "m")]);
        baseline.write(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), baseline.render());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn write_keeps_permissions_and_symlinks() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.json");
        let link = dir.path().join("b.json");
        std::fs::write(&real, "old").unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o644)).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let baseline = baseline_of(&[finding(FILE_A, 1, "r", "m")]);
        baseline.write(&link).unwrap();
        assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), baseline.render());
        let mode = std::fs::metadata(&real).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o644);

        // A new file gets the mode `std::fs::write` gives under the umask.
        let fresh = dir.path().join("new.json");
        baseline.write(&fresh).unwrap();
        let plain = dir.path().join("plain.json");
        std::fs::write(&plain, "x").unwrap();
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&fresh), mode(&plain));

        // A link to a file that does not exist yet creates the file.
        let target = dir.path().join("later.json");
        let dangling = dir.path().join("dangling.json");
        std::os::unix::fs::symlink("later.json", &dangling).unwrap();
        baseline.write(&dangling).unwrap();
        assert!(
            dangling
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&target).unwrap(), baseline.render());

        // So does a chain of links, which keeps every link.
        let end = dir.path().join("end.json");
        let middle = dir.path().join("middle.json");
        let start = dir.path().join("start.json");
        std::os::unix::fs::symlink("end.json", &middle).unwrap();
        std::os::unix::fs::symlink("middle.json", &start).unwrap();
        baseline.write(&start).unwrap();
        assert!(middle.symlink_metadata().unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(&end).unwrap(), baseline.render());

        // Forty links to a missing file, as many as the system follows, work.
        for i in 0..40 {
            let next = if i == 39 {
                "far.json".to_string()
            } else {
                format!("l{}.json", i + 1)
            };
            std::os::unix::fs::symlink(next, dir.path().join(format!("l{i}.json"))).unwrap();
        }
        baseline.write(&dir.path().join("l0.json")).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.path().join("far.json")).unwrap(),
            baseline.render()
        );

        // A loop is an error, not a hang.
        let looped = dir.path().join("loop.json");
        std::os::unix::fs::symlink("loop.json", &looped).unwrap();
        assert!(baseline.write(&looped).is_err());
    }

    #[test]
    fn write_refuses_counts_that_overflow() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("b.json");
        std::fs::write(&path, "old").unwrap();
        let mut baseline = baseline_of(&[finding(FILE_A, 1, "r", "m")]);
        baseline
            .entries
            .insert(Key::of(&finding(FILE_B, 1, "r", "n")).unwrap(), usize::MAX);
        assert!(baseline.write(&path).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old");
    }

    #[test]
    fn an_update_that_could_not_record_what_it_passed_says_so() {
        let run = run(&[], Mode::Update);
        run.judge("lint", &[finding(FILE_A, 1, "r", "m")]);
        run.mark_accepted("lint");
        assert!(run.unrecorded_steps().is_empty());
        run.mark_unknown("lint");
        assert_eq!(run.unrecorded_steps(), vec!["lint".to_string()]);
    }

    #[test]
    fn an_update_does_not_pass_findings_it_cannot_record() {
        let run = run(&[], Mode::Update);
        // Absolute on every platform, and outside the repository.
        let outside = std::env::temp_dir().join("hk-baseline-outside.rs");
        let judged = run.judge("lint", &[finding(&outside.to_string_lossy(), 1, "r", "m")]);
        assert_eq!(
            judged,
            Judged {
                new: 1,
                baselined: 0
            }
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_looked_at_is_not_gone() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let locked = dir.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(locked.join("a.rs"), "x").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        let path = locked.join("a.rs");
        // Root can look anyway, which leaves nothing to test.
        let blocked = path.symlink_metadata().is_err();
        let key = Key {
            step: "lint".into(),
            path: Some(path.to_string_lossy().into_owned()),
            rule: None,
            message: "m".into(),
        };
        let gone = is_gone(&IndexMap::new(), &key);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
        if blocked {
            assert!(!gone);
        }
        let missing = Key {
            path: Some(dir.path().join("missing.rs").to_string_lossy().into_owned()),
            ..key
        };
        assert!(is_gone(&IndexMap::new(), &missing));
        // A path through a file (its directory was replaced by one).
        let file = dir.path().join("file");
        std::fs::write(&file, "x").unwrap();
        let through_file = Key {
            path: Some(file.join("a.rs").to_string_lossy().into_owned()),
            ..missing
        };
        assert!(is_gone(&IndexMap::new(), &through_file));
    }

    #[test]
    fn an_unknown_step_keeps_entries_of_missing_files() {
        let run = run(&[finding("no/such/file.rs", 1, "r", "m")], Mode::Prune);
        run.mark_unknown("lint");
        assert!(run.stale().is_empty());
        assert_eq!(run.updated().unwrap().total(), 1);
    }

    #[test]
    fn partition_follows_the_jobs() {
        let run = run(&[finding("a.rs", 1, "r", "bad")], Mode::Check);
        run.judge(
            "lint",
            &[
                finding("a.rs", 1, "r", "bad"),
                finding("a.rs", 2, "r", "bad"),
            ],
        );
        let (new, baselined) = run.partition(
            "lint",
            vec![
                finding("a.rs", 1, "r", "bad"),
                finding("a.rs", 2, "r", "bad"),
            ],
        );
        assert_eq!(baselined.len(), 1);
        assert_eq!(baselined[0].range.as_ref().unwrap().start.line, 1);
        assert_eq!(new.len(), 1);
    }
}
