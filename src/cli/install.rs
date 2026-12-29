use crate::{Result, config::Config, env, git_util};
use jdx_err::bail;
use log::{info, warn};
use std::ffi::{OsStr, OsString};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Hook events installed by default for `hk install --global` when no project
/// config is available to enumerate a more specific set.
const CORE_GLOBAL_EVENTS: &[&str] = &["commit-msg", "pre-commit", "pre-push", "prepare-commit-msg"];

/// Set up git hooks to run hk.
///
/// The recommended setup is `hk install --global`, which installs hooks
/// once into the user's global git config (`~/.gitconfig`, or
/// `~/.config/git/config` when that is the one git uses) so every
/// repository on the machine picks them up automatically. In a project
/// without an `hk.pkl`, the installed hook exits silently — no-op — so
/// it's safe to enable everywhere. Requires Git 2.54+.
///
/// Without `--global`, hooks are installed into the current repo only.
/// On Git 2.54+ this uses config-based hooks (`hook.<name>.command`),
/// which keeps `.git/hooks/` untouched and composes cleanly with other
/// hook managers. On older Git it falls back to writing script shims.
///
/// If hk is already configured globally (any `hook.hk-*` entry in the
/// global git config), the per-repo install is skipped — and any stale
/// local hooks are cleaned up — so the global install remains the
/// single source of truth and hk doesn't fire twice per event. Pass
/// `--force-local` to install local hooks anyway. The skip does not apply
/// with `--legacy` or on Git older than 2.54, which cannot read the global
/// hooks: there the local script shims are installed.
#[derive(Debug, usage_rs::Args)]
#[usage(effect = "write")]
pub struct Install {
    /// Install local hooks even when hk is already configured globally
    /// (any `hook.hk-*` entry in the global git config). By default a per-repo
    /// install is skipped in that case to avoid hk firing twice per
    /// event. Not compatible with `--global`.
    #[usage(long, verbatim_doc_comment, conflicts = "--global")]
    force_local: bool,

    /// Recommended. Install in the global git config so every repo
    /// on this machine gets hk hooks. Requires Git 2.54 or newer. In
    /// repos without an `hk.pkl`, the installed hook is a silent no-op.
    #[usage(long, verbatim_doc_comment)]
    global: bool,

    /// Force using the legacy `.git/hooks/` script shims instead of Git
    /// 2.54+ config-based hooks. Installs the shims even when hk is already
    /// configured globally, because Git older than 2.54 does not read global
    /// hooks. On Git 2.54+, hk then runs twice for each event that has both
    /// a global hook and a shim. Not compatible with `--global`.
    #[usage(long, verbatim_doc_comment, conflicts = "--global")]
    legacy: bool,

    /// With the legacy `.git/hooks/` script shims, replace an existing hook
    /// that hk did not write, and replace a symlinked hook with a regular
    /// file (the symlink's target is left alone). By default hk refuses to
    /// install if any target is a hook it did not write or a symlink, and
    /// installs nothing.
    #[usage(long, verbatim_doc_comment, conflicts = "--global")]
    force: bool,

    /// Run hooks through `mise x` so mise-managed tools are available
    /// without activating mise in the shell.
    ///
    /// Set HK_MISE=1 to make this the default behavior.
    #[usage(long, verbatim_doc_comment)]
    mise: bool,
}

impl Install {
    pub async fn run(&self) -> Result<()> {
        let use_mise = *env::HK_MISE || self.mise;

        if self.global {
            if !git_util::git_at_least(2, 54) {
                bail!(
                    "`hk install --global` requires Git 2.54+ (config-based hooks). Detected git version does not support this. Upgrade git, or install per-repo with `hk install`."
                );
            }
            let command = global_hook_command(use_mise)?;
            let events = global_hook_events()?;
            return install_global(&events, &command);
        }

        // A global install only helps a git that reads config-based hooks
        // (2.54+). `--legacy` asks for script shims, and an older git cannot
        // read the global hooks, so skipping the local install would leave
        // that git with no hook at all. An unparseable version is not assumed
        // to be old: keep the skip rather than risk running hk twice.
        let global_hooks_usable = !self.legacy
            && git_util::git_version().is_none_or(|(major, minor, _)| (major, minor) >= (2, 54));
        if !self.force_local && global_hooks_usable && has_global_hk_hooks()? {
            let _config_lock = lock_local_config()?;
            // The global install is the single source of truth; clean up any
            // stale local install so it doesn't double-fire alongside global.
            let removed = remove_local_hooks()?;
            if removed > 0 {
                info!(
                    "hk hooks already configured globally ({}); removed {removed} stale local hook(s) and did not install new ones. Pass `--force-local` to install per-repo hooks anyway.",
                    global_hooks_config_file()
                );
            } else {
                info!(
                    "hk hooks already configured globally ({}); skipping local install. Pass `--force-local` to install per-repo hooks anyway.",
                    global_hooks_config_file()
                );
            }
            return Ok(());
        }

        let command = local_hook_command(use_mise);
        let path_fallback = local_path_fallback(use_mise);
        let use_config_hooks = !self.legacy && git_util::git_at_least(2, 54);

        // Load and validate the project config before touching anything, so a
        // broken `hk.pkl` doesn't leave the repo with its prior hooks removed.
        let config = Config::get()?;
        let events = hook_events(&config);

        // Legacy shims live in files other tools and people also own. Check
        // every target before removing or writing anything, so a refusal
        // leaves the repository exactly as it was.
        if !use_config_hooks {
            check_legacy_targets(&events, self.force)?;
        }

        // Git locks each config write separately. Hold a separate lock across
        // the entire removal and installation so concurrent hk processes
        // cannot observe or overwrite each other's partial installs.
        let _config_lock = lock_local_config()?;
        if events.is_empty() {
            let removed = remove_local_hooks()?;
            if removed > 0 {
                warn!(
                    "no hooks configured in hk.pkl — removed {removed} previously-installed hk hook(s) and did not install any new ones"
                );
            } else if config.hooks.is_empty() {
                warn!(
                    "no hooks configured in hk.pkl — nothing to install. Add steps to hk.pkl first (`hk init --force` re-detects linters)"
                );
            } else {
                warn!(
                    "no installable hooks are enabled in hk.pkl — only `check`/`fix` or disabled hooks are defined, so nothing to install. Enable a hook such as `pre-commit` (see https://hk.jdx.dev/configuration)"
                );
            }
            return Ok(());
        }

        // Clean up any prior installation so modes don't accumulate.
        if use_config_hooks {
            install_local_config(&events, &command, path_fallback.as_deref())?;
            note_global_overlap(&events);
            Ok(())
        } else {
            // Shims are written as text; a directory name that is not valid
            // UTF-8 would be altered, so leave the fallback out of them
            // rather than point it wrong. Config hooks carry the raw bytes.
            let shim_fallback = path_fallback
                .as_deref()
                .filter(|dir| dir.to_str().is_some());
            // The same goes for the command itself, which holds mise's path
            // under `--mise`: keep the bare launcher rather than write a
            // lossy path that would break every hook.
            let (command, shim_fallback) = if command.to_str().is_some() {
                (command, shim_fallback)
            } else {
                (OsString::from("mise x -- hk"), None)
            };
            install_local_shims(&events, &command, shim_fallback, self.force)
        }
    }
}

