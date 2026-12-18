//! Pkl modules from git repositories, served under `hk:/git/`.
//!
//! `hk:/git/github.com/acme/hk-config@v1.2.0/hk.pkl` is the file `hk.pkl` in
//! the repository `https://github.com/acme/hk-config` at the tag `v1.2.0`.
//! hk fetches the repository once with the system `git`, so SSH keys,
//! credential helpers and `url.<base>.insteadOf` rules apply as they do for
//! any other fetch, and keeps its `.pkl` files under `HK_CACHE_DIR`. Every
//! later read is served from that copy with no network and no `git` process.
//!
//! The ref is a tag or a full commit SHA, which never change once cached, or
//! a branch written `@~main`. A branch moves, so its cached copy is refetched
//! once it is older than [`branch_ttl`]; a plain `@main` is a tag name, never
//! a branch, so a branch is always an explicit choice.
//!
//! Only the repository's regular `.pkl` files are extracted, read straight
//! from git's object database: nothing is checked out, so no filter, hook,
//! LFS smudge or submodule of the fetched repository runs, and a symlink in
//! it is not followed out of the tree.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

/// The path under the `hk:` scheme that git modules live in.
pub const PREFIX: &str = "git/";

/// Why this process must not fetch, when it must not. Set before the
/// configuration is loaded (by `--safe`).
static FETCH_FORBIDDEN: OnceLock<String> = OnceLock::new();

/// Refuse network fetches from now on; cached repositories still load.
pub fn forbid_fetch(reason: impl Into<String>) {
    let _ = FETCH_FORBIDDEN.set(reason.into());
}

/// A module in a git repository at a pinned ref, parsed from the path of a
/// `hk:/git/...` URI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitModule {
    /// `github.com/acme/hk-config`
    pub repo: String,
    pub rev: Rev,
    /// The module's path segments inside the repository.
    pub path: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rev {
    Tag(String),
    /// A full commit SHA, lowercased.
    Commit(String),
    /// A branch, written `~name` in the URI. Git forbids `~` in ref names, so
    /// it cannot be mistaken for a tag.
    Branch(String),
}

impl Rev {
    /// The ref as written in the URI.
    fn label(&self) -> String {
        match self {
            Rev::Tag(tag) => tag.clone(),
            Rev::Commit(sha) => sha.clone(),
            Rev::Branch(branch) => format!("~{branch}"),
        }
    }
}

impl GitModule {
    /// Parse the part of a `hk:/git/...` URI after `hk:/git/`:
    /// `<host>/<repository path>@<ref>/<module path>`.
    pub fn parse(rest: &str) -> Result<Self, String> {
        let decoded = percent_decode(rest)
            .ok_or_else(|| format!("`hk:/{PREFIX}{rest}` is not a valid URI path"))?;
        let segments: Vec<&str> = decoded.split('/').collect();
        let usage = || {
            format!(
                "`hk:/{PREFIX}{rest}` is not a git module URI; write `hk:/git/<host>/<repository>@<tag, commit SHA, or ~branch>/<path>.pkl`, such as `hk:/git/github.com/acme/hk-config@v1.0.0/hk.pkl`"
            )
        };
        for segment in &segments {
            if !valid_segment(segment) {
                return Err(format!(
                    "{}: `{segment}` is not allowed as a path segment, so the path cannot leave the repository",
                    usage()
                ));
            }
        }
        // The host, any repository path segments, then `name@ref`.
        let at = segments
            .iter()
            .position(|segment| segment.contains('@'))
            .ok_or_else(usage)?;
        if at < 1 {
            return Err(usage());
        }
        let host = segments[0];
        if !host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.'))
        {
            return Err(format!("{}: `{host}` is not a host name", usage()));
        }
        let (name, rev) = segments[at].split_once('@').ok_or_else(usage)?;
        if name.is_empty() || rev.is_empty() {
            return Err(usage());
        }
        let path: Vec<String> = segments[at + 1..].iter().map(|s| s.to_string()).collect();
        if path.is_empty() {
            return Err(usage());
        }
        let mut repo: Vec<&str> = segments[..at].to_vec();
        repo.push(name);
        let rev = parse_rev(rev).map_err(|why| format!("{}: {why}", usage()))?;
        Ok(Self {
            repo: repo.join("/"),
            rev,
            path,
        })
    }

    /// The URL hk asks git to fetch. Git's `url.<base>.insteadOf` rules can
    /// turn it into an SSH URL or a mirror.
    pub fn remote_url(&self) -> String {
        format!("https://{}", self.repo)
    }

    /// `github.com/acme/hk-config@v1.2.0`
    pub fn display_repo(&self) -> String {
        format!("{}@{}", self.repo, self.rev.label())
    }

