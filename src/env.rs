pub use std::env::*;
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};

use indexmap::IndexSet;

use crate::git::StashMethod;

// pub static HK_BIN: LazyLock<PathBuf> =
//     LazyLock::new(|| current_exe().unwrap().canonicalize().unwrap());
// pub static CWD: LazyLock<PathBuf> = LazyLock::new(|| current_dir().unwrap_or_default());

pub static HOME_DIR: LazyLock<PathBuf> = LazyLock::new(|| dirs::home_dir().unwrap_or_default());
/// The repository containing the current directory, if any: its git
/// directory (per checkout) and common git directory (shared by linked
/// worktrees).
pub struct RepoDirs {
    /// The repository is shared between accounts (`core.sharedRepository`),
    /// so hk keeps its per-user state outside it.
    pub shared: bool,
    pub git_dir: PathBuf,
    pub common_dir: PathBuf,
}
pub static REPO_DIRS: LazyLock<Option<RepoDirs>> = LazyLock::new(|| {
    // Resolve the repository like `Git::new()`: `GIT_DIR` / `GIT_WORK_TREE`
    // (bare-repo dotfile managers such as YADM) take precedence.
    let opened = if var_os("GIT_DIR").is_some() || var_os("GIT_WORK_TREE").is_some() {
        git2::Repository::open_from_env()
    } else {
        git2::Repository::discover(".")
    };
    let repo = match opened {
        Ok(repo) if crate::git_util::needs_git_cli(&repo) => return repo_dirs_from_git(),
        Ok(repo) => repo,
        // libgit2 cannot open some repositories git can, such as ones using
        // a repository extension it does not know, so ask git
        Err(err) if err.class() == git2::ErrorClass::Repository => return repo_dirs_from_git(),
        Err(_) => return None,
    };
    // A repository shared between accounts (`core.sharedRepository`) cannot
    // hold private per-account state, so keep the per-user state directory.
    let shared = repo
        .config()
        .and_then(|c| c.get_string("core.sharedrepository"))
        .ok();
    let shared = crate::stash_lock::shared_repository_mode(shared.as_deref()).is_some();
    Some(RepoDirs {
        shared,
        git_dir: repo.path().to_path_buf(),
        common_dir: repo.commondir().to_path_buf(),
    })
});
/// `HK_STATE_DIR` when set, otherwise the platform state directory.
pub static HK_STATE_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| var_path("HK_STATE_DIR").unwrap_or(platform_state_dir()));
/// `REPO_DIRS` from the git CLI, for repositories hk does not read with
/// libgit2
fn repo_dirs_from_git() -> Option<RepoDirs> {
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).trim_end().to_string())
    };
    let dirs = git(&["rev-parse", "--absolute-git-dir", "--git-common-dir"])?;
    let mut lines = dirs.lines();
    let git_dir = PathBuf::from(lines.next()?);
    // `--git-common-dir` is relative to the current directory unless git
    // prints it absolute
    let common_dir = current_dir().ok()?.join(lines.next()?);
    let common_dir = common_dir.canonicalize().unwrap_or(common_dir);
    let shared = git(&["config", "core.sharedRepository"]);
    let shared = crate::stash_lock::shared_repository_mode(shared.as_deref()).is_some();
    Some(RepoDirs {
        shared,
        git_dir,
        common_dir,
    })
}
fn platform_state_dir() -> PathBuf {
    dirs::state_dir()
        .unwrap_or(HOME_DIR.join(".local").join("state"))
        .join("hk")
}
/// Where hk keeps state for the current checkout: `HK_STATE_DIR` when set,
/// else `<git-dir>/hk` inside a repository, else the platform state dir.
fn checkout_state_dir() -> PathBuf {
    if var_path("HK_STATE_DIR").is_none()
        && let Some(repo) = REPO_DIRS.as_ref().filter(|r| !r.shared)
    {
        return repo.git_dir.join("hk");
    }
    HK_STATE_DIR.clone()
}
/// Where stash backup patches live. Inside a repository this is
/// `<common-git-dir>/hk/patches`, shared by its linked worktrees, unless
/// `HK_STATE_DIR` is set. The bool is true when the directory holds only
/// this repository's patches.
pub static HK_PATCHES_DIR: LazyLock<(PathBuf, bool)> = LazyLock::new(|| {
    if var_path("HK_STATE_DIR").is_none()
        && let Some(repo) = REPO_DIRS.as_ref().filter(|r| !r.shared)
    {
        return (repo.common_dir.join("hk").join("patches"), true);
    }
    (HK_STATE_DIR.join("patches"), false)
});
/// Create `path` and any missing parents, like `create_dir_all`, except that
/// directories created at or below an hk state directory are private to the
/// user (0700 on Unix). The state directories hold saved stash patches and
/// command output, which can contain a repository's uncommitted changes.
/// Directories that already exist keep their permissions.
pub fn create_state_dir_all(path: &std::path::Path) -> std::io::Result<()> {
    let mut roots = vec![HK_STATE_DIR.clone(), checkout_state_dir()];
    if let Some(repo) = REPO_DIRS.as_ref().filter(|r| !r.shared) {
        roots.push(repo.common_dir.join("hk"));
    }
    let Some(state) = roots.iter().find(|r| path.starts_with(r)) else {
        return std::fs::create_dir_all(path);
    };
    // Directories above the state directory, such as ~/.local/state, are not
    // ours to restrict.
    if let Some(parent) = state.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

pub static HK_FILE: LazyLock<Option<String>> = LazyLock::new(|| var("HK_FILE").ok());
pub static HK_CACHE_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    var_path("HK_CACHE_DIR").unwrap_or(
        dirs::cache_dir()
            .unwrap_or(HOME_DIR.join(".cache"))
            .join("hk"),
    )
});
pub static XDG_CONFIG_HOME: LazyLock<PathBuf> =
    LazyLock::new(|| var_path("XDG_CONFIG_HOME").unwrap_or_else(|| HOME_DIR.join(".config")));