/// The directory legacy hook shims are written to.
fn legacy_hooks_dir(create: bool) -> Result<PathBuf> {
    let git_path = git_util::find_git_path()?;
    let hooks = match git_util::worktree_hooks_path() {
        Some(path) => path,
        None => {
            check_hooks_path_config()?;
            git_util::resolve_git_hooks_dir(&git_path)?
        }
    };
    // A missing or deleted hooks directory is recreated, as writing the
    // shim directly used to do.
    if create {
        xx::file::mkdirp(&hooks)?;
    }
    Ok(hooks)
}

/// Whether `content` is a hook script written by hk.
///
/// Matches the `HK=0` guard that every hk-written shim has. This is more
/// specific than `hk run` alone, which could appear in an unrelated
/// user-written hook.
fn is_hk_shim(content: &str) -> bool {
    content.contains(r#"test "${HK:-1}" = "0""#) && content.contains("hk run")
}

/// Why `path` must not be written as a legacy hook shim, if it must not.
/// Fails if an existing hook cannot be read, rather than guessing who wrote it.
fn legacy_target_problem(path: &Path) -> Result<Option<String>> {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return Ok(None);
    };
    if meta.file_type().is_symlink() {
        return Ok(Some(format!(
            "{} is a symlink (writing it would modify the file it points to)",
            path.display()
        )));
    }
    if !meta.is_file() {
        return Ok(Some(format!("{} is not a regular file", path.display())));
    }
    let bytes = std::fs::read(path)
        .map_err(|err| jdx_err::err!("could not read existing hook {}: {err}", path.display()))?;
    if !is_hk_shim(&String::from_utf8_lossy(&bytes)) {
        return Ok(Some(format!(
            "{} is a hook that hk did not write",
            path.display()
        )));
    }
    Ok(None)
}