    fn cache_dir(&self) -> PathBuf {
        let key = crate::hash::hash_to_str(&(self.remote_url(), self.rev.label()));
        let name = self
            .repo
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            .collect::<String>();
        cache_root().join(format!("{name}-{key}"))
    }
}

/// Where fetched repositories are kept.
pub fn cache_root() -> PathBuf {
    crate::env::HK_CACHE_DIR.join("git")
}

fn valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && !segment
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':'))
}

fn parse_rev(rev: &str) -> Result<Rev, String> {
    // The `~` already selects branches, so a branch named like a SHA is fine.
    if let Some(branch) = rev.strip_prefix('~') {
        return if valid_ref_name(branch) {
            Ok(Rev::Branch(branch.to_string()))
        } else {
            Err(format!("`{rev}` is not a valid branch name"))
        };
    }
    let is_hex = rev.chars().all(|c| c.is_ascii_hexdigit());
    if is_hex && (rev.len() == 40 || rev.len() == 64) {
        return Ok(Rev::Commit(rev.to_ascii_lowercase()));
    }
    if !valid_ref_name(rev) {
        return Err(format!("`{rev}` is not a valid tag name"));
    }
    Ok(Rev::Tag(rev.to_string()))
}

/// Whether `name` passes `git check-ref-format` as one component of a ref name.
fn valid_ref_name(name: &str) -> bool {
    !(name.is_empty()
        || name.starts_with(['-', '.'])
        || name.ends_with('.')
        || name.ends_with(".lock")
        || name == "@"
        || name.contains("..")
        || name.contains("@{")
        || name
            .chars()
            .any(|c| c.is_ascii_control() || " ~^:?*[\\".contains(c)))
}

fn percent_decode(s: &str) -> Option<String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The source of the git module at `rest` (the URI path after `hk:/git/`),
/// fetching its repository first if it is not cached. `None` when the
/// repository has no such `.pkl` file.
pub fn read_module(rest: &str) -> Result<Option<String>, String> {
    let module = GitModule::parse(rest)?;
    let tree = ensure_fetched(&module)?;
    let mut file = tree;
    file.extend(&module.path);
    match std::fs::read_to_string(&file) {
        Ok(source) => Ok(Some(source)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("failed to read {}: {err}", file.display())),
    }
}

/// Explain a `hk:/git/` URI that names no module.
pub fn not_found_message(rest: &str) -> String {
    match GitModule::parse(rest) {
        Ok(module) => format!(
            "{} has no file `{}`; check the path, and that it is a `.pkl` file committed at that ref (hk serves only `.pkl` files from a git repository)",
            module.display_repo(),
            module.path.join("/")
        ),
        Err(err) => err,
    }
}

/// The directory holding the module's repository files, fetched if needed.
fn ensure_fetched(module: &GitModule) -> Result<PathBuf, String> {
    let dir = module.cache_dir();
    if matches!(module.rev, Rev::Branch(_)) {
        let commit = branch_commit(module, &dir)?;
        let id = format!("{}@{}", module.repo, module.rev.label());
        // Every read is recorded, so each evaluation sees the branches it
        // read even when an earlier one read them too.
        record_branch_read(id, commit.clone());
        return Ok(dir.join(commit).join("tree"));
    }
    let tree = dir.join("tree");
    if tree.is_dir() {
        return Ok(tree);
    }
    let not_cached = |why: &str| {
        format!(
            "{} is not in hk's cache ({}), and {why}",
            module.display_repo(),
            dir.display()
        )
    };
    if *crate::env::HK_PKL_OFFLINE {
        return Err(not_cached(
            "HK_PKL_OFFLINE is set; unset it to fetch the repository once",
        ));
    }
    if let Some(reason) = FETCH_FORBIDDEN.get() {
        return Err(not_cached(reason));
    }
    fetch(module, |_| dir.clone())?;
    Ok(tree)
}

/// How long a fetched branch is used before it is fetched again:
/// `HK_PKL_GIT_BRANCH_TTL` seconds, an hour when unset, `0` to fetch the
/// branch once in every hk process.
pub fn branch_ttl() -> Duration {
    Duration::from_secs(*crate::env::HK_PKL_GIT_BRANCH_TTL)
}

/// The commit of each branch this process uses, by cache directory. A branch
/// is settled once per process: every read of it in one run sees one commit,
/// however many files import each other, and the lock keeps threads from
/// fetching it twice.
static BRANCHES_SETTLED: Mutex<Option<HashMap<PathBuf, (String, String)>>> = Mutex::new(None);

/// A branch's cache directory holds one immutable directory per commit
/// fetched (`<commit>/tree`) and `head`, which names the newest. Nothing
/// is replaced or removed, so a process that settled on a commit keeps
/// reading it while another refreshes the branch.
fn read_head(dir: &Path) -> Option<(String, Option<Duration>)> {
    let (commit, age, _) = read_head_with_start(dir)?;
    Some((commit, age))
}