pub static HK_CONFIG_DIR: LazyLock<PathBuf> =
    LazyLock::new(|| var_path("HK_CONFIG_DIR").unwrap_or_else(|| XDG_CONFIG_HOME.join("hk")));
pub static HK_LOG: LazyLock<log::LevelFilter> = LazyLock::new(|| {
    var_log_level("HK_LOG")
        .or(var_log_level("HK_LOG_LEVEL"))
        .unwrap_or(log::LevelFilter::Info)
});
pub static HK_LOG_FILE_LEVEL: LazyLock<log::LevelFilter> =
    LazyLock::new(|| var_log_level("HK_LOG_FILE_LEVEL").unwrap_or(*HK_LOG));
pub static HK_LOG_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    var_path("HK_LOG_FILE").unwrap_or_else(|| checkout_state_dir().join("hk.log"))
});
pub static HK_OUTPUT_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    var_path("HK_OUTPUT_FILE")
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| checkout_state_dir().join("output.log"))
});
pub static HK_OUTPUT_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    var_path("HK_OUTPUT_DIR")
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| checkout_state_dir().join("output"))
});
/// Held while hk clears or writes `HK_OUTPUT_FILE` and `HK_OUTPUT_DIR`. It sits
/// next to the output directory, as `<dir>.lock`, so every run that writes to
/// one directory takes the same lock, whatever its checkout or `HK_STATE_DIR`.
pub static HK_OUTPUT_LOCK: LazyLock<PathBuf> = LazyLock::new(|| {
    let dir = real_path(&HK_OUTPUT_DIR);
    match (dir.parent(), dir.file_name()) {
        (Some(parent), Some(name)) => {
            let mut name = name.to_os_string();
            name.push(".lock");
            parent.join(name)
        }
        // The filesystem root has no name to put a lock beside.
        _ => HK_STATE_DIR
            .join("locks")
            .join(format!("output-{}.lock", crate::hash::hash_to_str(&dir))),
    }
});

