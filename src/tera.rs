use std::{borrow::Cow, path::Path, sync::LazyLock};

use crate::{Result, git_util, step::ShellType};
use itertools::Itertools;
use serde::Serialize;
use tera::Tera;

pub fn render(input: &str, ctx: &Context) -> Result<String> {
    let tera = Tera::default();
    let output = tera.render_str(input, &ctx.ctx, false)?;
    Ok(output)
}

static BASE_CONTEXT: LazyLock<tera::Context> = LazyLock::new(|| {
    let mut ctx = tera::Context::new();
    let root = git_util::find_work_tree_root();
    ctx.insert("color", &console::colors_enabled_stderr());
    ctx.insert("root", &root.display().to_string());
    ctx
});

/// `path` as a command argument that can't be mistaken for an option: a leading
/// `-` gets a `./` prefix, so a file named `--help` or `-x` is still read as a
/// file, even by tools that don't support `--`.
pub(crate) fn path_arg(path: &str) -> Cow<'_, str> {
    if path.starts_with('-') {
        Cow::Owned(format!("./{path}"))
    } else {
        Cow::Borrowed(path)
    }
}

#[derive(Clone)]
pub struct Context {
    ctx: tera::Context,
}

impl Default for Context {
    fn default() -> Self {
        Self {
            ctx: BASE_CONTEXT.clone(),
        }
    }
}

impl Context {
    pub fn insert<T: Serialize + ?Sized, S: Into<String>>(&mut self, key: S, val: &T) {
        self.ctx.insert(key.into(), val);
    }

    pub fn string(&self, key: &str) -> Option<String> {
        self.ctx.get(key)?.as_str().map(ToString::to_string)
    }

    pub fn string_list(&self, key: &str) -> Option<Vec<String>> {
        self.ctx.get(key)?.as_array().map(|values| {
            values
                .iter()
                .filter_map(|value| value.as_str().map(ToString::to_string))
                .collect()
        })
    }

    pub fn with_globs<P: AsRef<Path>>(&mut self, globs: &[P]) -> &mut Self {
        let globs = globs.iter().map(|m| m.as_ref().to_str().unwrap()).join(" ");
        self.insert("globs", &globs);
        self
    }

    pub fn with_files<P: AsRef<Path>>(&mut self, shell_type: ShellType, files: &[P]) -> &mut Self {
        let files_list: Vec<String> = files
            .iter()
            .map(|f| f.as_ref().to_str().unwrap().to_string())
            .collect();
        self.insert("files_list", &files_list);
        let quoted_files = files
            .iter()
            .map(|m| shell_type.quote(&path_arg(m.as_ref().to_str().unwrap())))
            .join(" ");
        self.insert("files", &quoted_files);
        self
    }

    pub fn with_workspace_indicator<P: AsRef<Path>>(
        &mut self,
        workspace_indicator: &P,
    ) -> &mut Self {
        let workspace_indicator = workspace_indicator.as_ref();
        let workspace_dir = workspace_indicator
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        self.insert("workspace", &workspace_dir.display().to_string());
        self.insert(
            "workspace_indicator",
            &workspace_indicator.display().to_string(),
        );
        self
    }

    pub fn with_workspace_files<P: AsRef<Path>>(
        &mut self,
        shell_type: ShellType,
        workspace_dir: &Path,
        files: &[P],
    ) -> &mut Self {
        let files_list = files
            .iter()
            .map(|m| {
                let p = m.as_ref();
                let rel = p.strip_prefix(workspace_dir).unwrap_or(p);
                rel.to_str().unwrap().to_string()
            })
            .collect::<Vec<_>>();
        self.insert("workspace_files_list", &files_list);
        let files = files_list
            .iter()
            .map(|file| shell_type.quote(&path_arg(file)))
            .join(" ");
        self.insert("workspace_files", &files);
        self
    }

    /// Returns a clone of this context where `files` and `workspace_files` are
    /// re-quoted with [`ShellType::quote_display`], so commands rendered from it
    /// for users never contain hk's internal cmd.exe percent placeholder. Text
    /// that merely looks like the placeholder elsewhere is left alone.
    pub fn for_user(&self, shell_type: ShellType) -> Self {
        let mut ctx = self.clone();
        for (list, joined) in [
            ("files_list", "files"),
            ("workspace_files_list", "workspace_files"),
        ] {
            if let Some(items) = self.string_list(list) {
                let quoted = items
                    .iter()
                    .map(|f| shell_type.quote_display(&path_arg(f)))
                    .join(" ");
                ctx.insert(joined, &quoted);
            }
        }
        ctx
    }

    /// Returns a clone of this context where `files` and `workspace_files`
    /// are truncated to "first_file …" when there is more than one file.
    /// Used to render the human-readable progress message — keeps the
    /// rendered command compact for steps matching hundreds of files
    /// while still showing one concrete path.
    pub fn for_display(&self) -> Self {
        let mut ctx = self.clone();
        if let Some(truncated) = truncate_quoted_list(self.ctx.get("files")) {
            ctx.insert("files", &truncated);
        }
        if let Some(truncated) = truncate_quoted_list(self.ctx.get("workspace_files")) {
            ctx.insert("workspace_files", &truncated);
        }
        if let Some(truncated) = truncate_string_list(self.ctx.get("files_list")) {
            ctx.insert("files_list", &truncated);
        }
        if let Some(truncated) = truncate_string_list(self.ctx.get("workspace_files_list")) {
            ctx.insert("workspace_files_list", &truncated);
        }
        ctx
    }
}