/// [`read_head`], with when the fetch that wrote it began (milliseconds since
/// the Unix epoch, `0` if unrecorded).
fn read_head_with_start(dir: &Path) -> Option<(String, Option<Duration>, u128)> {
    // One handle for the content and its age, so a replacement of `head`
    // between the two cannot give a commit another commit's timestamp.
    let mut file = std::fs::File::open(dir.join("head")).ok()?;
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    let json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let commit = json["commit"].as_str()?.to_string();
    if !commit.chars().all(|c| c.is_ascii_hexdigit()) || !dir.join(&commit).join("tree").is_dir() {
        return None;
    }
    let age = file
        .metadata()
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| SystemTime::now().duration_since(time).ok());
    let started = json["started_ms"].as_u64().unwrap_or(0) as u128;
    Some((commit, age, started))
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

/// Point `head` at `commit`, fetched by a fetch that began at `started`. A
/// fetch that began before the one that wrote `head` may have seen an older
/// state of the branch, so it leaves `head` alone and its commit is used by
/// this process only.
fn write_head(dir: &Path, commit: &str, started: u128) -> Result<(), String> {
    // The comparison and the replacement happen under one lock, so processes
    // cannot both pass the comparison and then replace `head` in the wrong order.
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("head.lock"))
        .map_err(|e| format!("failed to open {}: {e}", dir.join("head.lock").display()))?;
    lock.lock()
        .map_err(|e| format!("failed to lock {}: {e}", dir.display()))?;
    if read_head_with_start(dir).is_some_and(|(_, _, newer)| newer > started) {
        return Ok(());
    }
    let tmp = dir.join(format!(".head-{}-{commit}", std::process::id()));
    std::fs::write(
        &tmp,
        serde_json::json!({ "commit": commit, "started_ms": started as u64 }).to_string(),
    )
    .map_err(|e| format!("failed to write to {}: {e}", dir.display()))?;
    // On Windows a scanner or another hk reading `head` can make the replace
    // fail for a moment.
    let mut result = std::fs::rename(&tmp, dir.join("head"));
    for _ in 0..10 {
        if result.is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        result = std::fs::rename(&tmp, dir.join("head"));
    }
    result.map_err(|e| {
        std::fs::remove_file(&tmp).ok();
        format!("failed to write to {}: {e}", dir.display())
    })
}

/// The commit of the branch this process uses: the newest cached one while
/// it is younger than [`branch_ttl`], else the branch fetched again. A
/// refresh that fails, or is not allowed (offline, `--safe`), keeps the
/// cached commit, with a warning when it failed; with none cached, it is an
/// error.
fn branch_commit(module: &GitModule, dir: &Path) -> Result<String, String> {
    let mut guard = BRANCHES_SETTLED.lock().unwrap_or_else(|e| e.into_inner());
    let settled = guard.get_or_insert_with(HashMap::new);
    if let Some((_, commit)) = settled.get(dir) {
        return Ok(commit.clone());
    }
    let id = format!("{}@{}", module.repo, module.rev.label());
    let mut settle = |commit: String| {
        settled.insert(dir.to_path_buf(), (id.clone(), commit.clone()));
        Ok(commit)
    };
    let cached = read_head(dir);
    // A copy dated in the future (a clock set back) is not trusted.
    if let Some((commit, Some(age))) = &cached
        && *age < branch_ttl()
    {
        return settle(commit.clone());
    }
    let blocked = if *crate::env::HK_PKL_OFFLINE {
        Some("HK_PKL_OFFLINE is set; unset it to fetch the branch")
    } else {
        FETCH_FORBIDDEN.get().map(String::as_str)
    };
    if let Some(reason) = blocked {
        return match cached {
            Some((commit, _)) => settle(commit),
            None => Err(format!(
                "{} is not in hk's cache ({}), and {reason}",
                module.display_repo(),
                dir.display()
            )),
        };
    }
    let started = now_ms();
    match fetch(module, |commit| dir.join(commit)) {
        Ok(commit) => {
            // The copy is good for this run whether or not it is recorded.
            if let Err(err) = write_head(dir, &commit, started) {
                warn!(
                    "could not record the fresh copy of {}: {err}",
                    module.display_repo()
                );
            }
            settle(commit)
        }
        Err(err) => match cached {
            Some((commit, _)) => {
                warn!(
                    "could not refresh {}, using the copy fetched earlier: {err}",
                    module.display_repo()
                );
                settle(commit)
            }
            // Another hk may have published a copy while this fetch failed.
            None => match read_head(dir) {
                Some((commit, _)) => {
                    warn!(
                        "could not refresh {}, using the copy another hk fetched: {err}",
                        module.display_repo()
                    );
                    settle(commit)
                }
                None => Err(err),
            },
        },
    }
}

