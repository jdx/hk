//! Core type definitions for step configuration.
//!
//! This module contains the fundamental types used to define and configure steps:
//! - [`Step`] - The main configuration struct for a linting/formatting step
//! - [`FileSelector`] - A positive file selector used by `match_any`
//! - [`Pattern`] - File matching patterns (globs or regex)
//! - [`Command`] - Shell scripts or structured argument vectors
//! - [`Script`] - Platform-specific shell scripts
//! - [`RunType`] - Whether to run in check or fix mode
//! - [`OutputSummary`] - How to capture and display command output

use crate::{Result, step_test::StepTest, tera};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_with::{DisplayFromStr, PickFirst, serde_as};
use std::{fmt, fmt::Display, path::PathBuf, str::FromStr};

/// A file matching pattern that can be either glob patterns or a regex.
///
/// Patterns are used to filter which files a step should operate on.
///
/// # Variants
///
/// * `Regex` - A regular expression pattern for complex matching
/// * `Globs` - One or more glob patterns (e.g., `*.rs`, `**/*.ts`)
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Pattern {
    /// A regex pattern with explicit type marker
    Regex {
        _type: String,
        /// The regex pattern string
        pattern: String,
    },
    /// One or more glob patterns
    Globs(Vec<String>),
}

impl Pattern {
    pub fn is_empty(&self) -> bool {
        match self {
            Pattern::Regex { .. } => false,
            Pattern::Globs(globs) => globs.is_empty(),
        }
    }
}

impl<'de> Deserialize<'de> for Pattern {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        use serde_json::Value;

        let value = Value::deserialize(deserializer)?;

        // Check if it's a regex object with _type field
        if let Value::Object(ref map) = value
            && let Some(Value::String(type_str)) = map.get("_type")
            && type_str == "regex"
            && let Some(Value::String(pattern)) = map.get("pattern")
        {
            return Ok(Pattern::Regex {
                _type: "regex".to_string(),
                pattern: pattern.clone(),
            });
        }

        // Try to deserialize as a string
        if let Value::String(s) = value {
            return Ok(Pattern::Globs(vec![s]));
        }

        // Try to deserialize as array of strings
        if let Value::Array(arr) = value {
            let globs: Result<Vec<String>, _> = arr
                .into_iter()
                .map(|v| {
                    if let Value::String(s) = v {
                        Ok(s)
                    } else {
                        Err(D::Error::custom("array elements must be strings"))
                    }
                })
                .collect();
            return Ok(Pattern::Globs(globs?));
        }

        Err(D::Error::custom(
            "expected regex object, string, or array of strings",
        ))
    }
}

/// A positive file-selection clause.
///
/// Glob and type filters within one selector use AND semantics. Multiple
/// selectors in [`Step::match_any`] use OR semantics.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(debug_assertions, serde(deny_unknown_fields))]
pub struct FileSelector {
    /// File matching pattern (globs or regex)
    #[serde(default)]
    pub glob: Option<Pattern>,

    /// File types to match
    #[serde(default)]
    pub types: Option<Vec<String>>,
}

impl FileSelector {
    pub fn is_empty(&self) -> bool {
        self.glob.as_ref().is_none_or(Pattern::is_empty)
            && self.types.as_ref().is_none_or(Vec::is_empty)
    }
}

/// A step configuration that defines a linting or formatting task.
///
/// Steps are the core building blocks of hk. Each step defines:
/// - What files to operate on (via globs, types, excludes)
/// - What commands to run (check, fix, check_diff, check_list_files)
/// - How to run them (shell, environment, working directory)
/// - Dependencies and execution constraints
///
/// # Example (in hk.pkl)
///
/// ```pkl
/// ["eslint"] {
///     glob = "*.{js,ts}"
///     check = "eslint {{files}}"
///     fix = "eslint --fix {{files}}"
/// }
/// ```
#[serde_as]
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(debug_assertions, serde(deny_unknown_fields))]
pub struct Step {
    /// Internal type marker (used by Pkl)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub _type: Option<String>,

    /// Category for documentation grouping (e.g., "JavaScript/TypeScript", "Python", "Rust")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,

    /// Human-readable description of the step for documentation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    /// The step name (set during initialization)
    #[serde(default)]
    pub name: String,