/// `path` with symbolic links, `.` and `..` resolved, so every spelling of one
/// directory gives the same result. Its deepest existing ancestor is resolved
/// on disk, and the part that does not exist yet is resolved lexically.
fn real_path(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    for ancestor in path.ancestors() {
        if let Ok(real) = std::fs::canonicalize(ancestor) {
            let rest = path.strip_prefix(ancestor).unwrap_or(Path::new(""));
            return crate::hook::normalize_lexically(&real.join(rest));
        }
    }
    crate::hook::normalize_lexically(&path)
}

// When set, write a JSON timing report to this path after the hook finishes
pub static HK_TIMING_JSON: LazyLock<Option<PathBuf>> = LazyLock::new(|| var_path("HK_TIMING_JSON"));

pub static HK_LIBGIT2: LazyLock<bool> = LazyLock::new(|| !var_false("HK_LIBGIT2"));
pub static HK_CHECK_FIRST: LazyLock<bool> = LazyLock::new(|| !var_false("HK_CHECK_FIRST"));
/// `HK_STASH` as set, or an error naming the bad value. The method names are
/// `git`, `patch-file` and `none`; `true`/`1` mean `git` and `false`/`0` mean `none`.
pub static HK_STASH: LazyLock<Result<Option<StashMethod>, String>> = LazyLock::new(|| {
    var("HK_STASH")
        .ok()
        .map(|v| parse_stash_method("HK_STASH", &v))
        .transpose()
});

/// Parse a stash method given by `source`, such as `HK_STASH`.
pub fn parse_stash_method(source: &str, value: &str) -> Result<StashMethod, String> {
    let value = value.trim().to_lowercase();
    match value.as_str() {
        "true" | "1" => Ok(StashMethod::Git),
        "false" | "0" => Ok(StashMethod::None),
        _ => value.parse().map_err(|_| {
            format!(
                "invalid {source} value {value:?}: expected git, patch-file, none, true or false"
            )
        }),
    }
}
pub static HK_MISE: LazyLock<bool> = LazyLock::new(|| var_true("HK_MISE"));
pub static HK_SKIP_STEPS: LazyLock<IndexSet<String>> = LazyLock::new(|| {
    var_csv("HK_SKIP_STEPS")
        .or(var_csv("HK_SKIP_STEP"))
        .unwrap_or_default()
});

// When true, allow output summaries to be printed in text mode
pub static HK_SUMMARY_TEXT: LazyLock<bool> = LazyLock::new(|| var_true("HK_SUMMARY_TEXT"));

// Cache control - defaults to enabled in release builds, disabled in debug builds
// Can be overridden with HK_CACHE=1 or HK_CACHE=0
pub static HK_CACHE: LazyLock<bool> = LazyLock::new(|| {
    var("HK_CACHE")
        .map(|_| !var_false("HK_CACHE"))
        .unwrap_or(!cfg!(debug_assertions)) // Default: enabled in release, disabled in debug
});

// Tracing configuration
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TraceMode {
    Off,
    Text,
    Json,
}

pub static HK_TRACE: LazyLock<TraceMode> =
    LazyLock::new(|| match var("HK_TRACE").map(|v| v.to_lowercase()) {
        Ok(v) if v == "json" => TraceMode::Json,
        Ok(v) if v == "1" || v == "true" => TraceMode::Text,
        _ => TraceMode::Off,
    });

pub static HK_JSON: LazyLock<bool> = LazyLock::new(|| var_true("HK_JSON"));

pub static GIT_INDEX_FILE: LazyLock<Option<PathBuf>> = LazyLock::new(|| var_path("GIT_INDEX_FILE"));

pub static HK_PKL_HTTP_REWRITE: LazyLock<Option<String>> =
    LazyLock::new(|| var("HK_PKL_HTTP_REWRITE").ok());

pub static HK_PKL_CA_CERTIFICATES: LazyLock<Option<PathBuf>> =
    LazyLock::new(|| var_path("HK_PKL_CA_CERTIFICATES"));

pub static HK_PKL_CACHE_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    var_path("HK_PKL_CACHE_DIR").unwrap_or(
        dirs::cache_dir()
            .unwrap_or(HOME_DIR.join(".cache"))
            .join("pklr"),
    )
});