/// Branch modules read, in order, as `(<host>/<repository>@~<branch>, commit)`.
static BRANCH_READS: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn record_branch_read(id: String, commit: String) {
    BRANCH_READS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push((id, commit));
}

/// A point in the branch reads, for [`branches_read_since`].
pub fn branch_reads_mark() -> usize {
    BRANCH_READS.lock().unwrap_or_else(|e| e.into_inner()).len()
}

/// The branches whose modules were read since `mark`, with their commits: what
/// an evaluation that started at `mark` depended on.
pub fn branches_read_since(mark: usize) -> BTreeMap<String, String> {
    let reads = BRANCH_READS.lock().unwrap_or_else(|e| e.into_inner());
    reads.iter().skip(mark).cloned().collect()
}

/// Settle the branch named by an id from [`branches_read_since`] and return its
/// commit, so a cache of what it served can be keyed on the commit.
pub fn settle_branch(id: &str) -> Result<String, String> {
    // The repository has no `@`; the branch name may.
    let (repo, rev) = id
        .split_once('@')
        .ok_or_else(|| format!("`{id}` is not a branch id"))?;
    let module = GitModule {
        repo: repo.to_string(),
        rev: parse_rev(rev)?,
        path: Vec::new(),
    };
    if !matches!(module.rev, Rev::Branch(_)) {
        return Err(format!("`{id}` is not a branch id"));
    }
    branch_commit(&module, &module.cache_dir())
}

/// Fetch the module's repository at its ref and extract its `.pkl` files to
/// `dest/tree`, where `dest` is `dest_for(commit)`. Return the commit. The
/// work happens in a temporary directory beside the cache: the scratch
/// repository in `repo.git` and the result in `out`, which alone is renamed
/// into place when complete, so a concurrent hk sees either nothing or a
/// whole tree and never the repository. When two fetch at once, the first
/// rename wins.
fn fetch(module: &GitModule, dest_for: impl Fn(&str) -> PathBuf) -> Result<String, String> {
    let root = cache_root();
    std::fs::create_dir_all(&root)
        .map_err(|e| format!("failed to create {}: {e}", root.display()))?;
    let staging = tempfile::Builder::new()
        .prefix(".fetch-")
        .tempdir_in(&root)
        .map_err(|e| format!("failed to create a directory in {}: {e}", root.display()))?;
    let git_dir = staging.path().join("repo.git");
    let out = staging.path().join("out");
    let tree = out.join("tree");

    let url = module.remote_url();
    let what = module.display_repo();
    debug!("fetching {what} from {url}");
    // A fetch needs a repository with the remote's object format. A 64-digit
    // pin says SHA-256; otherwise try SHA-1, the common case, and start over
    // with SHA-256 when the server says it uses that.
    let format = match &module.rev {
        Rev::Commit(sha) if sha.len() == 64 => "sha256",
        _ => "sha1",
    };
    let commit = match init_and_fetch(&git_dir, &url, module, format) {
        Err(err) if format == "sha1" && is_object_format_mismatch(&err) => {
            remove_dir_forced(&git_dir)
                .map_err(|e| format!("failed to remove {}: {e}", git_dir.display()))?;
            init_and_fetch(&git_dir, &url, module, "sha256")?
        }
        result => result?,
    };
    let dest = dest_for(&commit);
    // This commit is cached already: a branch that has not moved.
    if dest.join("tree").is_dir() {
        remove_dir_forced(staging.path()).ok();
        return Ok(commit);
    }
    extract_pkl_files(&git_dir, &commit, &tree)
        .map_err(|err| format!("failed to extract {what} (commit {commit}): {err}"))?;
    let meta = serde_json::json!({
        "url": url,
        "ref": module.rev.label(),
        "commit": commit,
    });
    std::fs::write(out.join("source.json"), meta.to_string())
        .map_err(|e| format!("failed to write to {}: {e}", out.display()))?;
    // Modules fetched with the user's credentials stay theirs, as the
    // private staging directory kept them.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("failed to restrict {}: {e}", out.display()))?;
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
    }
    let renamed = std::fs::rename(&out, &dest);
    // Git makes its objects read-only, which Windows will not delete as is.
    remove_dir_forced(staging.path()).ok();
    match renamed {
        Ok(()) => Ok(commit),
        // Another hk finished first; its copy is the same commit.
        Err(_) if dest.join("tree").is_dir() => Ok(commit),
        Err(err) => Err(format!(
            "failed to move the fetched copy of {what} to {}: {err}",
            dest.display()
        )),
    }
}