    /// Profiles that enable/disable this step (prefix with `!` to disable)
    pub profiles: Option<Vec<String>>,

    /// Expression over profiles, e.g. `profile('ci') or profile('slow')`
    pub profile_condition: Option<String>,

    /// File matching pattern (globs or regex)
    #[serde(default)]
    pub glob: Option<Pattern>,

    /// File types to match (e.g., `["rust", "toml"]`)
    #[serde(default)]
    pub types: Option<Vec<String>>,

    /// Alternative positive file selectors, combined with OR semantics
    #[serde(default)]
    pub match_any: Option<Vec<FileSelector>>,

    /// Whether this step requires interactive terminal input
    #[serde(default)]
    pub interactive: bool,

    /// Content to pipe to the command's stdin
    pub stdin: Option<String>,

    /// Whether to remove git's repository-local variables from the environment
    #[serde(default)]
    pub clean_git_env: bool,

    /// Extra paths a `read` command may write to under `--sandbox`
    #[serde(default)]
    pub sandbox_writable: Vec<String>,

    /// Whether a `read` command may use the network under `--sandbox`
    #[serde(default)]
    pub sandbox_network: bool,

    /// Environment variables that must be set for this step to run
    #[serde(default)]
    pub required: Vec<String>,

    /// Steps that must complete before this one runs
    #[serde(default)]
    pub depends: Vec<String>,

    /// Report command failures without failing the hook, optionally based on an expression
    #[serde(default)]
    pub allow_failure: AllowFailure,

    /// Custom shell to use (default: `sh -o errexit -c`)
    #[serde_as(as = "Option<PickFirst<(_, DisplayFromStr)>>")]
    pub shell: Option<Script>,

    /// Command to check for issues (exit non-zero if issues found)
    #[serde_as(as = "Option<PickFirst<(_, DisplayFromStr)>>")]
    pub check: Option<Command>,

    /// Command that outputs a list of files needing fixes (one per line)
    #[serde_as(as = "Option<PickFirst<(_, DisplayFromStr)>>")]
    pub check_list_files: Option<Command>,

    /// Command that outputs a unified diff of needed changes
    #[serde_as(as = "Option<PickFirst<(_, DisplayFromStr)>>")]
    pub check_diff: Option<Command>,

    /// In fix mode, apply check_diff output instead of running fix (default: true)
    #[serde(default)]
    pub apply_check_diff: Option<bool>,

    /// Run the regular check after applying check_diff output
    #[serde(default)]
    pub check_after_diff: bool,

    /// Run a file-listing check first, then check only the failing files
    #[serde(default)]
    pub check_failed_files: bool,

    /// Command to fix issues
    #[serde_as(as = "Option<PickFirst<(_, DisplayFromStr)>>")]
    pub fix: Option<Command>,

    /// File that indicates workspace roots (e.g., `Cargo.toml` for Rust)
    pub workspace_indicator: Option<String>,

    /// Prefix to prepend to all commands
    pub prefix: Option<CommandPrefix>,

    /// Working directory for commands (relative to repo root)
    pub dir: Option<String>,

    /// Expression that must evaluate to true for step job to run
    #[serde(rename = "condition")]
    pub job_condition: Option<String>,

    /// Expression that must evaluate to true for step to run
    pub step_condition: Option<String>,

    /// Fail the step, without running its command, when the run has no ref range
    #[serde(default)]
    pub requires_ref_range: bool,

    /// Run check command before fix to identify files needing changes. See
    /// [`Step::check_first`] for the effective value.
    #[serde(default)]
    pub check_first: bool,

    /// Split files across multiple parallel jobs
    #[serde(default)]
    pub batch: bool,

    /// Fewest files a `batch` job gets; defaults to 4
    #[serde(default)]
    pub batch_min_files: Option<usize>,

    /// Allow overwriting files being processed by other steps
    #[serde(default)]
    pub stomp: bool,

    /// Environment variables to set
    #[serde(default)]
    pub env: IndexMap<String, String>,

    /// Glob patterns for files to stage after fixing
    pub stage: Option<Vec<String>>,

    /// Patterns to exclude from matching
    pub exclude: Option<Pattern>,

    /// Run this step alone (not in parallel with others)
    #[serde(default)]
    pub exclusive: bool,