pub static HK_PKL_OFFLINE: LazyLock<bool> = LazyLock::new(|| var_true("HK_PKL_OFFLINE"));

/// Seconds a fetched `hk:/git/...@~branch` module is used before it is
/// fetched again.
pub static HK_PKL_GIT_BRANCH_TTL: LazyLock<u64> = LazyLock::new(|| {
    var("HK_PKL_GIT_BRANCH_TTL")
        .ok()
        .and_then(|val| val.trim().parse().ok())
        .unwrap_or(3600)
});

/// Seed the pkl cache with the package embedded in this binary.
pub static HK_PKL_EMBEDDED: LazyLock<bool> = LazyLock::new(|| !var_false("HK_PKL_EMBEDDED"));

/// System's ARG_MAX value, memoized for performance
pub static ARG_MAX: LazyLock<usize> = LazyLock::new(|| {
    #[cfg(unix)]
    {
        // Try to get the system's ARG_MAX using sysconf
        // sysconf returns -1 on error or if the value is indeterminate
        unsafe {
            let value = libc::sysconf(libc::_SC_ARG_MAX);
            // Must check for -1 before casting to usize, as -1 would become a very large number
            if value != -1 && value > 0 {
                return value as usize;
            }
        }
    }

    // Fallback: Use a conservative 128KB limit that works on most systems
    // This is much smaller than typical ARG_MAX values (often 256KB-2MB)
    // but safe for portability
    128 * 1024
});

fn var_path(name: &str) -> Option<PathBuf> {
    var(name).map(PathBuf::from).ok()
}

fn var_csv(name: &str) -> Option<IndexSet<String>> {
    var(name)
        .map(|val| val.split(',').map(|s| s.trim().to_string()).collect())
        .ok()
}

fn var_log_level(name: &str) -> Option<log::LevelFilter> {
    var(name).ok().and_then(|level| level.parse().ok())
}

fn var_true(name: &str) -> bool {
    var(name)
        .map(|val| val.to_lowercase())
        .map(|val| val == "true" || val == "1")
        .unwrap_or(false)
}

fn var_false(name: &str) -> bool {
    var(name)
        .map(|val| val.to_lowercase())
        .map(|val| val == "false" || val == "0")
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hk_stash_values() {
        for (value, method) in [
            ("git", StashMethod::Git),
            ("patch-file", StashMethod::PatchFile),
            ("none", StashMethod::None),
            ("true", StashMethod::Git),
            ("1", StashMethod::Git),
            ("TRUE", StashMethod::Git),
            ("false", StashMethod::None),
            ("0", StashMethod::None),
        ] {
            assert_eq!(parse_stash_method("HK_STASH", value), Ok(method), "{value}");
        }
        let err = parse_stash_method("HK_STASH", "bogus").unwrap_err();
        assert!(err.contains("invalid HK_STASH value \"bogus\""), "{err}");
    }

    #[test]
    fn test_arg_max_is_valid() {
        // ARG_MAX should be a reasonable value, not extremely large
        let arg_max = *ARG_MAX;

        // Should be at least the fallback value
        assert!(arg_max >= 128 * 1024, "ARG_MAX too small: {}", arg_max);

        // Should not be an unreasonably large value (like -1 cast to usize)
        // On most systems, ARG_MAX is between 128KB and 2MB
        // We'll use 10MB as an upper bound to catch the -1 bug
        assert!(
            arg_max <= 10 * 1024 * 1024,
            "ARG_MAX suspiciously large (possible -1 cast): {}",
            arg_max
        );
    }

    #[test]
    #[cfg(unix)]
    fn test_arg_max_unix_sysconf() {
        // On Unix systems, verify that sysconf returns a valid value or we use the fallback
        unsafe {
            let value = libc::sysconf(libc::_SC_ARG_MAX);
            if value == -1 {
                // If sysconf fails, we should use the fallback
                assert_eq!(*ARG_MAX, 128 * 1024);
            } else {
                // If sysconf succeeds, ARG_MAX should match it
                assert_eq!(*ARG_MAX, value as usize);
            }
        }
    }
}
