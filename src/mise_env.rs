use indexmap::IndexMap;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use crate::Result;

/// Cache of `mise env` results, resolved at most once per directory per hk
/// invocation. Keyed by the directory: a step's `dir` or a job's workspace.
static CACHE: LazyLock<Mutex<HashMap<PathBuf, Lookup>>> = LazyLock::new(Default::default);

/// One directory's lookup; `None` inside once it has failed.
type Lookup = Arc<tokio::sync::OnceCell<Option<EnvMap>>>;

type EnvMap = Arc<IndexMap<String, String>>;

/// Resolve the mise environment for a directory by running `mise env --json`
/// there. This picks up tools and env vars defined by that directory's mise
/// config (e.g. a subproject's mise.toml in a monorepo), which the hk process
/// itself doesn't have when it was started from the repo root.
///
/// Returns `None` when mise is unavailable or fails; the error is logged once
/// per directory.
pub async fn mise_env_for_dir(dir: &Path) -> Option<EnvMap> {
    let cell = CACHE
        .lock()
        .unwrap()
        .entry(dir.to_path_buf())
        .or_default()
        .clone();
    cell.get_or_init(|| async {
        match fetch(dir).await {
            Ok(env) => Some(Arc::new(env)),
            Err(err) => {
                warn!("mise env failed in {}: {err}", dir.display());
                None
            }
        }
    })
    .await
    .clone()
}

async fn fetch(dir: &Path) -> Result<IndexMap<String, String>> {
    let output = tokio::process::Command::new("mise")
        .args(["env", "--json"])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .kill_on_drop(true)
        .output()
        .await?;
    if !output.status.success() {
        jdx_err::bail!(
            "mise env exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}