fn truncate_string_list(value: Option<&tera::Value>) -> Option<Vec<String>> {
    let values = value?.as_array()?;
    if values.len() <= 1 {
        return None;
    }
    Some(vec![values[0].as_str()?.to_string(), "…".to_string()])
}

/// Truncate a space-separated quoted-token list to "first …" when it
/// contains more than one token. Returns `None` if the value is missing,
/// not a string, or has 0–1 tokens (no truncation needed).
fn truncate_quoted_list(value: Option<&tera::Value>) -> Option<String> {
    let s = value.and_then(|v| v.as_str())?;
    let mut tokens = split_quoted_tokens(s);
    let first = tokens.next()?;
    tokens.next()?;
    Some(format!("{first} …"))
}

/// Split a `with_files`-style joined string back into its quoted tokens.
/// Tokens are space-separated; quoted tokens preserve embedded spaces.
/// Honors `\\` escapes inside quoted runs because that's what `ShellType::quote`
/// emits on Unix shells.
fn split_quoted_tokens(s: &str) -> impl Iterator<Item = &str> {
    let bytes = s.as_bytes();
    let mut start = 0usize;
    std::iter::from_fn(move || {
        while start < bytes.len() && bytes[start] == b' ' {
            start += 1;
        }
        if start >= bytes.len() {
            return None;
        }
        let token_start = start;
        let mut quote: Option<u8> = None;
        let mut i = start;
        while i < bytes.len() {
            let b = bytes[i];
            match quote {
                Some(q) => {
                    if b == b'\\' && i + 1 < bytes.len() {
                        i += 2;
                        continue;
                    }
                    if b == q {
                        quote = None;
                    }
                }
                None => {
                    if b == b' ' {
                        break;
                    }
                    if b == b'\'' || b == b'"' {
                        quote = Some(b);
                    }
                }
            }
            i += 1;
        }
        let token = &s[token_start..i];
        start = i;
        Some(token)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(s: &str) -> Vec<&str> {
        split_quoted_tokens(s).collect()
    }

    #[test]
    fn split_quoted_tokens_handles_unquoted() {
        assert_eq!(split("a b c"), vec!["a", "b", "c"]);
    }

    #[test]
    fn split_quoted_tokens_preserves_single_quoted_spaces() {
        assert_eq!(
            split("'has space.txt' other.txt"),
            vec!["'has space.txt'", "other.txt"]
        );
    }

    #[test]
    fn split_quoted_tokens_handles_escaped_quote_in_double() {
        assert_eq!(split(r#""a\"b" c"#), vec![r#""a\"b""#, "c"]);
    }

    #[test]
    fn truncate_quoted_list_returns_none_for_single_token() {
        let v = tera::Value::from("only.txt");
        assert_eq!(truncate_quoted_list(Some(&v)), None);
    }

    #[test]
    fn truncate_quoted_list_truncates_multiple_tokens() {
        let v = tera::Value::from("first.txt second.txt third.txt");
        assert_eq!(
            truncate_quoted_list(Some(&v)),
            Some("first.txt …".to_string())
        );
    }

    #[test]
    fn truncate_quoted_list_preserves_quoted_first_token() {
        let v = tera::Value::from("'a b.txt' other.txt");
        assert_eq!(
            truncate_quoted_list(Some(&v)),
            Some("'a b.txt' …".to_string())
        );
    }

    #[test]
    fn truncate_quoted_list_returns_none_for_empty_or_missing() {
        assert_eq!(truncate_quoted_list(None), None);
        let v = tera::Value::from("");
        assert_eq!(truncate_quoted_list(Some(&v)), None);
        let v = tera::Value::from("   ");
        assert_eq!(truncate_quoted_list(Some(&v)), None);
    }

    #[test]
    fn for_display_truncates_raw_file_lists() {
        let mut ctx = Context::default();
        ctx.insert("files_list", &vec!["a b.txt", "c.txt"]);

        assert_eq!(
            ctx.for_display().string_list("files_list"),
            Some(vec!["a b.txt".to_string(), "…".to_string()])
        );
    }

    #[test]
    fn files_starting_with_a_dash_are_not_options() {
        let mut ctx = Context::default();
        ctx.with_files(ShellType::Bash, &["--help", "a-b.txt", "sub/-x"]);
        ctx.with_workspace_files(ShellType::Bash, Path::new("sub"), &["sub/-x"]);

        for ctx in [ctx.for_user(ShellType::Bash), ctx] {
            assert_eq!(
                ctx.string("files").as_deref(),
                Some("./--help a-b.txt sub/-x")
            );
            assert_eq!(ctx.string("workspace_files").as_deref(), Some("./-x"));
            // The raw list keeps the names as they are, for use on stdin.
            assert_eq!(
                ctx.string_list("files_list"),
                Some(vec!["--help".into(), "a-b.txt".into(), "sub/-x".into()])
            );
        }
    }

    #[test]
    fn for_user_hides_cmd_percent_placeholder_only_in_files() {
        let mut ctx = Context::default();
        ctx.with_files(ShellType::Cmd, &["100%.txt"]);
        assert_eq!(
            ctx.ctx.get("files").and_then(|v| v.as_str()),
            Some("\"100%HK_CMD_PERCENT%.txt\"")
        );
        assert_eq!(
            ctx.for_user(ShellType::Cmd)
                .ctx
                .get("files")
                .and_then(|v| v.as_str()),
            Some("\"100%.txt\"")
        );
    }
}