    /// Whether to include binary files (default: false)
    #[serde(default)]
    pub allow_binary: bool,

    /// Whether to include symbolic links (default: false)
    #[serde(default)]
    pub allow_symlinks: bool,

    /// Whether to include files marked `linguist-generated` in `.gitattributes`
    /// (default: the `skip_generated` setting decides)
    pub allow_generated: Option<bool>,

    /// Skip this step's check when it already passed on the same file contents
    #[serde(default)]
    pub cache: bool,

    /// Globs of every file the check depends on, used in place of the job's files for `cache`
    pub cache_inputs: Option<Vec<String>>,

    /// Which checkouts share the passes recorded for `cache`
    #[serde(default)]
    pub cache_scope: CacheScope,

    /// Root directory override
    pub root: Option<PathBuf>,

    /// Hide this step from the builtins list
    #[serde(default)]
    pub hide: bool,

    /// Test definitions for this step
    #[serde(default)]
    pub tests: IndexMap<String, StepTest>,

    /// How to capture and display output (stderr, stdout, combined, hide)
    #[serde(default)]
    pub output_summary: OutputSummary,

    /// Parser used to normalize this step's command output.
    pub diagnostic_format: Option<DiagnosticFormat>,

    /// Tool name included in normalized diagnostics (defaults to step name).
    pub diagnostic_tool: Option<String>,

    /// Severity for `gcc` findings the tool prints without one (defaults to error).
    pub diagnostic_severity: Option<crate::diagnostics::Severity>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum AllowFailure {
    Bool(bool),
    Expression(String),
}

impl Default for AllowFailure {
    fn default() -> Self {
        Self::Bool(false)
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// The mode in which a step runs.
///
/// * `Check` - Verify code without making changes (exit non-zero if issues found)
/// * `Fix` - Automatically fix issues where possible
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunType {
    /// Check mode - verify without modifying
    Check,
    /// Fix mode - automatically correct issues
    Fix,
}

impl RunType {
    pub fn as_str(self) -> &'static str {
        match self {
            RunType::Check => "check",
            RunType::Fix => "fix",
        }
    }
}

impl fmt::Display for RunType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Which checkouts of a repository share a step's cached passes.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CacheScope {
    /// Only the checkout that recorded the pass (default)
    #[default]
    Worktree,
    /// Every linked worktree of the repository
    Repository,
}

/// How command output should be captured for the end-of-run summary.
///
/// This controls what output is shown to the user after all steps complete.
#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OutputSummary {
    /// Capture stderr output (default)
    #[default]
    Stderr,
    /// Capture stdout output
    Stdout,
    /// Capture both stdout and stderr combined
    Combined,
    /// Don't capture any output
    Hide,
}

/// A platform-specific script that can vary by operating system.
///
/// Allows defining different commands for different platforms while falling
/// back to a common `other` command when no platform-specific version exists.
///
/// # Example
///
/// ```pkl
/// check {
///     macos = "gfind . -name '*.bak'"
///     linux = "find . -name '*.bak'"
///     other = "find . -name '*.bak'"
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde_as]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// Command for Linux
    pub linux: Option<String>,
    /// Command for macOS
    pub macos: Option<String>,
    /// Command for Windows
    pub windows: Option<String>,
    /// Fallback command for other platforms (or the default)
    pub other: Option<String>,
}

/// A command represented as an executable followed by its arguments.
///
/// Exact `{{files}}` and `{{workspace_files}}` entries expand to multiple
/// arguments. Every other entry is rendered as one Tera-templated argument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgvCommand {
    pub argv: Vec<String>,
}

