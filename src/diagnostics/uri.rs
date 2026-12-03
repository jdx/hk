//! Local paths for the files SARIF logs name.

use serde_json::Value;
use std::path::{Path, PathBuf};

/// The local path an `artifactLocation` names: a `file:` URI, or a relative
/// URI resolved against its `uriBaseId` from the run's `originalUriBaseIds`,
/// or else against the working directory. `None` for a base that can't be
/// resolved, rather than guessing at a file.
pub fn artifact_path(location: &Value, bases: &Value) -> Option<PathBuf> {
    resolve_uri(location, bases, 0)
}

/// The path a diagnostic records for an `artifactLocation`. Like
/// [`artifact_path`], but a finding keeps its location when that can't resolve
/// one: a relative URI stays relative, and a URI that names no local file (an
/// `https:` one, say) is kept as written.
pub(super) fn diagnostic_path(location: &Value, bases: &Value) -> Option<String> {
    let uri = location["uri"].as_str()?;
    let is_file = uri.starts_with("file:");
    if !is_file && uri.contains("://") {
        return Some(uri.to_string());
    }
    Some(match artifact_path(location, bases) {
        Some(path) => path.to_string_lossy().into_owned(),
        None if is_file => uri.to_string(),
        None => percent_decode(uri),
    })
}

/// The URI that names a diagnostic's `path` in a SARIF log, the reverse of
/// [`diagnostic_path`]: a relative path becomes a percent-encoded relative
/// reference and an absolute one a `file:` URI. A path that is already a URI is
/// kept as written.
pub(super) fn path_uri(path: &str) -> String {
    if path.contains("://") {
        return path.to_string();
    }
    if Path::new(path).is_absolute()
        && let Ok(url) = url::Url::from_file_path(path)
    {
        return url.into();
    }
    if cfg!(windows) {
        percent_encode(&path.replace('\\', "/"))
    } else {
        percent_encode(path)
    }
}

/// `path`, an absolute path, relative to the repository root, or `None` when it
/// isn't under it. hk runs from the work tree root, so that is the current
/// directory.
pub fn repo_relative(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute() {
        return None;
    }
    let cwd = std::env::current_dir().ok()?;
    if let Ok(relative) = path.strip_prefix(&cwd) {
        return Some(relative.to_path_buf());
    }
    let root = cwd.canonicalize().ok()?;
    if let Ok(relative) = path.strip_prefix(&root) {
        return Some(relative.to_path_buf());
    }
    // A tool can name the repository through a symlink to it, as Go programs do
    // when `$PWD` goes through one. The file name is left unresolved so a
    // symlinked file keeps its own path.
    let resolved = path.parent()?.canonicalize().ok()?.join(path.file_name()?);
    resolved.strip_prefix(&root).ok().map(Path::to_path_buf)
}

fn resolve_uri(location: &Value, bases: &Value, depth: usize) -> Option<PathBuf> {
    let uri = location["uri"].as_str()?;
    if uri.starts_with("file:") {
        return url::Url::parse(uri).ok()?.to_file_path().ok();
    }
    let relative = PathBuf::from(percent_decode(uri));
    match location["uriBaseId"].as_str() {
        None => Some(relative),
        // Bases can refer to other bases; a cycle is not resolvable.
        Some(_) if depth > 8 => None,
        Some(id) => {
            let base = &bases[id];
            if base.is_null() {
                return None;
            }
            // A base with no `uri` is one the tool leaves for the reader to
            // supply, typically the directory it ran in.
            if base["uri"].is_null() {
                return Some(relative);
            }
            Some(resolve_uri(base, bases, depth + 1)?.join(relative))
        }
    }
}

/// Escape what a relative URI reference's path can't hold as written. `:` is
/// escaped too, since one in the first segment would read as a scheme.
fn percent_encode(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=@/".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Decode `%XX` escapes in a relative URI reference.
fn percent_decode(uri: &str) -> String {
    let bytes = uri.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_and_file_uris_resolve_to_paths() {
        let none = serde_json::json!({});
        assert_eq!(
            artifact_path(
                &serde_json::json!({"uri": ".github/workflows/a%20b.yml"}),
                &none
            ),
            Some(PathBuf::from(".github/workflows/a b.yml"))
        );
        #[cfg(unix)]
        assert_eq!(
            artifact_path(&serde_json::json!({"uri": "file:///repo/a.yml"}), &none),
            Some(PathBuf::from("/repo/a.yml"))
        );
    }

    #[test]
    fn uri_base_ids_resolve_through_the_run() {
        let bases = serde_json::json!({
            "ROOT": {"uri": "file:///repo/"},
            "SRC": {"uri": "src/", "uriBaseId": "ROOT"},
            "CWD": {},
        });
        #[cfg(unix)]
        assert_eq!(
            artifact_path(
                &serde_json::json!({"uri": "a.rs", "uriBaseId": "SRC"}),
                &bases
            ),
            Some(PathBuf::from("/repo/src/a.rs"))
        );
        assert_eq!(
            artifact_path(
                &serde_json::json!({"uri": "a.rs", "uriBaseId": "CWD"}),
                &bases
            ),
            Some(PathBuf::from("a.rs"))
        );
        assert_eq!(
            artifact_path(
                &serde_json::json!({"uri": "a.rs", "uriBaseId": "MISSING"}),
                &bases
            ),
            None
        );
    }

    #[cfg(unix)]
    #[test]
    fn diagnostic_paths_keep_what_cannot_be_resolved() {
        let none = serde_json::json!({});
        let path = |location: Value| diagnostic_path(&location, &none);
        assert_eq!(
            path(serde_json::json!({"uri": "file:///repo/a%20b.yml"})).as_deref(),
            Some("/repo/a b.yml")
        );
        assert_eq!(
            path(serde_json::json!({"uri": "a%20b.yml", "uriBaseId": "%SRCROOT%"})).as_deref(),
            Some("a b.yml")
        );
        assert_eq!(
            path(serde_json::json!({"uri": "https://example.com/a%20b"})).as_deref(),
            Some("https://example.com/a%20b")
        );
        // A `file:` URI naming another host has no local path.
        assert_eq!(
            path(serde_json::json!({"uri": "file://host/a.yml"})).as_deref(),
            Some("file://host/a.yml")
        );
        assert_eq!(path(serde_json::json!({})), None);
    }

    #[test]
    fn repo_relative_strips_only_the_repository_root() {
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(
            repo_relative(&cwd.join("src/a.rs")),
            Some(PathBuf::from("src/a.rs"))
        );
        assert_eq!(repo_relative(Path::new("src/a.rs")), None);
        assert_eq!(repo_relative(cwd.parent().unwrap()), None);
    }

    #[cfg(unix)]
    #[test]
    fn repo_relative_sees_through_a_symlink_to_the_repository() {
        let tmp = tempfile::tempdir().unwrap();
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(std::env::current_dir().unwrap(), &link).unwrap();
        assert_eq!(
            repo_relative(&link.join("src/lib.rs")),
            Some(PathBuf::from("src/lib.rs"))
        );
    }
}
