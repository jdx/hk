use std::{
    num::NonZero,
    path::PathBuf,
    sync::{Arc, LazyLock, Mutex},
    thread,
};

use arc_swap::ArcSwap;
use generated::merge::{SettingValue, SourceMap};
use indexmap::IndexSet;
use once_cell::sync::Lazy;
use serde_json::json;

// Include the generated settings structs from the build
pub mod generated {
    pub mod settings {
        include!(concat!(env!("OUT_DIR"), "/generated_settings.rs"));
    }
    pub mod settings_meta {
        include!(concat!(env!("OUT_DIR"), "/generated_settings_meta.rs"));
    }
    pub mod merge {
        include!(concat!(env!("OUT_DIR"), "/generated_settings_merge.rs"));
    }
    // no generated accessors

    // Re-export the main types for convenience
    pub use settings_meta::*;
}
pub use generated::settings::Settings;

use crate::settings::generated::merge::SettingSource;

#[derive(Debug, Clone, Default)]
pub struct CliSnapshot {
    pub jobs: Option<usize>,
    pub profiles: Vec<String>,
    pub slow: bool,
    pub quiet: bool,
    pub silent: bool,
    pub verbose: bool,
    pub trace: bool,
    pub output_format: crate::structured_output::OutputFormat,
}

static CLI_SNAPSHOT: Lazy<Mutex<Option<CliSnapshot>>> = Lazy::new(|| Mutex::new(None));
static PROGRAMMATIC_MAP: Lazy<Mutex<SourceMap>> = Lazy::new(|| Mutex::new(SourceMap::new()));
/// Settings from the hook being run (`hooks { ["pre-commit"] { jobs = 2 } }`).
/// They override the top-level `hk.pkl` values and yield to git config, env,
/// and CLI.
static HOOK_MAP: Lazy<Mutex<SourceMap>> = Lazy::new(|| Mutex::new(SourceMap::new()));
/// `quiet` as env and git config set it when hk started.
static PINNED_QUIET: std::sync::OnceLock<PinnedQuiet> = std::sync::OnceLock::new();

struct PinnedQuiet {
    env: Option<bool>,
    git: Option<bool>,
}

/// Replaces whatever a source map read for `quiet` with its pinned value.
fn apply_pinned_quiet(map: &mut SourceMap, pinned: Option<bool>) {
    match pinned {
        Some(b) => {
            map.insert("quiet", SettingValue::Bool(b));
        }
        None => {
            map.shift_remove("quiet");
        }
    }
}