/// Create an empty bare repository at `git_dir` with the object format
/// `format`, fetch the module's ref into it, and return its commit SHA.
fn init_and_fetch(
    git_dir: &Path,
    url: &str,
    module: &GitModule,
    format: &str,
) -> Result<String, String> {
    // GIT_DEFAULT_HASH overrides the user's own default
    // (`init.defaultObjectFormat`), and git before 2.29, which knows no
    // other format and rejects `--object-format`, ignores it.
    let mut init = git_command(git_dir);
    init.env("GIT_DEFAULT_HASH", format)
        .args(["init", "--bare", "--quiet", "--template="]);
    run(init).map_err(|err| {
        format!(
            "failed to fetch {}: `git init` failed: {err}",
            module.display_repo()
        )
    })?;
    if !console::user_attended_stderr() {
        use_batch_ssh(git_dir);
    }
    fetch_rev(git_dir, url, module)
}

/// Unattended, SSH would still ask on `/dev/tty` for a key passphrase or an
/// unknown host key and wait for an answer nobody gives. Unless the user
/// chose their own SSH command, run OpenSSH in batch mode in the scratch
/// repository, which fails instead and still uses keys and the agent.
/// Detaching git from the terminal would do the same, but would also take
/// it out of hk's process group, which a cancelled run is stopped by.
fn use_batch_ssh(git_dir: &Path) {
    if std::env::var_os("GIT_SSH_COMMAND").is_some() || std::env::var_os("GIT_SSH").is_some() {
        return;
    }
    let configured = git_strs(git_dir, &["config", "--get", "core.sshCommand"])
        .is_ok_and(|cmd| !cmd.trim().is_empty());
    if configured {
        return;
    }
    if let Err(err) = git_strs(
        git_dir,
        &["config", "core.sshCommand", "ssh -o BatchMode=yes"],
    ) {
        debug!("could not set batch-mode SSH for the fetch: {err}");
    }
}

/// Whether git refused a fetch because the remote uses the other object
/// format: protocol v2 reports mismatched algorithms, protocol v0 that the
/// server does not support the repository's object format. git runs with
/// `LC_ALL=C`, so the messages are untranslated.
fn is_object_format_mismatch(err: &str) -> bool {
    err.contains("mismatched algorithms")
        || err.contains("does not support this repository's object format")
}

/// Fetch the module's ref into `git_dir` and return its commit SHA.
fn fetch_rev(git_dir: &Path, url: &str, module: &GitModule) -> Result<String, String> {
    let what = module.display_repo();
    let fetch_args = |refspecs: &[&str], shallow: bool| {
        let mut args = vec![
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-recurse-submodules",
            // No `--no-write-fetch-head`: git before 2.29 rejects it, and
            // FETCH_HEAD lands in the scratch repository, which is deleted.
        ];
        if shallow {
            args.push("--depth=1");
        }
        args.push("--");
        args.push(url);
        args.extend_from_slice(refspecs);
        args.iter().map(|s| s.to_string()).collect::<Vec<_>>()
    };
    let failed = |err: String| {
        format!(
            "failed to fetch {what} from {url}:\n{err}\nCheck that the repository exists, that you can reach it (try `git ls-remote {url}`), and that git has credentials for it: an SSH key with a `url.<base>.insteadOf` rule, or a credential helper"
        )
    };
    match &module.rev {
        Rev::Tag(name) | Rev::Branch(name) => {
            let tag = name;
            let is_branch = matches!(module.rev, Rev::Branch(_));
            let kind = if is_branch { "branch" } else { "tag" };
            let namespace = if is_branch { "heads" } else { "tags" };
            let refspec = format!("+refs/{namespace}/{tag}:refs/hk/fetched");
            let mut fetched = git_strs(git_dir, &fetch_args(&[&refspec], true));
            // A server or mirror that refuses shallow fetches may still
            // serve the whole history.
            if let Err(err) = &fetched
                && !err.contains("couldn't find remote ref")
                && !is_object_format_mismatch(err)
            {
                debug!("shallow fetch of {what} failed, fetching full history: {err}");
                fetched = git_strs(git_dir, &fetch_args(&[&refspec], false));
            }
            if let Err(err) = fetched {
                if err.contains("couldn't find remote ref") {
                    let hint = if !is_branch
                        && tag.len() >= 7
                        && tag.chars().all(|c| c.is_ascii_hexdigit())
                    {
                        " A commit must be named by its full SHA."
                    } else {
                        ""
                    };
                    return Err(format!(
                        "{url} has no {kind} `{tag}` (from {what}). hk accepts a tag, a full commit SHA, or a branch written `~{tag}`.{hint}"
                    ));
                }
                return Err(failed(err));
            }
            git_strs(
                git_dir,
                &[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    "refs/hk/fetched^{commit}",
                ],
            )
            .map(|out| out.trim().to_string())
            .map_err(|_| format!("{kind} `{tag}` in {url} does not point to a commit"))
        }
        Rev::Commit(sha) => {
            // Servers on protocol v2 serve any reachable commit by SHA. An
            // older or stricter server only serves its refs, so fall back
            // to fetching all branches and tags and looking for the commit.
            let shallow = git_strs(git_dir, &fetch_args(&[sha], true));
            if shallow.is_err() {
                git_strs(
                    git_dir,
                    &fetch_args(
                        &[
                            "+refs/heads/*:refs/hk/heads/*",
                            "+refs/tags/*:refs/hk/tags/*",
                        ],
                        false,
                    ),
                )
                .map_err(failed)?;
            }
            let object = format!("{sha}^{{commit}}");
            match git_strs(git_dir, &["rev-parse", "--verify", "--quiet", &object]) {
                Ok(out) => Ok(out.trim().to_string()),
                Err(_) => Err(format!(
                    "{url} has no commit {sha} reachable from its branches or tags (from {what})"
                )),
            }
        }
    }
}