/// A command prefix that preserves the execution mode of the command it wraps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CommandPrefix {
    Shell(String),
    Argv(Vec<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandEffect {
    Read,
    Write,
    Destructive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiagnosticFormat {
    Sarif,
    CargoJson,
    EslintJson,
    Gcc,
    GccParen,
    Rustc,
    Rustfmt,
    Stylish,
    Tsc,
    Shellcheck,
    Pyright,
    Biome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandSpec {
    #[serde(deserialize_with = "deserialize_boxed_command")]
    pub command: Box<Command>,
    pub effect: CommandEffect,
}

fn deserialize_boxed_command<'de, D>(deserializer: D) -> std::result::Result<Box<Command>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    let value = serde_json::Value::deserialize(deserializer)?;
    if let serde_json::Value::String(command) = &value {
        return command
            .parse::<Command>()
            .map(Box::new)
            .map_err(D::Error::custom);
    }
    serde_json::from_value(value)
        .map(Box::new)
        .map_err(D::Error::custom)
}

/// A step command that either runs through a shell or executes an argv directly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Command {
    Spec(CommandSpec),
    Argv(ArgvCommand),
    Shell(Script),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RenderedCommand {
    Shell(String),
    Argv(Vec<String>),
}

impl Command {
    /// The command itself, without a [`CommandSpec`]'s declared effect.
    fn without_effect(&self) -> &Command {
        match self {
            Self::Spec(spec) => spec.command.without_effect(),
            other => other,
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Self::Spec(spec) => spec.command.is_empty(),
            Self::Shell(script) => script.to_string().trim().is_empty(),
            Self::Argv(command) => command.argv.is_empty() || command.argv[0].trim().is_empty(),
        }
    }

    pub fn is_argv(&self) -> bool {
        match self {
            Self::Spec(spec) => spec.command.is_argv(),
            Self::Argv(_) => true,
            Self::Shell(_) => false,
        }
    }

    pub fn effect(&self) -> Option<CommandEffect> {
        match self {
            Self::Spec(spec) => Some(
                spec.command
                    .effect()
                    .map_or(spec.effect, |inner| spec.effect.max(inner)),
            ),
            Self::Argv(_) | Self::Shell(_) => None,
        }
    }

    pub(crate) fn render(
        &self,
        tctx: &tera::Context,
        prefix: Option<&CommandPrefix>,
    ) -> Result<RenderedCommand> {
        match self {
            Self::Spec(spec) => spec.command.render(tctx, prefix),
            Self::Shell(script) => {
                let script = script.to_string();
                let script = match prefix {
                    Some(CommandPrefix::Shell(prefix)) => format!("{prefix} {script}"),
                    Some(CommandPrefix::Argv(_)) => {
                        jdx_err::bail!("shell commands cannot use an argv `prefix`");
                    }
                    None => script,
                };
                Ok(RenderedCommand::Shell(tera::render(&script, tctx)?))
            }
            Self::Argv(command) => {
                let prefix: &[String] = match prefix {
                    Some(CommandPrefix::Argv(prefix)) => prefix.as_slice(),
                    Some(CommandPrefix::Shell(_)) => {
                        jdx_err::bail!("structured argv commands cannot use a shell `prefix`");
                    }
                    None => &[],
                };
                let mut rendered = Vec::with_capacity(prefix.len() + command.argv.len());
                for arg in prefix {
                    if file_list_placeholder(arg).is_some() {
                        jdx_err::bail!("argv `prefix` cannot contain file-list placeholders");
                    }
                    rendered.push(tera::render(arg, tctx)?);
                }
                if !prefix.is_empty() && rendered[0].trim().is_empty() {
                    jdx_err::bail!("argv `prefix` must contain an executable");
                }
                let command_start = rendered.len();
                for (index, arg) in command.argv.iter().enumerate() {
                    if let Some(list) = file_list_placeholder(arg) {
                        if index == 0 {
                            jdx_err::bail!("the executable cannot be a file-list placeholder");
                        }
                        let values = tctx.string_list(list).ok_or_else(|| {
                            jdx_err::err!(
                                "structured argv placeholder `{arg}` is unavailable in this step context"
                            )
                        })?;
                        rendered.extend(
                            values
                                .iter()
                                .map(|value| tera::path_arg(value).into_owned()),
                        );
                    } else {
                        rendered.push(tera::render(arg, tctx)?);
                    }
                }
                if command.argv.is_empty()
                    || rendered
                        .get(command_start)
                        .is_none_or(|executable| executable.trim().is_empty())
                {
                    jdx_err::bail!("structured argv command must contain an executable");
                }
                Ok(RenderedCommand::Argv(rendered))
            }
        }
    }
}

fn file_list_placeholder(arg: &str) -> Option<&'static str> {
    let placeholder = arg
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>();
    match placeholder.as_str() {
        "{{files}}" => Some("files_list"),
        "{{workspace_files}}" => Some("workspace_files_list"),
        _ => None,
    }
}

impl RenderedCommand {
    pub(crate) fn execution_size(&self) -> usize {
        match self {
            Self::Shell(script) => script.len(),
            Self::Argv(argv) => argv.iter().map(|arg| arg.len() + 1).sum(),
        }
    }

    pub(crate) fn max_argument_size(&self) -> Option<usize> {
        match self {
            Self::Shell(_) => None,
            // execve counts each argument's terminating NUL toward MAX_ARG_STRLEN.
            Self::Argv(argv) => argv.iter().map(|arg| arg.len() + 1).max(),
        }
    }

    pub(crate) fn display(&self, shell_type: super::ShellType) -> String {
        match self {
            Self::Shell(script) => script.clone(),
            Self::Argv(argv) => argv
                .iter()
                .map(|arg| shell_type.quote(arg))
                .collect::<Vec<_>>()
                .join(" "),
        }
    }

    /// Like [`display`](Self::display) for text shown to users: argv quoting
    /// never exposes hk's internal cmd.exe placeholder. Shell scripts are
    /// returned verbatim.
    pub(crate) fn display_user(&self, shell_type: super::ShellType) -> String {
        match self {
            Self::Shell(script) => script.clone(),
            Self::Argv(argv) => argv
                .iter()
                .map(|arg| shell_type.quote_display(arg))
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

impl FromStr for Command {
    type Err = jdx_err::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::Shell(s.parse()?))
    }
}

impl Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spec(spec) => spec.command.fmt(f),
            Self::Shell(script) => script.fmt(f),
            Self::Argv(command) => write!(f, "{}", command.argv.join(" ")),
        }
    }
}