/// How a boolean setting reads its environment variable
fn parse_env_bool(value: &str) -> bool {
    matches!(value.to_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

fn read_git_string_list(config: &git2::Config, key: &str) -> Result<IndexSet<String>, git2::Error> {
    let mut result = IndexSet::new();
    match config.multivar(key, None) {
        Ok(mut entries) => {
            while let Some(entry) = entries.next() {
                if let Ok(value) = entry?.value() {
                    for item in value.split(',').map(|s| s.trim()) {
                        if !item.is_empty() {
                            result.insert(item.to_string());
                        }
                    }
                }
            }
        }
        Err(_) => {
            if let Ok(value) = config.get_string(key) {
                for item in value.split(',').map(|s| s.trim()) {
                    if !item.is_empty() {
                        result.insert(item.to_string());
                    }
                }
            }
        }
    }
    Ok(result)
}

impl Settings {
    pub fn set_cli_snapshot(snapshot: CliSnapshot) {
        let mut guard = CLI_SNAPSHOT.lock().unwrap();
        *guard = Some(snapshot);
    }

    /// Returns true if the user passed --trace at the top level.
    pub fn cli_trace() -> bool {
        CLI_SNAPSHOT
            .lock()
            .unwrap()
            .as_ref()
            .map(|s| s.trace)
            .unwrap_or(false)
    }

    /// `--profile` values and `--slow` as passed on the command line.
    pub fn cli_profiles() -> (Vec<String>, bool) {
        CLI_SNAPSHOT
            .lock()
            .unwrap()
            .as_ref()
            .map(|snapshot| (snapshot.profiles.clone(), snapshot.slow))
            .unwrap_or_default()
    }

    pub fn cli_output_format() -> crate::structured_output::OutputFormat {
        CLI_SNAPSHOT
            .lock()
            .unwrap()
            .as_ref()
            .map(|snapshot| snapshot.output_format)
            .unwrap_or_default()
    }

    pub fn get() -> Arc<Settings> {
        // Return Arc directly, panic on config errors
        Self::get_snapshot().expect("Failed to load configuration")
    }

    /// Try to get settings, returning Result instead of panicking on config errors
    pub fn try_get() -> Result<Arc<Settings>, jdx_err::Error> {
        Self::get_snapshot()
    }

    /// Get the global settings snapshot
    fn get_snapshot() -> Result<SettingsSnapshot, jdx_err::Error> {
        // Check if we need to initialize
        let mut initialized = INITIALIZED.lock().unwrap();
        if !*initialized {
            // First access - initialize with all sources including programmatic overrides
            let new_settings = Arc::new(Self::build_from_all_sources()?);
            GLOBAL_SETTINGS.store(new_settings.clone());
            *initialized = true;
            return Ok(new_settings);
        }
        drop(initialized); // Release the lock early

        // Already initialized - return the cached value
        Ok(GLOBAL_SETTINGS.load_full())
    }

    /// Apply the settings of the hook about to run, then rebuild the global
    /// settings so later [`Settings::get`] calls see them.
    pub fn set_hook_settings(hook: &crate::hook::Hook) {
        let mut map = SourceMap::new();
        if let Some(jobs) = hook.jobs {
            map.insert("jobs", SettingValue::Usize(jobs));
        }
        if let Some(hide) = hook.hide_when_done {
            map.insert("hide_when_done", SettingValue::Bool(hide));
        }
        let mut current = HOOK_MAP.lock().unwrap();
        if current.is_empty() && map.is_empty() {
            return;
        }
        *current = map;
        drop(current);
        *INITIALIZED.lock().unwrap() = false;
    }

    /// The top-level `hk.pkl` settings with the running hook's settings on top.
    fn collect_pkl_and_hook_map() -> Result<SourceMap, jdx_err::Error> {
        let mut map = Self::collect_pkl_map()?;
        for (k, v) in HOOK_MAP.lock().unwrap().iter() {
            map.insert(k, v.clone());
        }
        Ok(map)
    }

    // Expose commonly used fields with computed logic where needed
    pub fn jobs(&self) -> NonZero<usize> {
        NonZero::new(self.jobs).unwrap_or(thread::available_parallelism().unwrap())
    }

    pub fn enabled_profiles(&self) -> IndexSet<String> {
        // Extract enabled profiles (those not starting with '!')
        self.profiles
            .iter()
            .filter(|p| !p.starts_with('!'))
            .cloned()
            .collect()
    }

    pub fn disabled_profiles(&self) -> IndexSet<String> {
        // Extract disabled profiles (those starting with '!')
        self.profiles
            .iter()
            .filter(|p| p.starts_with('!'))
            .map(|p| p.strip_prefix('!').unwrap().to_string())
            .collect()
    }

    /// Resolves `quiet` from env and git config, and pins both values for the
    /// rest of the run. The CLI sets up logging and progress output from the
    /// result before it loads the full settings; `quiet` has no `hk.pkl`
    /// source. Pinning keeps later settings rebuilds, such as the one for a
    /// hook that sets `jobs`, consistent with that output mode even after the
    /// root `hk.pkl` exports `HK_QUIET` into the environment. A source that
    /// fails to parse counts as unset, and the full settings load reports the
    /// error.
    pub fn pin_quiet_from_env_or_git() -> bool {
        let read = |map: Result<SourceMap, jdx_err::Error>| match map.ok()?.get("quiet") {
            Some(SettingValue::Bool(b)) => Some(*b),
            _ => None,
        };
        let pinned = PinnedQuiet {
            env: read(Self::read_env_map()),
            git: read(Self::read_git_map()),
        };
        let quiet = pinned.env.or(pinned.git).unwrap_or(false);
        let _ = PINNED_QUIET.set(pinned);
        quiet
    }

    /// The `github_annotations` setting. A run that fails because the settings
    /// do not load, such as with a broken `hk.pkl` or an invalid `HK_JOBS`,
    /// still reports the failure. This then reads only the environment and git
    /// config: loading `hk.pkl` to report an error could fail again, or fetch
    /// a `hk:/git/` module before `--safe` has forbidden that.
    pub fn github_annotations_setting() -> Option<bool> {
        if *INITIALIZED.lock().unwrap() {
            return GLOBAL_SETTINGS.load().github_annotations;
        }
        std::env::var("HK_GITHUB_ANNOTATIONS")
            .ok()
            .map(|value| parse_env_bool(&value))
            .or_else(|| git_config().ok()?.get_bool("hk.githubAnnotations").ok())
    }

    /// `hk.stash` from Git config. Asks git, because libgit2 does not see
    /// command-line overrides such as `git -c hk.stash=none commit`.
    pub fn git_stash() -> Result<Option<String>, jdx_err::Error> {
        // `--get` prints nothing for both `stash` (true) and `stash =` (false);
        // this output separates the key from any value with a newline
        let out = std::process::Command::new("git")
            .args(["config", "-z", "--get-regexp", r"^hk\.stash$"])
            .output()?;
        match out.status.code() {
            Some(0) => {}
            // Unset
            Some(1) => return Ok(None),
            _ => jdx_err::bail!(
                "failed to read hk.stash from git config: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        }
        let out = String::from_utf8_lossy(&out.stdout);
        // The last entry wins
        Ok(out.split_terminator('\0').next_back().map(|entry| {
            entry
                .split_once('\n')
                .map_or(
                    "true",
                    |(_, value)| if value.is_empty() { "false" } else { value },
                )
                .to_string()
        }))
    }

    fn collect_env_map() -> Result<SourceMap, jdx_err::Error> {
        let mut map = Self::read_env_map()?;
        if let Some(pinned) = PINNED_QUIET.get() {
            apply_pinned_quiet(&mut map, pinned.env);
        }
        Ok(map)
    }

    fn collect_git_map() -> Result<SourceMap, jdx_err::Error> {
        let mut map = Self::read_git_map()?;
        if let Some(pinned) = PINNED_QUIET.get() {
            apply_pinned_quiet(&mut map, pinned.git);
        }
        Ok(map)
    }

    /// Loading `hk.pkl` exports its `env` block, which can set
    /// `HK_STASH_UNTRACKED`, so call this after the config has loaded.
    fn apply_exported_env(env_map: &mut SourceMap) {
        if let Ok(value) = std::env::var("HK_STASH_UNTRACKED") {
            env_map.insert(
                "stash_untracked",
                SettingValue::Bool(parse_env_bool(&value)),
            );
        }
    }

    /// Build settings from all sources using the canonical path
    fn build_from_all_sources() -> Result<Settings, jdx_err::Error> {
        let defaults = generated::settings::Settings::default();
        let mut env_map = Self::collect_env_map()?;
        let git_map = Self::collect_git_map()?;
        let pkl_map = Self::collect_pkl_and_hook_map()?;
        Self::apply_exported_env(&mut env_map);
        let cli_map = Self::collect_cli_map();
        Ok(Self::merge_settings_generic(
            &defaults, &env_map, &git_map, &pkl_map, &cli_map,
        ))
    }

    pub(crate) fn merge_settings_generic(
        defaults: &generated::settings::Settings,
        env: &SourceMap,
        git: &SourceMap,
        pkl: &SourceMap,
        cli: &SourceMap,
    ) -> generated::settings::Settings {
        let mut val = serde_json::to_value(defaults.clone()).unwrap_or_else(|_| json!({}));
        // helper to replace scalar value
        fn set_value(val: &mut serde_json::Value, field: &str, v: &SettingValue) {
            let new_v = match v {
                SettingValue::Bool(b) => json!(b),
                SettingValue::Usize(n) => json!(n),
                SettingValue::U8(n) => json!(n),
                SettingValue::String(s) => json!(s),
                SettingValue::Path(p) => json!(p.display().to_string()),
                SettingValue::StringList(list) => json!(list.iter().collect::<Vec<_>>()),
            };
            if let Some(obj) = val.as_object_mut() {
                obj.insert(field.to_string(), new_v);
            }
        }
        // helper to union list<string>
        fn union_list(val: &mut serde_json::Value, field: &str, list: &indexmap::IndexSet<String>) {
            let mut current: indexmap::IndexSet<String> =
                if let Some(arr) = val.get(field).and_then(|v| v.as_array()) {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                } else {
                    indexmap::IndexSet::new()
                };
            current.extend(list.iter().cloned());
            if let Some(obj) = val.as_object_mut() {
                obj.insert(field.to_string(), json!(current.iter().collect::<Vec<_>>()));
            }
        }

        // Apply layers in precedence order (low to high): defaults < pkl < git < env < cli
        for (name, meta) in generated::SETTINGS_META.iter() {
            let field = *name;
            let merge_is_union = meta.merge == Some("union");
            // closure to apply setting from one layer
            let mut apply = |map: &SourceMap| {
                if let Some(sv) = map.get(field) {
                    match sv {
                        SettingValue::StringList(set) if merge_is_union => {
                            union_list(&mut val, field, set)
                        }
                        _ => set_value(&mut val, field, sv),
                    }
                }
            };
            // Lowest precedence first; last applied wins
            apply(pkl);
            apply(git);
            apply(env);
            apply(cli);
        }

        serde_json::from_value(val).unwrap_or_else(|_| defaults.clone())
    }

    pub(crate) fn merge_settings_with_sources_generic(
        defaults: &generated::settings::Settings,
        env: &SourceMap,
        git: &SourceMap,
        pkl: &SourceMap,
        cli: &SourceMap,
    ) -> (
        generated::settings::Settings,
        generated::merge::SourceInfoMap,
    ) {
        let mut val = serde_json::to_value(defaults.clone()).unwrap_or_else(|_| json!({}));
        let mut info: generated::merge::SourceInfoMap = indexmap::IndexMap::new();

        fn set_value2(
            val: &mut serde_json::Value,
            info: &mut generated::merge::SourceInfoMap,
            field: &'static str,
            v: &SettingValue,
            src: SettingSource,
        ) {
            let new_v = match v {
                SettingValue::Bool(b) => json!(b),
                SettingValue::Usize(n) => json!(n),
                SettingValue::U8(n) => json!(n),
                SettingValue::String(s) => json!(s),
                SettingValue::Path(p) => json!(p.display().to_string()),
                SettingValue::StringList(list) => json!(list.iter().collect::<Vec<_>>()),
            };
            if let Some(obj) = val.as_object_mut() {
                obj.insert(field.to_string(), new_v);
            }
            info.entry(field).or_default().last = Some(src);
        }

        fn union_list2(
            val: &mut serde_json::Value,
            info: &mut generated::merge::SourceInfoMap,
            field: &'static str,
            list: &indexmap::IndexSet<String>,
            src: SettingSource,
        ) {
            let mut current: indexmap::IndexSet<String> =
                if let Some(arr) = val.get(field).and_then(|v| v.as_array()) {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                } else {
                    indexmap::IndexSet::new()
                };
            for item in list.iter() {
                let inserted = current.insert(item.clone());
                let entry = info.entry(field).or_default();
                let m = entry.list_items.get_or_insert_with(indexmap::IndexMap::new);
                let srcs = m.entry(item.clone()).or_default();
                // Always record source for item regardless of duplication, keeps full provenance
                srcs.push(src.clone());
                if inserted {
                    // nothing extra
                }
            }
            if let Some(obj) = val.as_object_mut() {
                obj.insert(field.to_string(), json!(current.iter().collect::<Vec<_>>()));
            }
            info.entry(field).or_default().last = Some(src);
        }

        // initialize defaults provenance
        for (name, meta) in generated::SETTINGS_META.iter() {
            let field = *name;
            if meta.typ.starts_with("list<string>")
                && let Some(arr) = val.get(field).and_then(|v| v.as_array())
                && !arr.is_empty()
            {
                let mut m: indexmap::IndexMap<String, Vec<SettingSource>> =
                    indexmap::IndexMap::new();
                for it in arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())) {
                    m.insert(it, vec![SettingSource::Defaults]);
                }
                info.entry(field).or_default().list_items = Some(m);
            }
            info.entry(field).or_default().last = Some(SettingSource::Defaults);
        }

        // Apply layers in precedence order (low to high): defaults < pkl < git < env < cli
        for (name, meta) in generated::SETTINGS_META.iter() {
            let field = *name;
            let merge_is_union = meta.merge == Some("union");
            let mut apply = |map: &SourceMap, src: SettingSource| {
                if let Some(sv) = map.get(field) {
                    match sv {
                        SettingValue::StringList(set) if merge_is_union => {
                            union_list2(&mut val, &mut info, field, set, src)
                        }
                        _ => set_value2(&mut val, &mut info, field, sv, src),
                    }
                }
            };
            // Lowest precedence first; last applied wins
            apply(pkl, SettingSource::Pkl);
            apply(git, SettingSource::Git);
            apply(env, SettingSource::Env);
            apply(cli, SettingSource::Cli);
        }

        (
            serde_json::from_value(val).unwrap_or_else(|_| defaults.clone()),
            info,
        )
    }

    fn read_env_map() -> Result<SourceMap, jdx_err::Error> {
        let mut map: SourceMap = SourceMap::new();
        for (setting_name, meta) in generated::SETTINGS_META.iter() {
            for env_var in meta.sources.env {
                if let Ok(val) = std::env::var(env_var) {
                    match meta.typ {
                        "bool" => {
                            map.insert(setting_name, SettingValue::Bool(parse_env_bool(&val)));
                        }
                        "usize" => {
                            let n = val.parse::<usize>().map_err(|_| {
                                jdx_err::err!(
                                    "Invalid value for {}: '{}' (expected positive integer)",
                                    env_var,
                                    val
                                )
                            })?;
                            map.insert(setting_name, SettingValue::Usize(n));
                        }
                        "u8" => {
                            let n = val.parse::<u8>().map_err(|_| {
                                jdx_err::err!(
                                    "Invalid value for {}: '{}' (expected integer 0-255)",
                                    env_var,
                                    val
                                )
                            })?;
                            map.insert(setting_name, SettingValue::U8(n));
                        }
                        t if t.starts_with("list<string>") => {
                            let items: IndexSet<String> = val
                                .split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect();
                            map.insert(setting_name, SettingValue::StringList(items));
                        }
                        "path" => {
                            map.insert(setting_name, SettingValue::Path(PathBuf::from(val)));
                        }
                        "string" | "enum" => {
                            map.insert(setting_name, SettingValue::String(val));
                        }
                        _ => {}
                    }
                    break; // first matching env var wins
                }
            }
        }
        Ok(map)
    }

    fn read_git_map() -> Result<SourceMap, jdx_err::Error> {
        let mut map: SourceMap = SourceMap::new();
        let cfg = git_config()?;
        for (setting_name, meta) in generated::SETTINGS_META.iter() {
            let mut merged: Option<IndexSet<String>> = None;
            for key in meta.sources.git {
                match meta.typ {
                    "bool" => {
                        if let Ok(v) = cfg.get_bool(key) {
                            map.insert(setting_name, SettingValue::Bool(v));
                            break;
                        }
                    }
                    "usize" => {
                        if let Ok(v) = cfg.get_i32(key)
                            && git_usize_in_range(setting_name, v)
                        {
                            map.insert(setting_name, SettingValue::Usize(v as usize));
                            break;
                        }
                    }
                    "u8" => {
                        if let Ok(v) = cfg.get_i32(key)
                            && (0..=255).contains(&v)
                        {
                            map.insert(setting_name, SettingValue::U8(v as u8));
                            break;
                        }
                    }
                    t if t.starts_with("list<string>") => {
                        if let Ok(list) = read_git_string_list(&cfg, key)
                            && !list.is_empty()
                        {
                            if let Some(acc) = &mut merged {
                                acc.extend(list);
                            } else {
                                merged = Some(list);
                            }
                        }
                    }
                    "string" | "enum" => {
                        // `get_str` requires a snapshot on a live Config. `get_string`
                        // returns an owned String and works on configs from Repository::config().
                        if let Ok(v) = cfg.get_string(key) {
                            map.insert(setting_name, SettingValue::String(v));
                            break;
                        }
                    }
                    "path" => {
                        if let Ok(v) = cfg.get_string(key) {
                            map.insert(setting_name, SettingValue::Path(PathBuf::from(v)));
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(set) = merged {
                map.insert(setting_name, SettingValue::StringList(set));
            }
        }
        Ok(map)
    }

    fn collect_pkl_map() -> Result<SourceMap, jdx_err::Error> {
        let mut map: SourceMap = SourceMap::new();
        let cfg = crate::config::Config::get()?;
        // Convert config to JSON for dynamic field access
        let config_json = serde_json::to_value(&cfg)?;
        // Iterate over all settings that have PKL sources
        for (setting_name, meta) in generated::SETTINGS_META.iter() {
            if !meta.sources.pkl.is_empty() {
                // Convert setting_name from kebab-case to snake_case for JSON field lookup
                let field_name = setting_name.replace('-', "_");

                if let Some(value) = config_json.get(&field_name) {
                    // Convert JSON value to SettingValue based on type
                    match (meta.typ, value) {
                        ("bool", serde_json::Value::Bool(b)) => {
                            map.insert(setting_name, SettingValue::Bool(*b));
                        }
                        ("usize", serde_json::Value::Number(n)) => {
                            if let Some(u) = n.as_u64().and_then(|u| usize::try_from(u).ok()) {
                                map.insert(setting_name, SettingValue::Usize(u));
                            }
                        }
                        ("u8", serde_json::Value::Number(n)) => {
                            if let Some(u) = n.as_u64().and_then(|u| u8::try_from(u).ok()) {
                                map.insert(setting_name, SettingValue::U8(u));
                            }
                        }
                        ("string" | "enum", serde_json::Value::String(s)) => {
                            map.insert(setting_name, SettingValue::String(s.clone()));
                        }
                        ("path", serde_json::Value::String(s)) => {
                            map.insert(setting_name, SettingValue::Path(s.into()));
                        }
                        (typ, serde_json::Value::Array(arr)) if typ.starts_with("list<string>") => {
                            let strings: IndexSet<String> = arr
                                .iter()
                                // Non-string elements, such as top-level `exclude`
                                // regexes, are not settings; hooks read them from config.
                                .filter_map(|v| v.as_str())
                                .map(|s| s.to_string())
                                .collect();
                            map.insert(setting_name, SettingValue::StringList(strings));
                        }
                        (typ, serde_json::Value::String(s)) if typ.starts_with("list<string>") => {
                            // Handle a list setting serialized as a single string
                            let strings: IndexSet<String> = IndexSet::from([s.clone()]);
                            map.insert(setting_name, SettingValue::StringList(strings));
                        }
                        _ => {
                            // Skip values that don't match expected types or are null
                        }
                    }
                }
            }
        }
        Ok(map)
    }

    fn collect_cli_map() -> SourceMap {
        let mut map: SourceMap = SourceMap::new();
        if let Some(snapshot) = CLI_SNAPSHOT.lock().unwrap().clone() {
            if let Some(j) = snapshot.jobs {
                map.insert("jobs", SettingValue::Usize(j));
            }
            let mut profiles: IndexSet<String> = snapshot.profiles.into_iter().collect();
            if snapshot.slow {
                profiles.insert("slow".to_string());
            }
            if !profiles.is_empty() {
                map.insert("profiles", SettingValue::StringList(profiles));
            }
            if snapshot.quiet {
                map.insert("quiet", SettingValue::Bool(true));
            } else if snapshot.verbose || snapshot.silent {
                // `--verbose` and `--silent` replace a `quiet` from env or git config.
                map.insert("quiet", SettingValue::Bool(false));
            }
            if snapshot.silent {
                map.insert("silent", SettingValue::Bool(true));
            }
        }
        // Apply programmatic map on top (highest precedence)
        {
            let prog = PROGRAMMATIC_MAP.lock().unwrap();
            for (k, v) in prog.iter() {
                match (map.get(k), v) {
                    (
                        Some(SettingValue::StringList(existing)),
                        SettingValue::StringList(additional),
                    ) => {
                        let mut merged = existing.clone();
                        merged.extend(additional.iter().cloned());
                        map.insert(*k, SettingValue::StringList(merged));
                    }
                    _ => {
                        map.insert(*k, v.clone());
                    }
                }
            }
        }
        map
    }
}

// Immutable settings snapshot using Arc for efficient sharing
pub type SettingsSnapshot = Arc<Settings>;

// Global cached settings instance using ArcSwap for safe reloading
// Initially contains a dummy value that will be replaced on first access
static GLOBAL_SETTINGS: LazyLock<ArcSwap<Settings>> = LazyLock::new(|| {
    // Initial dummy value - will be replaced on first real access
    ArcSwap::from_pointee(generated::settings::Settings::default())
});

// Track whether we've initialized with real settings
static INITIALIZED: LazyLock<Mutex<bool>> = LazyLock::new(|| Mutex::new(false));

impl Settings {
    /// Explain where a configuration value comes from, using collected source maps
    pub fn explain_value(key: &str) -> Result<String, jdx_err::Error> {
        use std::fmt::Write;

        let field_name = key.replace('-', "_");
        let meta = generated::SETTINGS_META
            .get(field_name.as_str())
            .ok_or_else(|| jdx_err::err!("Unknown configuration key: {}", key))?;

        let mut env_map = Self::collect_env_map()?;
        let git_map = Self::collect_git_map()?;
        let pkl_map = Self::collect_pkl_and_hook_map()?;
        Self::apply_exported_env(&mut env_map);
        let cli_map = Self::collect_cli_map();

        // Use provenance-aware merge to get sources
        let defaults = generated::settings::Settings::default();
        let (_merged, sources) = Self::merge_settings_with_sources_generic(
            &defaults, &env_map, &git_map, &pkl_map, &cli_map,
        );

        // Determine exact identifiers (env var names, git keys, etc.) used for this field
        let env_id: Option<&'static str> = meta
            .sources
            .env
            .iter()
            .copied()
            .find(|name| std::env::var(name).is_ok());

        let git_id: Option<&'static str> = {
            let cfg_result = git_config();

            match cfg_result {
                Ok(cfg) => meta
                    .sources
                    .git
                    .iter()
                    .copied()
                    .find(|k| cfg.get_entry(k).is_ok()),
                Err(_) => None,
            }
        };

        let pkl_id: Option<&'static str> = if pkl_map.get(field_name.as_str()).is_some() {
            meta.sources.pkl.first().copied()
        } else {
            None
        };

        let cli_id: Option<&'static str> = if cli_map.get(field_name.as_str()).is_some() {
            meta.sources.cli.first().copied()
        } else {
            None
        };

        let source_to_string = |s: &generated::merge::SettingSource| -> String {
            match s {
                generated::merge::SettingSource::Defaults => "defaults".to_string(),
                generated::merge::SettingSource::Env => match env_id {
                    Some(id) => format!("env({})", id),
                    None => "env".to_string(),
                },
                generated::merge::SettingSource::Git => match git_id {
                    Some(id) => format!("git({})", id),
                    None => "git".to_string(),
                },
                generated::merge::SettingSource::Pkl => match pkl_id {
                    Some(id) => format!("pkl({})", id),
                    None => "pkl".to_string(),
                },
                generated::merge::SettingSource::Cli => match cli_id {
                    Some(id) => format!("cli({})", id),
                    None => "cli".to_string(),
                },
            }
        };

        fn display_value(v: &SettingValue) -> String {
            match v {
                SettingValue::Bool(b) => b.to_string(),
                SettingValue::Usize(n) => n.to_string(),
                SettingValue::U8(n) => n.to_string(),
                SettingValue::String(s) => s.clone(),
                SettingValue::Path(p) => p.display().to_string(),
                SettingValue::StringList(list) => format!("{:?}", list),
            }
        }

        let mut output = String::new();
        writeln!(
            &mut output,
            "Source resolution for '{}' (in precedence order):",
            key
        )?;
        writeln!(
            &mut output,
            "================================================"
        )?;

        // CLI
        if !meta.sources.cli.is_empty() {
            writeln!(&mut output, "  CLI FLAGS: {}", meta.sources.cli.join(", "))?;
            if let Some(v) = cli_map.get(field_name.as_str()) {
                writeln!(&mut output, "    ✓ Set to: {}", display_value(v))?;
            }
            if let Some(info) = sources.get(field_name.as_str())
                && let Some(src) = &info.last
            {
                writeln!(&mut output, "    Source: {}", source_to_string(src))?;
            }
        }

        // ENV
        if !meta.sources.env.is_empty() {
            writeln!(
                &mut output,
                "  ENVIRONMENT: {}",
                meta.sources.env.join(", ")
            )?;
            if let Some(v) = env_map.get(field_name.as_str()) {
                writeln!(&mut output, "    ✓ Set to: {}", display_value(v))?;
            }
            if let Some(info) = sources.get(field_name.as_str())
                && let Some(src) = &info.last
            {
                writeln!(&mut output, "    Source: {}", source_to_string(src))?;
            }
        }

        // GIT
        if !meta.sources.git.is_empty() {
            writeln!(&mut output, "  GIT CONFIG: {}", meta.sources.git.join(", "))?;
            if let Some(v) = git_map.get(field_name.as_str()) {
                writeln!(&mut output, "    ✓ Set to: {}", display_value(v))?;
            }
            if let Some(info) = sources.get(field_name.as_str())
                && let Some(src) = &info.last
            {
                writeln!(&mut output, "    Source: {}", source_to_string(src))?;
            }
        }

        // PKL
        if !meta.sources.pkl.is_empty() {
            writeln!(&mut output, "  PKL CONFIG: {}", meta.sources.pkl.join(", "))?;
            if let Some(v) = pkl_map.get(field_name.as_str()) {
                writeln!(&mut output, "    ✓ Set to: {}", display_value(v))?;
            }
            if let Some(info) = sources.get(field_name.as_str())
                && let Some(src) = &info.last
            {
                writeln!(&mut output, "    Source: {}", source_to_string(src))?;
            }
        }

        // Default
        writeln!(&mut output, "  DEFAULT:")?;
        if let Some(default) = &meta.default_value {
            writeln!(&mut output, "    Value: {}", default)?;
        } else {
            writeln!(&mut output, "    Value: (type default)")?;
        }

        // For list<string> types, show per-item provenance
        if meta.typ.starts_with("list<string>")
            && let Some(info) = sources.get(field_name.as_str())
            && let Some(items) = &info.list_items
        {
            writeln!(&mut output, "\n  Items and their sources:")?;
            for (item, srcs) in items.iter() {
                let parts: Vec<String> = srcs.iter().map(&source_to_string).collect();
                writeln!(&mut output, "    - {}: {}", item, parts.join(", "))?;
            }
        }

        writeln!(&mut output)?;
        writeln!(
            &mut output,
            "Merge strategy: {}",
            meta.merge.unwrap_or("replace")
        )?;

        Ok(output)
    }
}

/// The git configuration hk reads settings from: the repository's when hk
/// runs in one, else the global configuration
fn git_config() -> Result<git2::Config, git2::Error> {
    use git2::{Config, Repository};
    if let Ok(repo) = Repository::open_from_env().or_else(|_| Repository::discover("."))
        && !crate::git_util::needs_git_cli(&repo)
    {
        return repo.config();
    }
    let mut cfg = Config::open_default()?;
    // Ask git for the settings of repositories hk does not read with libgit2,
    // which applies conditional includes and `extensions.worktreeConfig` as
    // git does.
    if crate::env::REPO_DIRS.is_some()
        && let Some(file) = repo_hk_config_from_git()
    {
        cfg.add_file(file.path(), git2::ConfigLevel::Local, false)?;
        // libgit2 rereads a config file when it is read, so keep a copy of
        // the values before the temporary file is removed
        return cfg.snapshot();
    }
    Ok(cfg)
}

/// The repository's `hk.*` settings as git reads them, written to a
/// temporary config file
fn repo_hk_config_from_git() -> Option<tempfile::NamedTempFile> {
    use std::io::Write;
    let out = std::process::Command::new("git")
        .args(["config", "--list", "-z", "--includes", "--show-scope"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let out = String::from_utf8_lossy(&out.stdout);
    let mut fields = out.split('\0');
    let mut ini = String::new();
    while let (Some(scope), Some(entry)) = (fields.next(), fields.next()) {
        if !matches!(scope, "local" | "worktree") {
            continue;
        }
        let (key, value) = entry.split_once('\n').unwrap_or((entry, "true"));
        if let Some(entry) = git_config_entry(key, value) {
            ini.push_str(&entry);
        }
    }
    let mut file = tempfile::NamedTempFile::new().ok()?;
    file.write_all(ini.as_bytes()).ok()?;
    Some(file)
}

/// One `hk.*` setting as a git config file entry, or None for other keys
fn git_config_entry(key: &str, value: &str) -> Option<String> {
    let rest = key.strip_prefix("hk.")?;
    let section = match rest.rsplit_once('.') {
        Some((sub, name)) => format!("[hk \"{}\"]\n\t{name}", escape_git_config(sub)),
        None => format!("[hk]\n\t{rest}"),
    };
    Some(format!("{section} = \"{}\"\n", escape_git_config(value)))
}

fn escape_git_config(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Values git reports, special characters included, read back unchanged
    #[test]
    fn git_config_entry_round_trips_through_libgit2() {
        let value = "a b\"c\\d\te\nf;#g";
        let ini = git_config_entry("hk.exclude", value).unwrap()
            + &git_config_entry("hk.Sub.Section.key", "v").unwrap()
            + &git_config_entry("hk.failfast", "true").unwrap();
        assert!(git_config_entry("core.bare", "false").is_none());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config");
        std::fs::write(&path, ini).unwrap();
        let cfg = git2::Config::open(&path).unwrap();
        assert_eq!(cfg.get_string("hk.exclude").unwrap(), value);
        assert_eq!(cfg.get_string("hk.Sub.Section.key").unwrap(), "v");
        assert!(cfg.get_bool("hk.failFast").unwrap());
    }
    // --- generated merge tests moved from config/test_generated_merge.rs ---
    use crate::settings::generated;
    use crate::settings::generated::merge::{SettingValue, SourceMap};

    #[test]
    fn test_settings_builder_fluent_api() {
        Settings::set_cli_snapshot(CliSnapshot::default());
        // Test that the fluent API works correctly
        let settings = Settings::get();

        // Should have some reasonable defaults
        assert!(settings.jobs().get() >= 1);
    }

    #[test]
    fn test_settings_snapshot_caching() {
        Settings::set_cli_snapshot(CliSnapshot::default());
        // Get multiple snapshots - they should be the same Arc
        let snapshot1 = Settings::get_snapshot().unwrap();
        let snapshot2 = Settings::get_snapshot().unwrap();

        // They should point to the same data (same Arc)
        assert!(Arc::ptr_eq(&snapshot1, &snapshot2));
    }

    #[test]
    fn test_settings_from_config() {
        Settings::set_cli_snapshot(CliSnapshot::default());
        // Backwards-compatible behavior validated at higher level; smoke test get()
        let _settings = Settings::get();
    }

    fn set_list(map: &mut SourceMap, key: &'static str, vals: &[&str]) {
        let set: IndexSet<String> = vals.iter().map(|s| (*s).to_string()).collect();
        map.insert(key, SettingValue::StringList(set));
    }

    #[test]
    fn test_union_merge_skip_steps() {
        let defaults = generated::settings::Settings {
            skip_steps: IndexSet::from(["default_step".to_string()]),
            ..Default::default()
        };

        let mut env: SourceMap = SourceMap::new();
        let mut git: SourceMap = SourceMap::new();
        let mut pkl: SourceMap = SourceMap::new();
        let mut cli: SourceMap = SourceMap::new();

        set_list(&mut pkl, "skip_steps", &["pkl_step"]);
        set_list(&mut git, "skip_steps", &["git_step", "pkl_step"]);
        set_list(&mut env, "skip_steps", &["env_step"]);
        set_list(&mut cli, "skip_steps", &["cli_step", "env_step"]);

        let merged = Settings::merge_settings_generic(&defaults, &env, &git, &pkl, &cli);

        assert!(merged.skip_steps.contains("default_step"));
        assert!(merged.skip_steps.contains("pkl_step"));
        assert!(merged.skip_steps.contains("git_step"));
        assert!(merged.skip_steps.contains("env_step"));
        assert!(merged.skip_steps.contains("cli_step"));
        assert_eq!(merged.skip_steps.len(), 5);
    }

    #[test]
    fn test_replace_merge_fail_fast() {
        let defaults = generated::settings::Settings::default();

        let mut env: SourceMap = SourceMap::new();
        let mut git: SourceMap = SourceMap::new();
        let mut pkl: SourceMap = SourceMap::new();
        let mut cli: SourceMap = SourceMap::new();

        env.insert("fail_fast", SettingValue::Bool(false));
        git.insert("fail_fast", SettingValue::Bool(true));
        pkl.insert("fail_fast", SettingValue::Bool(false));
        cli.insert("fail_fast", SettingValue::Bool(true));

        let merged = Settings::merge_settings_generic(&defaults, &env, &git, &pkl, &cli);
        assert!(merged.fail_fast);
    }

    #[test]
    fn test_precedence_ordering_jobs() {
        let defaults = generated::settings::Settings::default();

        let mut env: SourceMap = SourceMap::new();
        let mut git: SourceMap = SourceMap::new();
        let mut pkl: SourceMap = SourceMap::new();
        let mut cli: SourceMap = SourceMap::new();

        pkl.insert("jobs", SettingValue::Usize(2));
        git.insert("jobs", SettingValue::Usize(3));
        env.insert("jobs", SettingValue::Usize(4));
        cli.insert("jobs", SettingValue::Usize(5));

        let merged = Settings::merge_settings_generic(&defaults, &env, &git, &pkl, &cli);
        assert_eq!(merged.jobs, 5);
    }

    #[test]
    fn test_precedence_with_missing_layers() {
        let defaults = generated::settings::Settings::default();

        let env: SourceMap = SourceMap::new();
        let mut git: SourceMap = SourceMap::new();
        let pkl: SourceMap = SourceMap::new();
        let cli: SourceMap = SourceMap::new();

        git.insert("jobs", SettingValue::Usize(3));

        let merged = Settings::merge_settings_generic(&defaults, &env, &git, &pkl, &cli);
        assert_eq!(merged.jobs, 3);
    }

    #[test]
    fn test_warnings_replace_merge() {
        let defaults = generated::settings::Settings {
            warnings: IndexSet::from(["warning1".to_string()]),
            ..Default::default()
        };

        let mut env: SourceMap = SourceMap::new();
        let git: SourceMap = SourceMap::new();
        let pkl: SourceMap = SourceMap::new();
        let cli: SourceMap = SourceMap::new();

        let env_set: IndexSet<String> = IndexSet::from(["warning4".to_string()]);
        env.insert("warnings", SettingValue::StringList(env_set));

        let merged = Settings::merge_settings_generic(&defaults, &env, &git, &pkl, &cli);
        assert!(merged.warnings.contains("warning4"));
        assert_eq!(merged.warnings.len(), 1);
    }

    #[test]
    fn test_git_map_reads_string_setting_from_live_config() {
        use git2::Config;

        let tmp = tempfile::tempdir().expect("tempdir");
        let cfg_path = tmp.path().join("gitconfig");
        std::fs::write(&cfg_path, "[hk]\n\tstash = none\n").expect("write gitconfig");
        let cfg = Config::open(&cfg_path).expect("open cfg");

        let value = cfg
            .get_string("hk.stash")
            .expect("hk.stash must read on a live Config");
        assert_eq!(value, "none");

        let str_err = cfg
            .get_str("hk.stash")
            .expect_err("get_str must fail on a live config");
        assert!(
            str_err.message().contains("live config object"),
            "unexpected libgit2 error message: {:?}",
            str_err.message()
        );
    }
}

/// Settings for which `0` is a real value rather than "unset" when read from
/// Git config; every other `usize` setting ignores a non-positive Git value.
const GIT_ZERO_ALLOWED: &[&str] = &["stash_lock_timeout"];

fn git_usize_in_range(setting_name: &str, v: i32) -> bool {
    v > 0 || (v == 0 && GIT_ZERO_ALLOWED.contains(&setting_name))
}

#[cfg(test)]
mod git_zero_tests {
    use super::git_usize_in_range;

    #[test]
    fn zero_is_honored_only_for_opted_in_settings() {
        assert!(git_usize_in_range("stash_lock_timeout", 0));
        assert!(!git_usize_in_range("stash_backup_count", 0));
        assert!(git_usize_in_range("stash_backup_count", 3));
        assert!(!git_usize_in_range("stash_lock_timeout", -1));
    }
}