/// Write every regular `.pkl` file of `commit` under `dest`, read from the
/// object database. Symlinks, submodules and other files are left out.
fn extract_pkl_files(git_dir: &Path, commit: &str, dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let listing = git_strs(git_dir, &["ls-tree", "-r", "-z", "--full-tree", commit])?;
    let mut files: Vec<(String, String)> = Vec::new();
    for entry in listing.split('\0').filter(|e| !e.is_empty()) {
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        let mut meta = meta.split(' ');
        let (Some(mode), Some(kind), Some(oid)) = (meta.next(), meta.next(), meta.next()) else {
            continue;
        };
        let regular = matches!(mode, "100644" | "100755") && kind == "blob";
        if regular && path.ends_with(".pkl") && path.split('/').all(valid_segment) {
            files.push((oid.to_string(), path.to_string()));
        }
    }
    if files.is_empty() {
        return Ok(());
    }

    let mut child = git_command(git_dir)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("failed to run git: {e}"))?;
    let mut stdin = child.stdin.take().expect("piped stdin");
    let oids: String = files.iter().map(|(oid, _)| format!("{oid}\n")).collect();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(oids.as_bytes());
    });
    let mut stdout = std::io::BufReader::new(child.stdout.take().expect("piped stdout"));
    let result = (|| {
        for (oid, path) in &files {
            let mut header = String::new();
            if stdout.read_line(&mut header).map_err(|e| e.to_string())? == 0 {
                return Err(format!("git cat-file stopped before {path}"));
            }
            let size: usize = match header.trim_end().split(' ').collect::<Vec<_>>()[..] {
                [got, "blob", size] if got == oid => size
                    .parse()
                    .map_err(|_| format!("unexpected git cat-file output: {header}"))?,
                _ => {
                    return Err(format!(
                        "unexpected git cat-file output for {path}: {header}"
                    ));
                }
            };
            // The contents, then a newline.
            let mut contents = vec![0; size + 1];
            stdout
                .read_exact(&mut contents)
                .map_err(|e| format!("reading {path}: {e}"))?;
            contents.pop();
            // A name this platform cannot store (a reserved name on
            // Windows, say) is left out and reported as missing if imported.
            if !storable_path(path) {
                debug!("skipping {path} from git: not a valid file name here");
                continue;
            }
            let mut target = dest.to_path_buf();
            target.extend(path.split('/'));
            // A name the filesystem refuses (longer than it allows, say) is
            // left out like one this platform cannot store. Nothing was
            // written, so nothing partial is left behind.
            let unstorable = |e: &std::io::Error| e.kind() == std::io::ErrorKind::InvalidFilename;
            if let Some(parent) = target.parent()
                && let Err(e) = std::fs::create_dir_all(parent)
            {
                if unstorable(&e) {
                    debug!("skipping {path} from git: {e}");
                    continue;
                }
                return Err(format!("{}: {e}", parent.display()));
            }
            // Every path in a tree is distinct, so a file that already exists
            // is another path the filesystem folds onto this one (`A.pkl` and
            // `a.pkl` where case is ignored). Refuse it rather than serve one
            // module for both. Any other failure, such as a full disk, fails
            // the fetch, so a partial copy is never cached.
            let mut file = match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&target)
            {
                Ok(file) => file,
                Err(e) if unstorable(&e) => {
                    debug!("skipping {path} from git: {e}");
                    continue;
                }
                Err(e) => {
                    return Err(match e.kind() {
                        std::io::ErrorKind::AlreadyExists => format!(
                            "{path} names the same file as another path in the repository on this filesystem (paths that differ only in letter case?)"
                        ),
                        _ => format!("{}: {e}", target.display()),
                    });
                }
            };
            file.write_all(&contents)
                .map_err(|e| format!("{}: {e}", target.display()))?;
        }
        Ok(())
    })();
    drop(stdout);
    let _ = writer.join();
    let _ = child.wait();
    result
}