/// Refuse a legacy install that would overwrite a hook hk did not write, or
/// write through a symlink, unless `force` is set. Looks at every target
/// first and reports all problems at once.
fn check_legacy_targets(events: &[String], force: bool) -> Result<()> {
    if force || events.is_empty() {
        return Ok(());
    }
    let hooks = legacy_hooks_dir(false)?;
    let mut problems = Vec::new();
    for event in events {
        if let Some(problem) = legacy_target_problem(&hooks.join(event))? {
            problems.push(problem);
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    bail!(
        "refusing to install hooks, nothing was changed:\n  {}\nMove these hooks out of the way, or pass `--force` to replace them.",
        problems.join("\n  ")
    );
}

/// Returns true if any `hook.hk-*.command` entry is set in the global git config.
/// Used to short-circuit the per-repo install when a global one is already
/// in place (overridable with `--force-local`).
fn has_global_hk_hooks() -> Result<bool> {
    let output = Command::new("git")
        .args([
            "config",
            "--global",
            "--name-only",
            "--get-regexp",
            "^hook\\.hk-.*\\.command$",
        ])
        .output()?;
    // git config --get-regexp: 0 = matches, 1 = no matches, ≥2 = real error.
    match output.status.code().unwrap_or(1) {
        0 => Ok(!output.stdout.is_empty()),
        1 => Ok(false),
        code => {
            bail!(
                "git config --get-regexp failed (exit {}): {}",
                code,
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }
}

/// The file holding hk's global hooks, for messages. `git config --global`
/// writes to `$GIT_CONFIG_GLOBAL`, `~/.gitconfig`, or
/// `$XDG_CONFIG_HOME/git/config` when only that one exists, so ask git
/// instead of assuming `~/.gitconfig`. `--global` also reads only that one
/// file, so the origin is the file hk's install and uninstall change.
pub(crate) fn global_hooks_config_file() -> String {
    Command::new("git")
        .args([
            "config",
            "--global",
            "--show-origin",
            "--null",
            "--get-regexp",
            "^hook\\.hk-.*\\.command$",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            // With --null each entry starts `file:<path>\0`.
            let origin = output.stdout.split(|&b| b == 0).next()?;
            let path = std::str::from_utf8(origin).ok()?.strip_prefix("file:")?;
            Some(xx::file::display_path(Path::new(path)))
        })
        .unwrap_or_else(|| "the global git config".to_string())
}

/// The first executable `mise` on `PATH`, as an absolute path. A relative
/// `PATH` entry is resolved against the current directory, since Git runs the
/// hook from elsewhere; symlinks are left alone so the path stays stable.
#[cfg(windows)]
const MISE_FILE_NAMES: &[&str] = &["mise.exe", "mise.cmd", "mise.bat", "mise"];
#[cfg(not(windows))]
const MISE_FILE_NAMES: &[&str] = &["mise"];

fn find_mise() -> Option<PathBuf> {
    find_mise_in(&std::env::var_os("PATH")?, std::env::current_dir().ok())
}

fn find_mise_in(path: &OsStr, cwd: Option<PathBuf>) -> Option<PathBuf> {
    std::env::split_paths(path).find_map(|dir| {
        let dir = if dir.is_absolute() {
            dir
        } else {
            cwd.as_ref()?.join(dir)
        };
        MISE_FILE_NAMES
            .iter()
            .map(|name| dir.join(name))
            .find(|candidate| is_executable_file(candidate))
    })
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.is_file() && meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        meta.is_file()
    }
}

fn local_hook_command(use_mise: bool) -> OsString {
    if use_mise {
        match find_mise() {
            // Unlike the global launcher, keep `mise x -- hk` (no tool named)
            // so every pinned tool is installed on demand, as before.
            Some(mise) => {
                let mut command = shell_path_for_command(&mise);
                command.push(" x -- hk");
                command
            }
            // Without a resolvable mise, rely on it being on Git's `PATH`.
            None => OsString::from("mise x -- hk"),
        }
    } else {
        OsString::from("hk")
    }
}

/// The directory hook commands append to `PATH` so a bare `hk` still resolves
/// when Git is launched with a minimal `PATH` (GUI Git clients, IDEs), where
/// the user's shell `PATH` is not present. It is appended, so an `hk` the
/// environment already provides keeps priority. With `--mise` it is mise's
/// directory: the launcher runs mise by absolute path, and steps that call
/// `mise` need it on `PATH` too.
fn local_path_fallback(use_mise: bool) -> Option<PathBuf> {
    if use_mise {
        return find_mise()
            .and_then(|mise| mise.parent().map(Path::to_path_buf))
            .filter(|dir| dir.is_absolute());
    }
    let exe = std::env::current_exe().ok()?;
    let hk = stable_hk_path(&exe, std::env::var_os("PATH"));
    hk.parent().map(Path::to_path_buf)
}

/// A path to the running hk that survives upgrades.
///
/// `current_exe()` is the resolved binary, such as
/// `~/.local/share/mise/installs/hk/2.3.1/bin/hk` or a Homebrew Cellar path.
/// That version's directory is deleted when the version is pruned or
/// upgraded, and every hook then fails with `hk: not found`. Prefer, in order:
/// the mise shim, which resolves the active version when it runs, if hk is a
/// mise install; or the `hk` on `PATH` that points at this same binary (a
/// Homebrew or package-manager symlink). Otherwise use the binary itself.
fn stable_hk_path(exe: &Path, path_var: Option<OsString>) -> PathBuf {
    if let Some(shim) = mise_shim_for(exe) {
        return shim;
    }
    let exe_real = exe.canonicalize().unwrap_or_else(|_| exe.to_path_buf());
    let name = exe.file_name().unwrap_or(OsStr::new("hk"));
    for dir in path_var.iter().flat_map(std::env::split_paths) {
        if !dir.is_absolute() {
            continue;
        }
        let candidate = dir.join(name);
        // The binary's own (versioned) directory on PATH is not a stable
        // link: only a symlink to it survives the version being removed.
        let is_link =
            std::fs::symlink_metadata(&candidate).is_ok_and(|meta| meta.file_type().is_symlink());
        if is_link && candidate.canonicalize().is_ok_and(|real| real == exe_real) {
            return candidate;
        }
    }
    exe.to_path_buf()
}

/// The mise shim for `exe` when it is inside mise's `installs` directory.
fn mise_shim_for(exe: &Path) -> Option<PathBuf> {
    let components: Vec<_> = exe.components().collect();
    // `<data dir>/installs/<tool>/<version>/...`: the tool must be hk. A
    // custom data dir may itself contain an `installs` component, so look
    // for the first `installs` that is followed by `hk`.
    let installs = (0..components.len().saturating_sub(1)).find(|&i| {
        components[i].as_os_str() == "installs" && components[i + 1].as_os_str() == "hk"
    })?;
    let data_dir: PathBuf = components[..installs].iter().collect();
    let shim = data_dir.join("shims").join(exe.file_name()?);
    std::fs::symlink_metadata(&shim).ok().map(|_| shim)
}

fn global_hook_command(use_mise: bool) -> Result<OsString> {
    if use_mise {
        let mise = find_mise()
            .ok_or_else(|| jdx_err::err!("could not find mise on PATH for global hook install"))?;
        Ok(global_mise_launcher(&mise))
    } else {
        let hk = stable_hk_path(&std::env::current_exe()?, std::env::var_os("PATH"));
        Ok(hk_hook_command(&hk))
    }
}

fn global_hook_events() -> Result<Vec<String>> {
    if Config::project_config_exists() {
        return Ok(hook_events(&Config::get()?));
    }
    Ok(CORE_GLOBAL_EVENTS
        .iter()
        .map(|event| event.to_string())
        .collect())
}

fn hook_events(config: &Config) -> Vec<String> {
    config
        .hooks
        .iter()
        .filter(|(name, hook)| hook.enabled && name.as_str() != "check" && name.as_str() != "fix")
        .map(|(name, _)| name.clone())
        .collect()
}

fn hk_hook_command(hk: &Path) -> OsString {
    shell_path_for_command(hk)
}

/// The global `--mise` hook command. `mise x` puts the pinned tools on `PATH`
/// but not mise itself, so steps that run `mise run ...` would fail when Git
/// starts without mise on `PATH` (GUI clients, IDEs). Append mise's directory
/// after the tool paths so it never shadows a pinned tool.
fn global_mise_launcher(mise: &Path) -> OsString {
    let command = mise_hook_command(mise);
    match mise.parent().filter(|dir| dir.is_absolute()) {
        Some(dir) => {
            let mut with = OsString::from(r#"PATH="$PATH":"#);
            with.push(shell_path_for_command(dir));
            with.push(" ");
            with.push(command);
            with
        }
        None => command,
    }
}

fn mise_hook_command(mise: &Path) -> OsString {
    let mut command = shell_path_for_command(mise);
    command.push(" x hk -- hk");
    command
}

fn shell_path_for_command(path: &Path) -> OsString {
    if let Some(home_relative) = home_relative_command_path(path) {
        return home_relative;
    }
    shell_quote_path(path)
}

fn home_relative_command_path(path: &Path) -> Option<OsString> {
    let home = dirs::home_dir()?;
    let relative = path.strip_prefix(home).ok()?;
    if relative.as_os_str().is_empty() || !is_shell_safe_path(relative) {
        return None;
    }

    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let mut path = b"~/".to_vec();
        path.extend_from_slice(relative.as_os_str().as_bytes());
        Some(OsString::from_vec(path))
    }

    #[cfg(not(unix))]
    {
        Some(OsString::from(format!("~/{}", relative.display())))
    }
}

fn is_shell_safe_path(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;

        path.as_os_str().as_bytes().iter().all(is_shell_safe_byte)
    }

    #[cfg(not(unix))]
    {
        path.to_string_lossy()
            .bytes()
            .all(|b| is_shell_safe_byte(&b))
    }
}

fn is_shell_safe_byte(b: &u8) -> bool {
    matches!(
        b,
        b'a'..=b'z'
            | b'A'..=b'Z'
            | b'0'..=b'9'
            | b'_'
            | b'@'
            | b'%'
            | b'+'
            | b'='
            | b':'
            | b','
            | b'.'
            | b'/'
            | b'-'
    )
}

fn shell_quote_path(path: &Path) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let bytes = path.as_os_str().as_bytes();
        if bytes.iter().all(is_shell_safe_byte) {
            return OsString::from_vec(bytes.to_vec());
        }

        let mut quoted = vec![b'\''];
        for b in bytes {
            if *b == b'\'' {
                quoted.extend_from_slice(b"'\\''");
            } else {
                quoted.push(*b);
            }
        }
        quoted.push(b'\'');
        OsString::from_vec(quoted)
    }

    #[cfg(not(unix))]
    {
        let path = path.to_string_lossy();
        if path.bytes().all(|b| is_shell_safe_byte(&b)) {
            OsString::from(path.as_ref())
        } else {
            OsString::from(format!("'{}'", path.replace('\'', r#"'\''"#)))
        }
    }
}
/// Local and global installs share the hook name `hk-<event>`. Git keeps a
/// single `command` per hook name and the repo-local value replaces the global
/// one, so a forced local install does not fire hk twice. It also means
/// `hook.hk-<event>.enabled = false` would switch off the local hook as well,
/// so tell the user about the override instead of suggesting that setting.
fn note_global_overlap(events: &[String]) {
    let mut overlapping: Vec<&str> = Vec::new();
    for event in events {
        let key = format!("hook.hk-{event}.command");
        if let Ok(output) = Command::new("git")
            .args(["config", "--global", "--get", key.as_str()])
            .output()
            && output.status.success()
            && !output.stdout.is_empty()
        {
            overlapping.push(event);
        }
    }
    if overlapping.is_empty() {
        return;
    }
    // `enabled = false` in any scope switches the hook name off, and a local
    // command does not override it.
    let (disabled, active): (Vec<&str>, Vec<&str>) = overlapping.into_iter().partition(|event| {
        let key = format!("hook.hk-{event}.enabled");
        Command::new("git")
            .args(["config", "--type=bool", "--get", key.as_str()])
            .output()
            .is_ok_and(|o| {
                o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "false"
            })
    });
    if !active.is_empty() {
        info!(
            "global hooks ({}) also exist for: {}. In this repo the local hook replaces the global one, so hk runs once per event. `hk uninstall` here would go back to the global hooks, but it removes every local hk hook in this repo, including events with no global hook; `hk install --force-local` adds them back.",
            global_hooks_config_file(),
            active.join(", ")
        );
    }
    if !disabled.is_empty() {
        warn!(
            "git runs no hk hook for: {} because `hook.hk-<event>.enabled` is false in your git config. To enable: {}",
            disabled.join(", "),
            disabled
                .iter()
                .map(|e| format!("`git config --local hook.hk-{e}.enabled true`"))
                .collect::<Vec<_>>()
                .join(" ; ")
        );
    }
}

fn install_global(events: &[String], command: &OsStr) -> Result<()> {
    remove_config_entries("--global")?;
    for event in events {
        write_config_hook("--global", command, event, true)?;
    }
    info!(
        "Installed hk global hooks in {} for: {}",
        global_hooks_config_file(),
        events.join(", ")
    );
    info!(
        "In repos without an hk.pkl, hk exits silently — add one with `hk init` to enable hooks."
    );
    Ok(())
}

fn install_local_config(
    events: &[String],
    command: &OsStr,
    path_fallback: Option<&Path>,
) -> Result<()> {
    let command = with_path_fallback(command, path_fallback);
    let shims = local_shims()?;
    // Switch one event at a time, and overwrite its existing config hook rather
    // than remove it first, so a failure anywhere leaves each event with one
    // hook. Nothing relies on undoing a config write: whatever made Git refuse
    // one, such as `config.lock`, would block the undo as well.
    for event in events {
        write_config_hook("--local", &command, event, false)?;
        info!("Installed hk hook via git config: hook.hk-{event}.command");
        if let Some(shim) = shims.iter().find(|shim| shim.ends_with(event))
            && let Err(err) = remove_shims(std::slice::from_ref(shim))
        {
            undo_config_hook_with_shim(event);
            return Err(err);
        }
    }
    remove_stale_shims(&shims, events)?;
    let written: Vec<String> = events
        .iter()
        .flat_map(|event| ["command", "event"].map(|key| format!("hook.hk-{event}.{key}")))
        .collect();
    remove_config_entries_except("--local", &written)?;
    Ok(())
}

fn install_local_shims(
    events: &[String],
    command: &OsStr,
    path_fallback: Option<&Path>,
    force: bool,
) -> Result<()> {
    let hooks = legacy_hooks_dir(true)?;
    let old_shims = local_shims()?;
    // Write every new shim to a temp file before removing the installed hooks,
    // so an unusable hooks directory fails while they are still in place.
    let mut staged = Vec::new();
    for event in events {
        let hook_file = hooks.join(event);
        // The rename below cannot replace a directory, even under `--force`.
        if std::fs::symlink_metadata(&hook_file).is_ok_and(|meta| meta.is_dir()) {
            bail!(
                "{} is a directory, so no hooks were changed; move it out of the way",
                hook_file.display()
            );
        }
        // The temp file has a random name and is created exclusively, so a
        // symlink planted at a guessed name can't redirect the write.
        let mut temp = tempfile::Builder::new()
            .prefix(&format!(".{event}.hk-install-"))
            .tempfile_in(&hooks)?;
        std::io::Write::write_all(
            &mut temp,
            git_hook_content(&command.to_string_lossy(), event, path_fallback).as_bytes(),
        )?;
        // The temp file starts private (0600); hooks are world-readable and
        // executable, as when the shim was written directly.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(temp.path(), std::fs::Permissions::from_mode(0o755))?;
        }
        #[cfg(not(unix))]
        xx::file::make_executable(temp.path())?;
        staged.push((event, hook_file, temp));
    }
    // Switch one event at a time. Removing a config section is one write, so if
    // Git refuses it the event keeps its config hook.
    let config_keys = config_keys("--local")?;
    for (event, hook_file, temp) in staged {
        // Another process can change the hook after the up-front check, so
        // look again right before writing.
        if !force && let Some(problem) = legacy_target_problem(&hook_file)? {
            bail!("{problem}; pass `--force` to replace it");
        }
        let section = format!("hook.hk-{event}");
        if config_keys
            .iter()
            .any(|key| key.starts_with(&format!("{section}.")))
        {
            run_git(["config", "--local", "--remove-section", section.as_str()])?;
        }
        // Write a new file and rename it over the hook. A rename replaces a
        // symlink (even a dangling one) instead of following it, so the
        // link's target is never written.
        temp.persist(&hook_file).map_err(|err| err.error)?;
        info!("Installed hk hook: {}", hook_file.display());
    }
    remove_local_config_entries()?;
    remove_stale_shims(&old_shims, events)?;
    Ok(())
}

/// Write both `hook.hk-<event>.command` and `hook.hk-<event>.event` at the
/// given scope (`--local` or `--global`).
fn write_config_hook(
    scope: &str,
    command: &OsStr,
    event: &str,
    staged_pre_commit: bool,
) -> Result<()> {
    let name = format!("hk-{event}");
    let cmd_key = format!("hook.{name}.command");
    let event_key = format!("hook.{name}.event");
    // Mirror the shim's HK=0 escape hatch so users can still disable hooks
    // with `HK=0 git commit` under config-based hooks.
    let mut cmd_value = OsString::from(r#"test "${HK:-1}" = "0" || "#);
    cmd_value.push(command);
    cmd_value.push(hook_run_args(event, staged_pre_commit));

    // Replace every value, .event being multi-valued, so a re-install is
    // idempotent.
    run_git([
        OsString::from("config"),
        OsString::from(scope),
        OsString::from("--replace-all"),
        OsString::from(cmd_key.as_str()),
        cmd_value,
    ])?;
    run_git([
        OsString::from("config"),
        OsString::from(scope),
        OsString::from("--replace-all"),
        OsString::from(event_key.as_str()),
        OsString::from(event),
    ])?;
    Ok(())
}

fn remove_local_config_entries() -> Result<usize> {
    remove_config_entries("--local")
}

/// Remove every hk hook from this repository, config entries and shims, and
/// return how many there were.
///
/// The shims are only looked up at first, so an unreadable hooks directory
/// fails before anything changes. Then the config goes first, because Git can
/// refuse to write it: Git 2.98+ does for a read-only file, and any version
/// does while `config.lock` exists. Failing there leaves the shims in place, so
/// the repository keeps its hooks.
pub(crate) fn remove_local_hooks() -> Result<usize> {
    let shims = local_shims()?;
    Ok(remove_local_config_entries()? + remove_shims(&shims)?)
}

/// After failing to delete an event's shim, drop its new config hook if Git
/// still runs the shim, so it does not run hk twice.
/// Best effort: the failure that got here is the one worth reporting.
fn undo_config_hook_with_shim(event: &str) {
    // Ask git where it looks for hooks. With `core.hooksPath` set that is not
    // always where hk writes shims, and a shim git ignores replaces nothing.
    let Ok(hooks) = git_path("hooks") else {
        return;
    };
    let shim = Path::new(&hooks).join(event);
    // Git also skips a hook file that is not executable.
    if !is_executable_file(&shim)
        || !xx::file::read_to_string(&shim).is_ok_and(|content| is_hk_shim(&content))
    {
        return;
    }
    let section = format!("hook.hk-{event}");
    let _ = Command::new("git")
        .args(["config", "--local", "--remove-section", section.as_str()])
        .output();
}

/// `git rev-parse --git-path <name>`, which resolves the shared files of
/// linked worktrees and honors GIT_DIR and `core.hooksPath`.
fn git_path(name: &str) -> Result<OsString> {
    let output = Command::new("git")
        .args(["rev-parse", "--git-path", name])
        .output()?;
    if !output.status.success() {
        bail!(
            "git rev-parse --git-path {name} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let mut path = output.stdout;
        while matches!(path.last(), Some(b'\n' | b'\r')) {
            path.pop();
        }
        Ok(OsString::from_vec(path))
    }
    #[cfg(not(unix))]
    Ok(OsString::from(String::from_utf8(output.stdout)?.trim_end()))
}

pub(crate) fn lock_local_config() -> Result<File> {
    // Not a path built from the working tree: see `git_path`.
    let config = git_path("config")?;
    #[cfg(unix)]
    let config_mode = {
        use std::os::unix::fs::PermissionsExt;
        (std::fs::metadata(Path::new(&config))?.permissions().mode() & 0o666) | 0o200
    };
    let mut lock_path = config;
    lock_path.push(".hk-install.lock");
    let lock_path = Path::new(&lock_path);
    let lock = match OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(lock_path)
    {
        Ok(lock) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                // Preserve the config's shared permissions despite the
                // process umask. Keep owner write access even if the config
                // itself is read-only: Git before 2.98 replaces such a
                // config, and later installs still need to open this lock.
                lock.set_permissions(std::fs::Permissions::from_mode(config_mode))?;
            }
            lock
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            // Another process may see a new file before its creator has
            // applied shared-repository permissions.
            let mut attempts = 0;
            loop {
                match OpenOptions::new().write(true).open(lock_path) {
                    Ok(lock) => break lock,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::PermissionDenied
                            && attempts < 10 =>
                    {
                        attempts += 1;
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                    Err(error) => return Err(error.into()),
                }
            }
        }
        Err(error) => return Err(error.into()),
    };
    lock.lock()?;
    Ok(lock)
}

/// The `hook.hk-*` keys set at `scope`, repeated for multi-valued keys.
fn config_keys(scope: &str) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args([
            "config",
            scope,
            "--name-only",
            "--get-regexp",
            "^hook\\.hk-",
        ])
        .output()?;
    // git config --get-regexp: 0 = matches, 1 = no matches, ≥2 = real error
    // (e.g. unreadable config). Don't conflate "nothing to remove" with a
    // failed uninstall.
    let code = output.status.code().unwrap_or(1);
    if code == 1 {
        return Ok(vec![]);
    }
    if !output.status.success() {
        bail!(
            "git config --get-regexp failed (exit {}): {}",
            code,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect())
}

pub(crate) fn remove_config_entries(scope: &str) -> Result<usize> {
    remove_config_entries_except(scope, &[])
}

/// Remove the `hook.hk-*` entries at `scope` whose keys are not in `keep`.
fn remove_config_entries_except(scope: &str, keep: &[String]) -> Result<usize> {
    // Dedupe since multi-valued keys appear once per value.
    let mut seen = std::collections::BTreeSet::new();
    let mut removed = 0;
    for key in config_keys(scope)? {
        if !keep.contains(&key) && seen.insert(key.clone()) {
            run_git(["config", scope, "--unset-all", key.as_str()])?;
            // Count one per hook event, not one per key (command + event).
            if key.ends_with(".command") {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

/// The hook scripts in this repository that hk wrote.
fn local_shims() -> Result<Vec<PathBuf>> {
    let git_path = match git_util::find_git_path() {
        Ok(p) => p,
        Err(_) => return Ok(vec![]),
    };
    let hooks = match git_util::worktree_hooks_path() {
        Some(path) => path,
        None => git_util::resolve_git_hooks_dir(&git_path)?,
    };
    if !hooks.is_dir() {
        return Ok(vec![]);
    }
    let mut shims = xx::file::ls(&hooks)?;
    shims.retain(|p| xx::file::read_to_string(p).is_ok_and(|content| is_hk_shim(&content)));
    Ok(shims)
}

/// Remove `shims` for events that `events` does not have.
fn remove_stale_shims(shims: &[PathBuf], events: &[String]) -> Result<()> {
    for shim in shims {
        if !events.iter().any(|event| shim.ends_with(event)) {
            remove_shims(std::slice::from_ref(shim))?;
        }
    }
    Ok(())
}

fn remove_shims(shims: &[PathBuf]) -> Result<usize> {
    let mut removed = 0;
    for shim in shims {
        // Another tool can have replaced the hook since it was looked up.
        if xx::file::read_to_string(shim).is_ok_and(|content| is_hk_shim(&content)) {
            xx::file::remove_file(shim)?;
            info!("removed hook: {}", xx::file::display_path(shim));
            removed += 1;
        }
    }
    Ok(removed)
}

fn run_git<I, S>(args: I) -> Result<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let args: Vec<OsString> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_os_string())
        .collect();
    let status = Command::new("git").args(&args).status()?;
    if !status.success() {
        let args = args
            .iter()
            .map(|arg| arg.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        bail!("git {args} failed");
    }
    Ok(())
}

fn git_hook_content(hk: &str, hook: &str, path_fallback: Option<&Path>) -> String {
    match path_fallback {
        // The braces keep the `HK=0` escape hatch on one line.
        Some(dir) => format!(
            r#"#!/bin/sh
test "${{HK:-1}}" = "0" || {{ PATH="$PATH":{}; export PATH; exec {hk} run {hook} --from-hook "$@"; }}
"#,
            shell_quote_path(dir).to_string_lossy()
        ),
        None => format!(
            r#"#!/bin/sh
test "${{HK:-1}}" = "0" || exec {hk} run {hook} --from-hook "$@"
"#,
        ),
    }
}

/// `command` run with `dir` appended to `PATH`, for a hook command string
/// that Git runs through the shell.
fn with_path_fallback(command: &OsStr, dir: Option<&Path>) -> OsString {
    let Some(dir) = dir else {
        return command.to_os_string();
    };
    let mut with = OsString::from(r#"PATH="$PATH":"#);
    with.push(shell_quote_path(dir));
    with.push(" ");
    with.push(command);
    with
}

fn hook_run_args(event: &str, staged_pre_commit: bool) -> OsString {
    let staged = if staged_pre_commit && event == "pre-commit" {
        " --staged"
    } else {
        ""
    };
    // Config-based hooks receive their hook arguments from Git automatically.
    // Forwarding "$@" here would pass every argument twice.
    OsString::from(format!(r#" run {event} --from-hook{staged}"#))
}

fn check_hooks_path_config() -> Result<()> {
    let check_config = |scope: &str| -> Result<Option<String>> {
        let output = Command::new("git")
            .args(["config", scope, "--get", "core.hooksPath"])
            .output()?;

        if output.status.success() {
            let value = String::from_utf8(output.stdout)?.trim().to_string();
            if !value.is_empty() {
                return Ok(Some(value));
            }
        }
        Ok(None)
    };

    let mut warnings = Vec::new();

    if let Ok(Some(path)) = check_config("--global") {
        warnings.push(format!(
            "core.hooksPath is set globally to '{}'. This may prevent hk hooks from running.",
            path
        ));
        warnings
            .push("Run 'git config --global --unset-all core.hooksPath' to remove it.".to_string());
    }

    if let Ok(Some(path)) = check_config("--local") {
        warnings.push(format!(
            "core.hooksPath is set locally to '{}'. This may prevent hk hooks from running.",
            path
        ));
        warnings
            .push("Run 'git config --local --unset-all core.hooksPath' to remove it.".to_string());
    }

    for warning in &warnings {
        warn!("{}", warning);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn global_hk_command_uses_quoted_absolute_path() {
        assert_eq!(
            hk_hook_command(Path::new("/tmp/hk bin/hk")).to_string_lossy(),
            "'/tmp/hk bin/hk'"
        );
    }

    #[test]
    fn global_mise_command_requests_hk_tool_explicitly() {
        assert_eq!(
            mise_hook_command(Path::new("/opt/homebrew/bin/mise")).to_string_lossy(),
            "/opt/homebrew/bin/mise x hk -- hk"
        );
    }

    // `/opt/...` is not an absolute path on Windows, so the fallback is skipped there.
    #[cfg(unix)]
    #[test]
    fn global_mise_launcher_appends_mise_dir_to_path() {
        assert_eq!(
            global_mise_launcher(Path::new("/opt/homebrew/bin/mise")).to_string_lossy(),
            r#"PATH="$PATH":/opt/homebrew/bin /opt/homebrew/bin/mise x hk -- hk"#
        );
    }

    #[test]
    fn global_hook_command_uses_tilde_for_home_relative_paths() {
        let home = dirs::home_dir().expect("home directory should exist");

        assert_eq!(
            hk_hook_command(&home.join(".local/bin/hk")).to_string_lossy(),
            "~/.local/bin/hk"
        );
    }

    #[test]
    fn stable_hk_path_prefers_the_mise_shim_over_a_versioned_install() {
        let data = tempfile::tempdir().unwrap();
        let exe = data.path().join("installs/hk/2.3.1/bin/hk");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "").unwrap();
        std::fs::create_dir_all(data.path().join("shims")).unwrap();
        std::fs::write(data.path().join("shims/hk"), "").unwrap();
        // A PATH entry for the versioned directory, as `mise activate` adds.
        let path = std::env::join_paths([exe.parent().unwrap()]).unwrap();
        assert_eq!(
            stable_hk_path(&exe, Some(path)),
            data.path().join("shims/hk")
        );
    }

    #[test]
    fn mise_shim_is_found_when_the_data_dir_contains_an_installs_component() {
        let root = tempfile::tempdir().unwrap();
        let data = root.path().join("installs/mise-data");
        let exe = data.join("installs/hk/2.3.1/bin/hk");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "").unwrap();
        std::fs::create_dir_all(data.join("shims")).unwrap();
        std::fs::write(data.join("shims/hk"), "").unwrap();
        assert_eq!(mise_shim_for(&exe), Some(data.join("shims/hk")));
    }

    #[test]
    fn stable_hk_path_ignores_other_mise_tools_and_missing_shims() {
        let data = tempfile::tempdir().unwrap();
        let other = data.path().join("installs/other/1/bin/hk");
        let exe = data.path().join("installs/hk/2.3.1/bin/hk");
        for p in [&other, &exe] {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        }
        // No shim exists yet.
        assert_eq!(stable_hk_path(&exe, None), exe);
        std::fs::create_dir_all(data.path().join("shims")).unwrap();
        std::fs::write(data.path().join("shims/hk"), "").unwrap();
        assert_eq!(stable_hk_path(&other, None), other);
    }

    #[cfg(unix)]
    #[test]
    fn stable_hk_path_uses_a_path_symlink_to_the_binary() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("Cellar/hk/2.3.1/bin/hk");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, "").unwrap();
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::os::unix::fs::symlink(&exe, bin.join("hk")).unwrap();
        // The binary's own directory earlier on PATH is not a stable link.
        let versioned = exe.parent().unwrap().to_path_buf();
        let path = std::env::join_paths([versioned, bin.clone()]).unwrap();
        assert_eq!(stable_hk_path(&exe, Some(path)), bin.join("hk"));
        // A different hk earlier on PATH is not this binary and is skipped.
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("hk"), "other").unwrap();
        let path = std::env::join_paths([elsewhere, bin.clone()]).unwrap();
        assert_eq!(stable_hk_path(&exe, Some(path)), bin.join("hk"));
        assert_eq!(stable_hk_path(&exe, None), exe);
    }

    #[test]
    fn shim_and_config_command_append_the_fallback_dir_to_path() {
        let dir = Path::new("/opt/hk bin");
        let shim = git_hook_content("hk", "pre-commit", Some(dir));
        assert!(shim.contains(r#"test "${HK:-1}" = "0" || { PATH="$PATH":'/opt/hk bin'; export PATH; exec hk run pre-commit --from-hook "$@"; }"#), "{shim}");
        assert!(is_hk_shim_like(&shim));
        let plain = git_hook_content("hk", "pre-commit", None);
        assert!(plain.contains(r#"|| exec hk run pre-commit --from-hook "$@""#));
        assert_eq!(
            with_path_fallback(OsStr::new("hk"), Some(dir)),
            OsString::from(r#"PATH="$PATH":'/opt/hk bin' hk"#)
        );
        assert_eq!(
            with_path_fallback(OsStr::new("mise x -- hk"), None),
            OsString::from("mise x -- hk")
        );
    }

    fn is_hk_shim_like(content: &str) -> bool {
        content.contains(r#"test "${HK:-1}" = "0""#) && content.contains("hk run")
    }

    #[cfg(unix)]
    #[test]
    fn find_mise_skips_non_executables_and_makes_relative_paths_absolute() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let plain = root.path().join("plain");
        let exec = root.path().join("exec");
        std::fs::create_dir_all(&plain).unwrap();
        std::fs::create_dir_all(&exec).unwrap();
        std::fs::write(plain.join("mise"), "").unwrap();
        std::fs::write(exec.join("mise"), "").unwrap();
        std::fs::set_permissions(exec.join("mise"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
        let path = std::env::join_paths([&plain, &exec]).unwrap();
        let found = find_mise_in(&path, None);
        assert_eq!(found, Some(exec.join("mise")));

        let relative = std::env::join_paths(["plain", "exec"]).unwrap();
        assert_eq!(
            find_mise_in(&relative, Some(root.path().to_path_buf())),
            Some(root.path().join("exec/mise"))
        );
    }

    #[test]
    fn local_plain_command_is_bare_hk() {
        assert_eq!(local_hook_command(false), OsString::from("hk"));
    }

    #[test]
    fn hook_run_args_adds_staged_only_for_pre_commit() {
        assert_eq!(
            hook_run_args("pre-commit", true),
            OsString::from(r#" run pre-commit --from-hook --staged"#)
        );
        assert_eq!(
            hook_run_args("pre-push", true),
            OsString::from(r#" run pre-push --from-hook"#)
        );
        assert_eq!(
            hook_run_args("pre-commit", false),
            OsString::from(r#" run pre-commit --from-hook"#)
        );
    }

    #[test]
    fn disabled_hooks_are_not_installable_events() {
        let mut config = Config::default();
        config.hooks.insert(
            "pre-commit".to_string(),
            crate::hook::Hook {
                enabled: false,
                ..Default::default()
            },
        );
        config
            .hooks
            .insert("pre-push".to_string(), crate::hook::Hook::default());

        assert_eq!(hook_events(&config), vec!["pre-push"]);
    }

    #[cfg(unix)]
    #[test]
    fn shell_quote_path_preserves_non_utf8_bytes() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::{OsStrExt, OsStringExt};

        let path = Path::new(OsStr::from_bytes(b"/tmp/hk-\xFF/bin/hk"));
        let quoted = shell_quote_path(path);

        assert!(quoted.into_vec().contains(&0xFF));
    }
}