impl FromStr for Script {
    type Err = jdx_err::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            linux: None,
            macos: None,
            windows: None,
            other: Some(s.to_string()),
        })
    }
}

impl Display for Script {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let other = self.other.as_deref().unwrap_or_default();
        if cfg!(target_os = "macos") {
            write!(f, "{}", self.macos.as_deref().unwrap_or(other))
        } else if cfg!(target_os = "linux") {
            write!(f, "{}", self.linux.as_deref().unwrap_or(other))
        } else if cfg!(target_os = "windows") {
            write!(f, "{}", self.windows.as_deref().unwrap_or(other))
        } else {
            write!(f, "{other}")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CheckFirstCmd<'a> {
    Diff(&'a Command),
    ListFiles(&'a Command),
    Check(&'a Command),
}

impl<'a> CheckFirstCmd<'a> {
    pub(crate) fn command(self) -> &'a Command {
        match self {
            Self::Diff(command) | Self::ListFiles(command) | Self::Check(command) => command,
        }
    }
}

impl Step {
    /// Whether this step runs its check before its fix: when it sets
    /// `check_first` (and another step writes the same files), and always when
    /// its `check` and `fix` are the same command.
    pub fn check_first(&self) -> bool {
        self.check_first || self.check_is_fix()
    }

    /// Whether `check` and `fix` are the same command, as `hk migrate
    /// pre-commit` writes pre-commit fixers. Such a fixer exits 1 after
    /// fixing, and running it again is what lets it pass, so it always checks
    /// first, whether or not another step writes the same files.
    pub fn check_is_fix(&self) -> bool {
        matches!((&self.check, &self.fix),
            (Some(check), Some(fix)) if check.without_effect() == fix.without_effect())
    }

    /// Whether fix mode applies `check_diff` output instead of running `fix`.
    /// A step without `fix` has no other way to fix files.
    pub fn applies_check_diff(&self) -> bool {
        self.check_diff.is_some() && (self.apply_check_diff != Some(false) || self.fix.is_none())
    }

    /// Whether a fix run can change files through this step: it has a `fix`
    /// command, or a `check_diff` whose patch hk applies. Any other step only
    /// checks, and in a fix run its jobs wait for the fixers of their files.
    pub fn fixes(&self) -> bool {
        self.fix.is_some() || self.applies_check_diff()
    }

    /// Whether the jobs of this step wait, in a fix run, for the fixers of
    /// their files: it only checks, and it takes file locks. A stomp step
    /// takes none, so it waits for nothing.
    pub fn waits_for_fixers(&self) -> bool {
        !self.fixes() && !self.stomp
    }

    /// Whether fix mode can run `check_diff` under read locks and take write
    /// locks only on the files its patch names, to apply it. That needs a
    /// command declared read-only (`effect = "read"`); any other command could
    /// change files while other steps read them.
    pub fn diffs_under_read_locks(&self) -> bool {
        self.applies_check_diff()
            && !self.stomp
            && matches!(
                self.check_first_cmd(),
                Some(CheckFirstCmd::Diff(command)) if command.effect() == Some(CommandEffect::Read)
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_user_keeps_literal_placeholder_text_and_hides_injected_one() {
        let shell = RenderedCommand::Shell("echo %HK_CMD_PERCENT%".to_string());
        assert_eq!(
            shell.display_user(crate::step::ShellType::Bash),
            "echo %HK_CMD_PERCENT%"
        );
        let argv = RenderedCommand::Argv(vec!["type".to_string(), "100%.txt".to_string()]);
        assert_eq!(
            argv.display_user(crate::step::ShellType::Cmd),
            "\"type\" \"100%.txt\""
        );
        assert_eq!(
            argv.display(crate::step::ShellType::Cmd),
            "\"type\" \"100%HK_CMD_PERCENT%.txt\""
        );
    }

    #[test]
    fn command_spec_deserializes_shell_script_and_argv_commands() {
        let shell: Command = serde_json::from_value(serde_json::json!({
            "command": "tool --check",
            "effect": "read"
        }))
        .unwrap();
        assert_eq!(shell.effect(), Some(CommandEffect::Read));
        assert_eq!(shell.to_string(), "tool --check");

        let script: Command = serde_json::from_value(serde_json::json!({
            "command": {"linux": "tool-linux", "other": "tool"},
            "effect": "write"
        }))
        .unwrap();
        assert_eq!(script.effect(), Some(CommandEffect::Write));

        let argv: Command = serde_json::from_value(serde_json::json!({
            "command": {"argv": ["tool", "{{files}}"]},
            "effect": "destructive"
        }))
        .unwrap();
        assert_eq!(argv.effect(), Some(CommandEffect::Destructive));
        assert!(argv.is_argv());
    }

    #[test]
    fn legacy_commands_have_unknown_effect() {
        let shell: Command = "tool --check".parse().unwrap();
        let argv: Command = serde_json::from_value(serde_json::json!({
            "argv": ["tool", "--check"]
        }))
        .unwrap();

        assert_eq!(shell.effect(), None);
        assert_eq!(argv.effect(), None);
    }

    #[test]
    fn structured_argv_expands_file_lists_as_distinct_arguments() {
        let command = Command::Argv(ArgvCommand {
            argv: vec![
                "tool".to_string(),
                "--label={{color}}".to_string(),
                "{{files}}".to_string(),
                "{{workspace_files}}".to_string(),
            ],
        });
        let mut tctx = tera::Context::default();
        tctx.insert("color", "blue");
        tctx.insert("files_list", &vec!["a b.txt", "semi;colon.txt", "--help"]);
        tctx.insert("workspace_files_list", &vec!["src/lib.rs", "-x"]);

        assert_eq!(
            command.render(&tctx, None).unwrap(),
            RenderedCommand::Argv(vec![
                "tool".to_string(),
                "--label=blue".to_string(),
                "a b.txt".to_string(),
                "semi;colon.txt".to_string(),
                "./--help".to_string(),
                "src/lib.rs".to_string(),
                "./-x".to_string(),
            ])
        );
    }

    #[test]
    fn structured_argv_rejects_shell_prefix() {
        let command = Command::Argv(ArgvCommand {
            argv: vec!["tool".to_string()],
        });
        let prefix = CommandPrefix::Shell("env FOO=bar".to_string());

        let err = command
            .render(&tera::Context::default(), Some(&prefix))
            .unwrap_err();

        assert!(err.to_string().contains("cannot use a shell `prefix`"));
    }

    #[test]
    fn structured_argv_prepends_rendered_prefix_arguments() {
        let command = Command::Argv(ArgvCommand {
            argv: vec!["tool".to_string(), "{{files}}".to_string()],
        });
        let prefix = CommandPrefix::Argv(vec![
            "{{launcher}}".to_string(),
            "prefix value".to_string(),
            "$HOME".to_string(),
        ]);
        let mut tctx = tera::Context::default();
        tctx.insert("launcher", "mise");
        tctx.insert("files_list", &vec!["a b.txt", "semi;colon.txt"]);

        assert_eq!(
            command.render(&tctx, Some(&prefix)).unwrap(),
            RenderedCommand::Argv(vec![
                "mise".to_string(),
                "prefix value".to_string(),
                "$HOME".to_string(),
                "tool".to_string(),
                "a b.txt".to_string(),
                "semi;colon.txt".to_string(),
            ])
        );
    }

    #[test]
    fn shell_command_rejects_argv_prefix() {
        let command: Command = "echo ok".parse().unwrap();
        let prefix = CommandPrefix::Argv(vec!["mise".to_string(), "x".to_string()]);

        let err = command
            .render(&tera::Context::default(), Some(&prefix))
            .unwrap_err();

        assert!(err.to_string().contains("cannot use an argv `prefix`"));
    }

    #[test]
    fn argv_prefix_rejects_file_list_placeholders() {
        let command = Command::Argv(ArgvCommand {
            argv: vec!["tool".to_string()],
        });
        let prefix = CommandPrefix::Argv(vec!["mise".to_string(), "{{files}}".to_string()]);

        let err = command
            .render(&tera::Context::default(), Some(&prefix))
            .unwrap_err();

        assert!(err.to_string().contains("file-list placeholders"));
    }

    #[test]
    fn structured_argv_with_blank_executable_is_empty() {
        let command = Command::Argv(ArgvCommand {
            argv: vec!["  ".to_string(), "--flag".to_string()],
        });

        assert!(command.is_empty());
    }

    #[test]
    fn nested_command_specs_keep_the_most_restrictive_effect() {
        let command = Command::Spec(CommandSpec {
            effect: CommandEffect::Read,
            command: Box::new(Command::Spec(CommandSpec {
                effect: CommandEffect::Destructive,
                command: Box::new("true".parse().unwrap()),
            })),
        });

        assert_eq!(command.effect(), Some(CommandEffect::Destructive));
    }

    #[test]
    fn structured_argv_with_file_list_executable_is_invalid_not_empty() {
        let command = Command::Argv(ArgvCommand {
            argv: vec!["{{files}}".to_string()],
        });

        assert!(!command.is_empty());
        let err = command.render(&tera::Context::default(), None).unwrap_err();
        assert!(
            err.to_string()
                .contains("executable cannot be a file-list placeholder")
        );
    }

    #[test]
    fn structured_argv_rejects_unavailable_workspace_files() {
        let command = Command::Argv(ArgvCommand {
            argv: vec!["tool".to_string(), "{{workspace_files}}".to_string()],
        });

        let err = command.render(&tera::Context::default(), None).unwrap_err();

        assert!(
            err.to_string()
                .contains("`{{workspace_files}}` is unavailable")
        );
    }

    #[test]
    fn test_script_empty_windows_command() {
        // Test that an empty windows command results in an empty string on Windows
        let script = Script {
            linux: Some("linux_cmd".to_string()),
            macos: Some("macos_cmd".to_string()),
            windows: Some("".to_string()),
            other: None,
        };

        #[cfg(target_os = "windows")]
        {
            assert_eq!(script.to_string(), "");
            assert!(script.to_string().trim().is_empty());
        }

        #[cfg(not(target_os = "windows"))]
        {
            // On non-Windows, should use platform-specific command
            assert!(!script.to_string().is_empty());
        }
    }

    #[test]
    fn test_script_none_windows_command_with_other() {
        // Test that None windows with Some other falls back to other
        let script = Script {
            linux: None,
            macos: None,
            windows: None,
            other: Some("fallback_cmd".to_string()),
        };

        // On all platforms, should use the fallback
        assert_eq!(script.to_string(), "fallback_cmd");
    }

    #[test]
    fn test_script_all_none_produces_empty() {
        // Test that all None produces empty string
        let script = Script {
            linux: None,
            macos: None,
            windows: None,
            other: None,
        };

        assert_eq!(script.to_string(), "");
        assert!(script.to_string().trim().is_empty());
    }
}