/// Whether every segment of `path` is a file name this platform can store.
/// Windows refuses some characters, trailing dots and spaces, and device
/// names such as `CON` and `nul.pkl`.
fn storable_path(path: &str) -> bool {
    if !cfg!(windows) {
        return true;
    }
    path.split('/').all(|segment| {
        let stem = segment.split('.').next().unwrap_or_default();
        let reserved = matches!(
            stem.to_ascii_uppercase().as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || (stem.len() == 4
            && ["COM", "LPT"]
                .iter()
                .any(|p| stem.to_ascii_uppercase().starts_with(p))
            && stem[3..].chars().all(|c| c.is_ascii_digit() && c != '0'));
        !reserved
            && !segment.ends_with(['.', ' '])
            && !segment
                .chars()
                .any(|c| "<>:\"|?*".contains(c) || (c as u32) < 32)
    })
}

/// Remove `path` and everything in it. Windows will not delete a read-only
/// file, and git makes its objects read-only, so clear that and retry.
fn remove_dir_forced(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            fn make_writable(path: &Path) {
                if let Ok(meta) = std::fs::symlink_metadata(path) {
                    let mut perms = meta.permissions();
                    #[allow(clippy::permissions_set_readonly_false)]
                    perms.set_readonly(false);
                    let _ = std::fs::set_permissions(path, perms);
                    if meta.is_dir()
                        && let Ok(entries) = std::fs::read_dir(path)
                    {
                        for entry in entries.flatten() {
                            make_writable(&entry.path());
                        }
                    }
                }
            }
            make_writable(path);
            std::fs::remove_dir_all(path)
        }
        result => result,
    }
}

/// `git` for the scratch repository `git_dir`, with the variables that tie
/// git to the caller's repository removed, so a fetch from inside a git hook
/// cannot touch the project, and with hooks read from a directory that does
/// not exist inside hk's own private staging directory, so none run.
fn git_command(git_dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if crate::step::git_env::is_local_git_env(&name) {
            cmd.env_remove(name);
        }
    }
    // hk recognizes some failures by git's messages, which are translated.
    cmd.env("LC_ALL", "C");
    // With nobody at a terminal (CI, an agent, the MCP server), a password
    // prompt would hang the run; fail instead. Credential helpers and an SSH
    // agent still apply. SSH's own prompts are handled in `init_and_fetch`.
    if !console::user_attended_stderr() {
        cmd.env("GIT_TERMINAL_PROMPT", "0");
    }
    let no_hooks = git_dir.join("no-hooks");
    cmd.arg("-c")
        .arg(format!("core.hooksPath={}", no_hooks.display()));
    cmd.arg("--git-dir").arg(git_dir);
    cmd.stdin(Stdio::null());
    cmd
}

fn git_strs<S: AsRef<str>>(git_dir: &Path, args: &[S]) -> Result<String, String> {
    let mut cmd = git_command(git_dir);
    cmd.args(args.iter().map(AsRef::as_ref));
    run(cmd)
}

