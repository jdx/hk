//! `clean_git_env`: start a step's commands without the variables that tie git
//! to the repository the hook is running for.

use ensembler::CmdLineRunner;
use std::ffi::OsStr;

/// What `git rev-parse --local-env-vars` lists. Kept here so hk does not have
/// to run git before every step.
const LOCAL_ENV_VARS: &[&str] = &[
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_CONFIG",
    "GIT_CONFIG_COUNT",
    "GIT_CONFIG_PARAMETERS",
    "GIT_DIR",
    "GIT_GRAFT_FILE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_INDEX_FILE",
    // Listed by git before 2.40.
    "GIT_INTERNAL_SUPER_PREFIX",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_OBJECT_DIRECTORY",
    "GIT_PREFIX",
    "GIT_REPLACE_REF_BASE",
    "GIT_SHALLOW_FILE",
    "GIT_WORK_TREE",
];

pub(crate) fn is_local_git_env(name: &OsStr) -> bool {
    let Some(name) = name.to_str() else {
        return false;
    };
    // Windows environment variable names are case-insensitive.
    let name = if cfg!(windows) {
        name.to_ascii_uppercase()
    } else {
        name.to_string()
    };
    // The numbered pairs belong to `GIT_CONFIG_COUNT`.
    LOCAL_ENV_VARS.contains(&name.as_str())
        || name.starts_with("GIT_CONFIG_KEY_")
        || name.starts_with("GIT_CONFIG_VALUE_")
}

/// Replace the environment `cmd` inherits with hk's own, minus git's
/// repository-local variables. Call this before setting any variable on `cmd`,
/// since it discards those too.
pub(crate) fn without_local_git_env(cmd: CmdLineRunner) -> CmdLineRunner {
    cmd.env_clear()
        .envs(std::env::vars_os().filter(|(name, _)| !is_local_git_env(name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_every_variable_git_calls_repository_local() {
        let output = std::process::Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .unwrap();
        assert!(output.status.success());
        for name in String::from_utf8(output.stdout).unwrap().lines() {
            assert!(is_local_git_env(OsStr::new(name)), "{name} is missing");
        }
    }

    #[test]
    fn removes_numbered_config_pairs_but_keeps_other_git_variables() {
        for name in ["GIT_CONFIG_KEY_0", "GIT_CONFIG_VALUE_12"] {
            assert!(is_local_git_env(OsStr::new(name)), "{name}");
        }
        for name in ["GIT_AUTHOR_NAME", "GIT_CONFIG_GLOBAL", "GIT_SSH", "PATH"] {
            assert!(!is_local_git_env(OsStr::new(name)), "{name}");
        }
    }
}