fn run(mut cmd: Command) -> Result<String, String> {
    let output = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("failed to run git: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        // An `insteadOf` rule can put a token in the URL git reports.
        let stderr =
            crate::config::redact_url_credentials(String::from_utf8_lossy(&output.stderr).trim());
        Err(if stderr.is_empty() {
            format!("git exited with {}", output.status)
        } else {
            stderr
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_host_repository_ref_and_path() {
        let module = GitModule::parse("github.com/acme/hk-config@v1.2.0/shared/hk.pkl").unwrap();
        assert_eq!(module.repo, "github.com/acme/hk-config");
        assert_eq!(module.rev, Rev::Tag("v1.2.0".into()));
        assert_eq!(module.path, vec!["shared", "hk.pkl"]);
        assert_eq!(module.remote_url(), "https://github.com/acme/hk-config");

        let nested = GitModule::parse("gitlab.example.com/group/sub/project@v1/hk.pkl").unwrap();
        assert_eq!(nested.repo, "gitlab.example.com/group/sub/project");

        // A repository directly under the host.
        let root = GitModule::parse("git.example.com/config@v1/hk.pkl").unwrap();
        assert_eq!(root.repo, "git.example.com/config");
        assert_eq!(root.remote_url(), "https://git.example.com/config");
    }

    #[test]
    fn a_tilde_marks_a_branch() {
        let module = GitModule::parse("h.example/o/r@~main/hk.pkl").unwrap();
        assert_eq!(module.rev, Rev::Branch("main".into()));
        assert_eq!(module.display_repo(), "h.example/o/r@~main");
        // A branch and a tag of the same name are cached apart.
        let tag = GitModule::parse("h.example/o/r@main/hk.pkl").unwrap();
        assert_eq!(tag.rev, Rev::Tag("main".into()));
        assert_ne!(module.cache_dir(), tag.cache_dir());
        // `%7E` is the same `~`.
        let encoded = GitModule::parse("h.example/o/r@%7Emain/hk.pkl").unwrap();
        assert_eq!(encoded.rev, module.rev);
        for bad in ["~", "~~main", "~a b", "~.x", "~a..b"] {
            assert!(
                GitModule::parse(&format!("h.example/o/r@{bad}/hk.pkl")).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn a_branch_may_be_named_like_a_sha() {
        let name = "0123456789abcdef0123456789abcdef01234567";
        let module = GitModule::parse(&format!("h.example/o/r@~{name}/hk.pkl")).unwrap();
        assert_eq!(module.rev, Rev::Branch(name.into()));
    }

    #[test]
    fn an_older_fetch_does_not_replace_a_newer_head() {
        let dir = tempfile::tempdir().unwrap();
        for commit in ["aaa", "bbb"] {
            std::fs::create_dir_all(dir.path().join(commit).join("tree")).unwrap();
        }
        write_head(dir.path(), "bbb", 200).unwrap();
        // Began earlier, finished later, saw the older commit.
        write_head(dir.path(), "aaa", 100).unwrap();
        assert_eq!(read_head(dir.path()).unwrap().0, "bbb");
        write_head(dir.path(), "aaa", 300).unwrap();
        assert_eq!(read_head(dir.path()).unwrap().0, "aaa");
    }

    #[test]
    fn every_evaluation_sees_the_branches_it_read() {
        let first = branch_reads_mark();
        record_branch_read("h.example/o/shared@~main".into(), "aaa".into());
        let second = branch_reads_mark();
        // A later evaluation reads the same branch again.
        record_branch_read("h.example/o/shared@~main".into(), "aaa".into());
        assert_eq!(branches_read_since(second).len(), 1);
        assert!(branches_read_since(first).contains_key("h.example/o/shared@~main"));
    }

    #[test]
    fn a_branch_id_round_trips_through_settle_branch_parsing() {
        // A branch name may contain `@`; the repository cannot.
        let module = GitModule::parse("h.example/o/r@~team@v2/hk.pkl").unwrap();
        assert_eq!(module.rev, Rev::Branch("team@v2".into()));
        let id = format!("{}@{}", module.repo, module.rev.label());
        let (repo, rev) = id.split_once('@').unwrap();
        assert_eq!(repo, module.repo);
        assert_eq!(parse_rev(rev).unwrap(), module.rev);
    }

    #[test]
    fn full_shas_are_commits_and_everything_else_is_a_tag() {
        let sha = "0123456789ABCDEF0123456789abcdef01234567";
        let module = GitModule::parse(&format!("h.example/o/r@{sha}/a.pkl")).unwrap();
        assert_eq!(module.rev, Rev::Commit(sha.to_ascii_lowercase()));
        let short = GitModule::parse("h.example/o/r@0123456/a.pkl").unwrap();
        assert_eq!(short.rev, Rev::Tag("0123456".into()));
        // Percent-encoded as Pkl spells URIs.
        let encoded = GitModule::parse("h.example/o/r@v1%2B1/a%20b.pkl").unwrap();
        assert_eq!(encoded.rev, Rev::Tag("v1+1".into()));
        assert_eq!(encoded.path, vec!["a b.pkl"]);
    }

    #[test]
    fn rejects_malformed_uris_and_escapes() {
        for rest in [
            "github.com/acme/hk-config/hk.pkl",
            "github.com@v1/hk.pkl",
            "github.com/acme@v1/hk.pkl/../../../x.pkl",
            "github.com/acme/r@v1/../x.pkl",
            "github.com/acme/r@v1/./x.pkl",
            "github.com/acme/r@v1//x.pkl",
            "github.com/acme/r@v1/a%2F..%2F..%2Fx.pkl",
            "github.com/acme/r@v1/a%5Cb.pkl",
            "github.com/acme/r@v1/C:x.pkl",
            "github.com/acme/r@v1",
            "github.com/acme/r@/x.pkl",
            "github.com/acme/@v1/x.pkl",
            "user@github.com/acme/r@v1/x.pkl",
            "github.com/acme/r@v1..2/x.pkl",
            "github.com/acme/r@-v1/x.pkl",
            "github.com/acme/r@v1.lock/x.pkl",
            "github.com/acme/r@v~1/x.pkl",
        ] {
            assert!(GitModule::parse(rest).is_err(), "{rest} should be rejected");
        }
    }

    #[test]
    fn cache_dirs_differ_by_repository_and_ref() {
        let a = GitModule::parse("h.example/o/r@v1/a.pkl").unwrap();
        let b = GitModule::parse("h.example/o/r@v1/b/c.pkl").unwrap();
        let c = GitModule::parse("h.example/o/r@v2/a.pkl").unwrap();
        let d = GitModule::parse("h.example/o2/r@v1/a.pkl").unwrap();
        assert_eq!(a.cache_dir(), b.cache_dir());
        assert_ne!(a.cache_dir(), c.cache_dir());
        assert_ne!(a.cache_dir(), d.cache_dir());
    }
}
