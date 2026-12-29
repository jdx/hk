use indexmap::IndexMap;
use indexmap::IndexSet;
use once_cell::sync::OnceCell;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use crate::pkl_modules::EMBEDDED_PKL_PACKAGE;
use crate::{Result, cache::CacheManagerBuilder, env, hash, hook::Hook, version};
use jdx_err::{WrapErr, bail, err};

pub const V2_MIGRATION_URL: &str = "https://hk.jdx.dev/migration-v2";

impl Config {
    /// Return the resolved config for this hk invocation.
    ///
    /// An hk process handles a single command in a single project, so config
    /// resolution only needs to happen once. Callers receive a clone so their
    /// mutations cannot affect later callers.
    pub fn get() -> Result<Self> {
        static RESOLVED_CONFIG: OnceCell<Config> = OnceCell::new();
        Ok(RESOLVED_CONFIG.get_or_try_init(Self::load)?.clone())
    }

    #[tracing::instrument(level = "info", name = "config.load")]
    fn load() -> Result<Self> {
        if let Some(backend) = std::env::var_os("HK_PKL_BACKEND")
            && backend != "pklr"
        {
            bail!(
                "HK_PKL_BACKEND no longer selects an evaluator in hk v2; remove it or set it to `pklr`. The built-in pklr evaluator is always used.\n\nSee {V2_MIGRATION_URL}"
            );
        }
        let mut config = Self::load_project_config()?;
        config.load_subprojects()?;
        config.materialize_default_hooks()?;
        config.apply_hkrc()?;
        config.apply_subproject_skip_steps();
        config.validate()?;
        Ok(config)
    }

    /// Also returns every environment variable the evaluation read, with the
    /// value it saw.
    #[tracing::instrument(level = "info", name = "config.read", skip_all, fields(path = %path.display()))]
    fn read(path: &Path, apply_env: bool) -> Result<(Self, EvalReads)> {
        let ext = path.extension().unwrap_or_default().to_str().unwrap();
        let (mut config, reads): (Config, _) = match ext {
            "pkl" => eval_pklr(path)?,
            "toml" | "yaml" | "yml" | "json" => bail!(
                "{} configuration was removed in hk v2; convert {} to hk.pkl and amend Config.pkl\n\nSee {}",
                ext.to_uppercase(),
                path.display(),
                V2_MIGRATION_URL
            ),
            _ => bail!(
                "Unsupported config extension: {ext}; hk v2 requires a Pkl config\n\nSee {V2_MIGRATION_URL}"
            ),
        };
        config.init(path, apply_env)?;
        Ok((config, reads))
    }

    /// Analyze pkl imports to get all transitive dependencies.
    /// Returns local file paths that the config depends on and whether the
    /// module graph contains imports whose bytes hk cannot hash.
    fn analyze_imports(path: &Path) -> Result<ImportAnalysis> {
        let mut local_paths: IndexSet<PathBuf> = run_pklr_blocking(|| pklr::analyze_imports(path))
            .map(|v| v.into_iter().collect())
            .map_err(|e| pklr_error_report(&e))?;
        // Glob imports expand to whatever matched at analysis time, so the
        // patterns themselves have to be recorded to notice later additions.
        let glob_imports = Self::collect_glob_imports(path, &local_paths);
        let glob_matches = Self::expand_glob_imports(&glob_imports);
        // pklr only expands globs written as import declarations, so add the
        // matches here to cover the expression form too.
        local_paths.extend(glob_matches.iter().cloned());
        let has_untracked_imports = Self::has_untracked_imports_in_pkl_sources(path, &local_paths)?;
        let sources_digest = Self::sources_digest(path, &local_paths);

        Ok(ImportAnalysis {
            local_paths,
            has_untracked_imports,
            glob_imports,
            glob_matches,
            sources_digest,
            env_names: BTreeSet::new(),
            git_branches: BTreeSet::new(),
            read_files: BTreeSet::new(),
            read_globs: BTreeSet::new(),
        })
    }

    /// Digest the contents of every source in the module graph.
    ///
    /// The imports cache is keyed on the root config file alone, so without
    /// this an imported module could change its own imports — gaining a glob
    /// pattern, or importing a new file — and the recorded module graph would
    /// keep describing the config as it used to be.
    fn sources_digest(path: &Path, local_paths: &IndexSet<PathBuf>) -> String {
        let mut entries: Vec<String> = std::iter::once(path)
            .chain(local_paths.iter().map(PathBuf::as_path))
            .map(|path| match std::fs::read(path) {
                Ok(contents) => format!("{}:{}", path.display(), hash::hash_to_str(&contents)),
                Err(_) => format!("{}:<missing>", path.display()),
            })
            .collect();
        entries.sort();
        entries.dedup();
        hash::hash_to_str(&entries)
    }

    /// Walk the module graph rooted at `path` and collect every local glob
    /// import, as a (directory the pattern resolves against, pattern) pair.
    ///
    /// `known_paths` seeds the walk with what pklr already resolved; the walk
    /// still follows imports itself so globs reached only through an
    /// expression-form glob import are found too.
    fn collect_glob_imports(path: &Path, known_paths: &IndexSet<PathBuf>) -> Vec<GlobImport> {
        let mut globs: IndexSet<GlobImport> = IndexSet::new();
        let mut visited: IndexSet<PathBuf> = IndexSet::new();
        let mut queue: Vec<PathBuf> = std::iter::once(path.to_path_buf())
            .chain(known_paths.iter().cloned())
            .collect();

        while let Some(path) = queue.pop() {
            let key = path.canonicalize().unwrap_or_else(|_| path.clone());
            if !visited.insert(key) {
                continue;
            }
            let Some(uris) = Self::collect_import_uris(&path) else {
                continue;
            };
            let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
            for ImportUri { uri, glob } in uris {
                if uri.contains("://") {
                    continue;
                }
                // Every `import*` is a glob, even one without a wildcard: an
                // optional `import* "extra.pkl"` matches nothing until that file
                // is created, and pklr leaves a missing file out of its imports.
                if glob {
                    let glob = GlobImport {
                        base: base.clone(),
                        pattern: uri,
                    };
                    queue.extend(glob.expand());
                    globs.insert(glob);
                } else {
                    let import_path = base.join(&uri);
                    if import_path.is_file() {
                        queue.push(import_path);
                    }
                }
            }
        }

        globs.into_iter().collect()
    }

    /// Read a pkl file and return the URIs of its `amends`/`import`/`import*`
    /// clauses, or `None` if it cannot be read or lexed. A file hk cannot lex
    /// is left to the evaluator to report; for cache freshness it is skipped.
    fn collect_import_uris(path: &Path) -> Option<Vec<ImportUri>> {
        use pklr::lexer::TokenKind;

        let source = std::fs::read_to_string(path).ok()?;
        let tokens = pklr::lexer::lex_named(&source, &path.display().to_string()).ok()?;
        let mut uris = Vec::new();
        let mut i = 0;
        while i < tokens.len() {
            if !matches!(
                tokens[i].kind,
                TokenKind::KwAmends | TokenKind::KwImport | TokenKind::KwImportStar
            ) {
                i += 1;
                continue;
            }
            let glob = matches!(tokens[i].kind, TokenKind::KwImportStar);
            // Both `import* "glob"` and the expression form `import*("glob")`.
            let mut j = i + 1;
            if matches!(tokens.get(j).map(|t| &t.kind), Some(TokenKind::LParen)) {
                j += 1;
            }
            if let Some(TokenKind::StringLit(uri)) = tokens.get(j).map(|t| &t.kind) {
                uris.push(ImportUri {
                    uri: uri.clone(),
                    glob,
                });
            }
            i = j + 1;
        }
        Some(uris)
    }

    /// Expand every glob import against the filesystem, sorted and deduplicated
    /// so the result can be compared against a previously recorded expansion.
    fn expand_glob_imports(globs: &[GlobImport]) -> Vec<PathBuf> {
        let mut matches: Vec<PathBuf> = globs.iter().flat_map(GlobImport::expand).collect();
        matches.sort();
        matches.dedup();
        matches
    }

    fn has_untracked_imports_in_pkl_sources(
        path: &Path,
        local_paths: &IndexSet<PathBuf>,
    ) -> Result<bool> {
        let mut paths = IndexSet::new();
        paths.insert(path.to_path_buf());
        paths.extend(local_paths.iter().cloned());
        for path in paths {
            let source = std::fs::read_to_string(&path)
                .wrap_err_with(|| format!("failed to read pkl imports from {}", path.display()))?;
            if Self::source_may_reference_untracked_import(&source) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a pkl source may pull in a module hk cannot hash: a remote URI
    /// reached through `amends`, `extends`, `import`, or `import*`.
    ///
    /// `import` and `import*` are expressions as well as module declarations, so
    /// the keyword can appear anywhere rather than only at the start of a line,
    /// and its URI can sit on a later line. Each keyword is therefore matched to
    /// the string literal that follows it across the whole source. This is a
    /// conservative scan: a false positive only costs cache sharing.
    fn source_may_reference_untracked_import(source: &str) -> bool {
        let source = source
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        ["amends", "extends", "import"]
            .iter()
            .any(|keyword| Self::references_untracked_module(&source, keyword))
    }

    /// Skip whitespace and pkl comments, which may sit between a module keyword
    /// and its URI: `import(/* why */ "https://…")`.
    fn skip_pkl_trivia(source: &str) -> &str {
        let mut rest = source.trim_start();
        loop {
            rest = if let Some(after) = rest.strip_prefix("//") {
                match after.find('\n') {
                    Some(end) => &after[end + 1..],
                    None => "",
                }
            } else if let Some(after) = rest.strip_prefix("/*") {
                match after.find("*/") {
                    Some(end) => &after[end + 2..],
                    None => "",
                }
            } else {
                return rest;
            }
            .trim_start();
        }
    }

    fn references_untracked_module(source: &str, keyword: &str) -> bool {
        source.match_indices(keyword).any(|(start, _)| {
            let follows_identifier = source[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
            if follows_identifier {
                return false;
            }
            // `import*` as well as `import`, then the URI: either written
            // directly, or as the argument of the expression form. Whitespace
            // and comments here span newlines, so a wrapped or annotated
            // expression still matches.
            let rest = source[start + keyword.len()..].trim_start_matches('*');
            let rest = Self::skip_pkl_trivia(rest);
            let rest = Self::skip_pkl_trivia(rest.strip_prefix('(').unwrap_or(rest));
            // Plain, custom-delimited (`#"..."#`), or multiline (`"""`) string
            // literal. Apple Pkl rejects a multiline URI, but pklr parses one,
            // so treat it as a module reference rather than miss it.
            let Some(uri) = rest.trim_start_matches('#').strip_prefix('"') else {
                return false;
            };
            let uri = uri.trim_start_matches('"').trim_start();
            ["http://", "https://", "package://"]
                .iter()
                .any(|scheme| uri.starts_with(scheme))
        })
    }

    fn init(&mut self, path: &Path, apply_env: bool) -> Result<()> {
        self.path = path.to_path_buf();
        if let Some(min_hk_version) = &self.min_hk_version {
            version::version_cmp_or_bail(min_hk_version)?;
        }
        for (name, hook) in self.hooks.iter_mut() {
            hook.init(name)?;
        }
        // Subproject configs keep their env scoped to their own steps, so only
        // the root config exports env vars to the hk process itself.
        if apply_env {
            for (key, value) in self.env.iter() {
                unsafe { std::env::set_var(key, value) };
            }
        }
        // No imperative settings mutation; values are consumed during Settings build
        Ok(())
    }

    #[tracing::instrument(level = "info", name = "config.load_project")]
    fn load_project_config() -> Result<Self> {
        let paths = Self::project_config_search_paths();
        if let Some(path) = Self::find_project_config(&paths) {
            let mut config = Self::load_config_cached(path)?;
            config.apply_implicit_root_dir()?;
            config.project_config_loaded = true;
            config.start_dir = std::env::current_dir()?;
            return Ok(config);
        }
        if env::HK_FILE.is_none()
            && let Some(path) = Self::find_project_config(&Self::legacy_project_config_paths())
        {
            let mut config = Self::read(&path, true)?.0;
            config.project_config_loaded = true;
            return Ok(config);
        }
        debug!("No config file found, using default");
        let mut config = Config {
            // A config deleted from the worktree may come back with a stash.
            start_dir: std::env::current_dir()?,
            ..Default::default()
        };
        config.init(Path::new(&paths[0]), true)?;
        Ok(config)
    }

    /// `Git::new` always cds into the work tree root so shell-git and libgit2
    /// resolve relative paths correctly, regardless of where this config was
    /// found. That means a config discovered by walking up from a
    /// subdirectory (not merged in via a parent's `subprojects` — see
    /// `merge_subproject`, which already scopes itself independently) still
    /// has every step run from, and glob-match against, the whole repo
    /// rather than its own directory. Give every step already present in
    /// this config (before `load_subprojects` merges anything else in) a
    /// default `dir` for the offset from the work tree root to this config's
    /// own directory, the same way a subproject's steps get scoped to it.
    fn apply_implicit_root_dir(&mut self) -> Result<()> {
        self.materialize_default_hooks()?;
        let Some(subdir) = Self::implicit_root_dir(&self.path) else {
            return Ok(());
        };
        for hook in self.hooks.values_mut() {
            for step_or_group in hook.steps.values_mut() {
                match step_or_group {
                    crate::hook::StepOrGroup::Step(step) => {
                        step.dir = Some(Self::join_subdir(&subdir, step.dir.as_deref()));
                    }
                    crate::hook::StepOrGroup::Group(group) => {
                        group.dir = Some(Self::join_subdir(&subdir, group.dir.as_deref()));
                        for step in group.steps.values_mut() {
                            step.dir = Some(Self::join_subdir(&subdir, step.dir.as_deref()));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The path from the git work tree root to the directory containing
    /// `config_path`, or `None` if that config lives at the root itself (or
    /// no work tree can be found, e.g. outside of a git repo).
    fn implicit_root_dir(config_path: &Path) -> Option<String> {
        let config_dir = Self::project_root_of(config_path);
        let git_root = xx::file::find_up(&config_dir, &[".git"])?
            .parent()?
            .to_path_buf();
        let rel = config_dir.strip_prefix(&git_root).ok()?;
        if rel.as_os_str().is_empty() {
            None
        } else {
            Some(rel.to_string_lossy().into_owned())
        }
    }

    fn project_config_search_paths() -> Vec<String> {
        if let Some(hk_file) = env::HK_FILE.as_ref() {
            // If HK_FILE is explicitly set, only use that path (no fallbacks)
            vec![hk_file.clone()]
        } else {
            [
                // User-local config
                "hk.local.pkl",
                ".config/hk.local.pkl",
                // Standard config
                "hk.pkl",
                ".config/hk.pkl",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect()
        }
    }

    fn legacy_project_config_paths() -> Vec<String> {
        ["hk.toml", "hk.yaml", "hk.yml", "hk.json"]
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    fn find_project_config(paths: &[String]) -> Option<PathBuf> {
        let cwd = std::env::current_dir().ok()?;
        Self::find_project_config_from(&cwd, paths)
    }

    fn find_project_config_from(start: &Path, paths: &[String]) -> Option<PathBuf> {
        let mut cwd = start.to_path_buf();
        while cwd.parent().is_some() {
            for name in paths {
                let p = cwd.join(name);
                if p.exists() {
                    return Some(p);
                }
            }
            cwd = cwd.parent().map(PathBuf::from).unwrap_or_default();
        }
        None
    }

    /// Returns true when a project-level hk config file exists without
    /// loading or parsing it. Legacy config files count here so callers load
    /// them and report the v2 migration error instead of silently skipping.
    pub fn project_config_exists() -> bool {
        Self::find_project_config(&Self::project_config_search_paths()).is_some()
            || (env::HK_FILE.is_none()
                && Self::find_project_config(&Self::legacy_project_config_paths()).is_some())
    }

    /// Returns true when project config discovery from `start` would find a
    /// config in that directory or one of its ancestors.
    pub fn project_config_exists_from(start: &Path) -> bool {
        Self::find_project_config_from(start, &Self::project_config_search_paths()).is_some()
    }

    /// The project config hk loads when run from `start` or a directory below
    /// it, and the project root that config belongs to.
    pub fn project_config_and_root_from(start: &Path) -> Option<(PathBuf, PathBuf)> {
        let config = Self::find_project_config_from(start, &Self::project_config_search_paths())?;
        let root = Self::project_root_of(&config);
        Some((config, root))
    }

    /// `hk.local.pkl` is picked instead of the shared `hk.pkl`, not merged with
    /// it, so a local file that does not `amends` the shared file silently drops
    /// the whole shared configuration. Say so, unless the warning is hidden.
    fn warn_if_local_config_ignores_shared(path: &Path) {
        if path.file_name().is_none_or(|n| n != "hk.local.pkl") {
            return;
        }
        let Some(dir) = path.parent() else {
            return;
        };
        let mut candidates = vec![dir.join("hk.pkl"), dir.join(".config").join("hk.pkl")];
        if dir.file_name().is_some_and(|n| n == ".config")
            && let Some(parent) = dir.parent()
        {
            candidates.push(parent.join("hk.pkl"));
        }
        let shared: Vec<PathBuf> = candidates.into_iter().filter(|p| p.is_file()).collect();
        if shared.is_empty() || amends_chain_reaches(path, &shared) {
            return;
        }
        let hidden = std::env::var("HK_HIDE_WARNINGS")
            .is_ok_and(|v| v.split(',').any(|t| t.trim() == LOCAL_CONFIG_WARNING_TAG));
        if hidden {
            return;
        }
        warn!(
            "{} does not amend {}, so it replaces the shared configuration instead of extending it. \
            Add `amends \"{}\"` to keep the shared steps, or hide this warning with HK_HIDE_WARNINGS={LOCAL_CONFIG_WARNING_TAG}.",
            xx::file::display_path(path),
            xx::file::display_path(&shared[0]),
            relative_module_path(dir, &shared[0])
        );
    }

    fn load_config_cached(path: PathBuf) -> Result<Config> {
        Self::load_config_cached_with(path, true)
    }

    /// Load a config file with caching. `is_root` controls whether the config's
    /// `env` is exported to the hk process (root config only) and whether the
    /// shared `resolved-config.json` cache slot may be used — subproject configs
    /// always get a path-keyed cache file so they don't thrash the root's slot.
    fn load_config_cached_with(path: PathBuf, is_root: bool) -> Result<Config> {
        let hash_key = format!("{}.json", hash::hash_to_str(&path));
        let cache_dir = env::HK_CACHE_DIR.join("configs");

        // For pkl files, we need to track all transitive imports for cache invalidation
        let is_pkl = path.extension().is_some_and(|ext| ext == "pkl");

        let (fresh_files, has_untracked_imports, imports_cache) = if is_pkl {
            // First, get the imports (cached separately, invalidated only by the main config file)
            let imports_cache_path =
                cache_dir.join(format!("{}-imports.json", hash::hash_to_str(&path)));
            let imports_cache_mgr = CacheManagerBuilder::new(imports_cache_path)
                .with_cache_key(pkl_http_rewrite_cache_key())
                .with_fresh_files(vec![path.clone()])
                .build::<ImportAnalysis>();

            let mut import_analysis = imports_cache_mgr
                .get_or_try_init(|| Self::analyze_imports(&path))?
                .clone();
            // The imports cache is keyed on the config file alone, so an edit
            // anywhere else in the module graph — or a glob that now matches a
            // different set of files — has to be re-analyzed even though
            // hk.pkl itself is unchanged.
            if import_analysis.is_stale(&path) {
                tracing::event!(tracing::Level::INFO, "cache.imports_changed");
                import_analysis = ImportAnalysis {
                    env_names: import_analysis.env_names,
                    // Observations of the graph that changed are not a reason
                    // to fetch; the next evaluation records the new ones.
                    git_branches: BTreeSet::new(),
                    ..Self::analyze_imports(&path)?
                };
                if let Err(err) = imports_cache_mgr.write(&import_analysis) {
                    warn!("failed to write imports cache file: {err:#}");
                }
            }
            Self::warn_if_local_config_ignores_shared(&path);
            let has_untracked_imports = import_analysis.has_untracked_imports
                || Self::has_untracked_imports_in_pkl_sources(&path, &import_analysis.local_paths)?;

            // Always include the main config file. pklr's analyze_imports does
            // not include the source file in its output, so without this edits
            // to hk.pkl would not invalidate the cache.
            let mut files: IndexSet<PathBuf> = import_analysis.local_paths.clone();
            files.insert(path.clone());
            (
                files.into_iter().collect::<Vec<_>>(),
                has_untracked_imports,
                Some((imports_cache_mgr, import_analysis)),
            )
        } else {
            (vec![path.clone()], false, None)
        };

        let source_files: IndexSet<PathBuf> = fresh_files.iter().cloned().collect();

        let source_globs = imports_cache
            .as_ref()
            .map(|(_, import_analysis)| import_analysis.glob_imports.clone())
            .unwrap_or_default();

        // Key the config cache on all fresh files (imports + main config) and
        // on the env vars and files the config reads
        let config_cache_path = if has_untracked_imports || !is_root {
            cache_dir.join(hash_key)
        } else {
            cache_dir.join("resolved-config.json")
        };
        let config_cache_builder = CacheManagerBuilder::new(config_cache_path)
            .with_cache_key(pkl_http_rewrite_cache_key());
        let config_cache_builder = if has_untracked_imports {
            config_cache_builder.with_fresh_files(fresh_files)
        } else {
            config_cache_builder.with_content_fresh_files(fresh_files)
        }
        .hash_fresh_files();
        let build_config_cache_mgr =
            |env: &EnvReads, reads: &str, branches: &BTreeMap<String, String>| {
                config_cache_builder
                    .clone()
                    .with_cache_key(env_cache_key(env))
                    .with_cache_key(reads)
                    .with_cache_key(git_branches_cache_key(branches))
                    .build::<Config>()
            };
        // A followed branch is refreshed when it is first used in a run, which
        // a cached config would never do, so settle each branch the config
        // used before looking, and key the cache on the commit it is at.
        let mut git_branches: BTreeMap<String, String> = imports_cache
            .iter()
            .flat_map(|(_, import_analysis)| &import_analysis.git_branches)
            .map(|id| {
                let commit = crate::pkl_git::settle_branch(id).unwrap_or_else(|err| err);
                (id.clone(), commit)
            })
            .collect();
        // Read the way pklr reads them, and before evaluation: a root config
        // exports its `env` during `read`, overwriting what the evaluation saw.
        let mut env_values: EnvReads = imports_cache
            .iter()
            .flat_map(|(_, import_analysis)| &import_analysis.env_names)
            .map(|name| (name.clone(), std::env::var(name).ok()))
            .collect();

        // The files earlier evaluations read with `read()`, as they are now.
        let mut resources = imports_cache
            .as_ref()
            .map(|(_, import_analysis)| ResourceReads {
                files: import_analysis.read_files.clone(),
                globs: import_analysis.read_globs.clone(),
                incomplete: false,
            })
            .unwrap_or_default();
        let reads_key = resources.cache_key();

        // Load from cache if fresh; otherwise read from disk. In both cases, run init
        // to apply side-effects (env vars, settings, warnings) that are not stored in cache.
        let mut config = match build_config_cache_mgr(&env_values, &reads_key, &git_branches).get()
        {
            Some(config) => config,
            None => {
                let branch_mark = crate::pkl_git::branch_reads_mark();
                let (config, reads) = Self::read(&path, is_root).map_err(|err| {
                    // A syntax error already names its own file, line and column.
                    if err.downcast_ref::<PklSyntaxError>().is_some() {
                        err
                    } else {
                        err.wrap_err(format!("Failed to read config file: {}", path.display()))
                    }
                })?;
                // Keyed on every variable the evaluation read, so a later lookup
                // hits only while all of them keep these values.
                env_values.extend(reads.env);
                // The key holds the state from before evaluation, so that a
                // file edited meanwhile is a miss. Something first read just
                // now has no such state: remember it, and cache next time.
                let new_reads = resources.extend(reads.resources);
                git_branches = crate::pkl_git::branches_read_since(branch_mark);
                // Nothing would notice a change to an input that is not listed.
                // Something that changed during evaluation must not be stored
                // under its earlier state, which it may return to.
                if !new_reads
                    && !resources.incomplete
                    && !resources.has_special_file()
                    && resources.cache_key() == reads_key
                    && let Err(err) = build_config_cache_mgr(&env_values, &reads_key, &git_branches)
                        .write(&config)
                {
                    warn!("failed to write config cache file: {err:#}");
                }
                if let Some((imports_cache_mgr, mut import_analysis)) = imports_cache
                    && (env_values.len() > import_analysis.env_names.len()
                        || resources.files != import_analysis.read_files
                        || resources.globs != import_analysis.read_globs
                        || git_branches.keys().ne(import_analysis.git_branches.iter()))
                {
                    import_analysis.read_files = resources.files;
                    import_analysis.read_globs = resources.globs;
                    import_analysis.env_names = env_values.into_keys().collect();
                    import_analysis.git_branches = git_branches.into_keys().collect();
                    if let Err(err) = imports_cache_mgr.write(&import_analysis) {
                        warn!("failed to write imports cache file: {err:#}");
                    }
                }
                config
            }
        };
        config.init(&path, is_root)?;
        config.source_files = source_files;
        config.source_globs = source_globs;
        Ok(config)
    }

    /// The config files that discovery picks now. Stashing brings back files
    /// deleted from the worktree, which can change the answer.
    pub fn selected_config_files(&self) -> Vec<PathBuf> {
        let paths = Self::project_config_search_paths();
        let mut selected: Vec<PathBuf> = Self::find_project_config_from(&self.start_dir, &paths)
            .into_iter()
            .collect();
        if let Some(patterns) = &self.subprojects {
            let root = Self::project_root_of(&self.path);
            if let Ok(subprojects) = Self::discover_subprojects(&root, patterns, false) {
                selected.extend(subprojects.into_iter().map(|(_, path)| path));
            }
        }
        selected
    }

    /// Every path the config's sources import a local module by. `source_files`
    /// keeps one of the paths that lead to the same file, such as through a symlink.
    pub fn import_spellings(&self) -> Vec<PathBuf> {
        self.source_files
            .iter()
            .flat_map(|source| {
                let base = source.parent().unwrap_or(Path::new("."));
                Self::collect_import_uris(source)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|import| !import.glob && !import.uri.contains("://"))
                    .flat_map(|import| match import.uri.strip_prefix("...") {
                        Some(rest) => Self::triple_dot_candidates(source, rest),
                        None => vec![base.join(import.uri)],
                    })
            })
            .collect()
    }

    /// The paths Pkl tries for a `.../` import, nearest first, up to the one
    /// that exists. `rest` is what follows the dots.
    fn triple_dot_candidates(source: &Path, rest: &str) -> Vec<PathBuf> {
        // Pkl searches from where the module is, not from a symlink to it.
        let resolved = source.canonicalize();
        let source = resolved.as_deref().unwrap_or(source);
        // A bare `...` looks for the module's own name.
        let rest = rest.strip_prefix('/').map(Path::new);
        let Some(rest) = rest.or_else(|| source.file_name().map(Path::new)) else {
            return vec![];
        };
        let mut candidates = vec![];
        for dir in source.ancestors().skip(2) {
            let candidate = dir.join(rest);
            let found = candidate != source && candidate.exists();
            candidates.push(candidate);
            if found {
                break;
            }
        }
        candidates
    }

    /// What the config's `import*` patterns match on disk now.
    pub fn glob_source_files(&self) -> Vec<PathBuf> {
        Self::expand_glob_imports(&self.source_globs)
    }

    fn apply_hkrc(&mut self) -> Result<()> {
        let project_path = Self::project_root_of(&self.path).join(".hkrc.pkl");
        if project_path.exists() {
            bail!(
                ".hkrc.pkl was removed in hk v2; rename it to hk.local.pkl for project overrides\n\nSee {V2_MIGRATION_URL}"
            );
        }
        let home_path = env::HOME_DIR.join(".hkrc.pkl");
        if home_path.exists() {
            bail!(
                "~/.hkrc.pkl was removed in hk v2; move it to {}/config.pkl\n\nSee {}",
                env::HK_CONFIG_DIR.display(),
                V2_MIGRATION_URL
            );
        }

        let xdg_path = env::HK_CONFIG_DIR.join("config.pkl");
        let hkrc_path = xdg_path.exists().then_some(xdg_path);

        if let Some(path) = hkrc_path {
            // Parse pkl output as raw JSON for format detection
            let json_value: serde_json::Value = run_pklr(&path)?;

            if json_value.get("environment").is_some() || json_value.get("defaults").is_some() {
                bail!(
                    "UserConfig.pkl was removed in hk v2; amend Config.pkl, rename `environment` to `env`, and move settings from `defaults` to the top level (for example `jobs`, `skip_steps`, `skip_hooks`, and `profiles`)\n\nSee {V2_MIGRATION_URL}"
                );
            }
            let mut hkrc_config: Config = serde_json::from_value(json_value)
                .map_err(|e| handle_pklr_deserialize_error(&e.to_string(), &path))?;
            // The project config has already exported its environment. Do not
            // overwrite it before the project-wins merge below.
            hkrc_config.init(&path, false)?;
            hkrc_config.materialize_default_hooks()?;
            self.merge_from_hkrc(hkrc_config)?;
        }
        Ok(())
    }

    /// Merge Config-format user settings as fallbacks while preserving project values.
    fn merge_from_hkrc(&mut self, hkrc: Config) -> Result<()> {
        let project_env_keys: IndexSet<String> = self.env.keys().cloned().collect();

        // Environment: project wins. hkrc values are set only if not defined by project.
        // set_var is unsafe in Rust 2024 but required so child processes inherit these.
        for (key, value) in hkrc.env {
            if let indexmap::map::Entry::Vacant(e) = self.env.entry(key.clone()) {
                unsafe { std::env::set_var(&key, &value) };
                e.insert(value);
            }
        }

        // Scalar settings: project wins — fall back to hkrc when project has None
        self.jobs = self.jobs.or(hkrc.jobs);
        self.fail_fast = self.fail_fast.or(hkrc.fail_fast);
        self.stage = self.stage.or(hkrc.stage);
        self.display_skip_reasons = self
            .display_skip_reasons
            .take()
            .or(hkrc.display_skip_reasons);
        self.github_annotations = self.github_annotations.or(hkrc.github_annotations);
        // List settings that settings.toml marks `merge = "union"` combine the
        // project and user values instead of letting the project's replace them.
        union_lists(&mut self.hide_warnings, hkrc.hide_warnings);
        self.warnings = self.warnings.take().or(hkrc.warnings);
        // Exclude patterns are unioned, like every other exclude source.
        match (&mut self.exclude, hkrc.exclude) {
            (Some(exclude), Some(hkrc_exclude)) => exclude.union(hkrc_exclude),
            (exclude @ None, hkrc_exclude) => *exclude = hkrc_exclude,
            (Some(_), None) => {}
        }
        self.profiles = self.profiles.take().or(hkrc.profiles);
        union_lists(&mut self.skip_hooks, hkrc.skip_hooks);
        union_lists(&mut self.skip_steps, hkrc.skip_steps);
        self.default_branch = self.default_branch.take().or(hkrc.default_branch);
        self.baseline = self.baseline.take().or(hkrc.baseline);
        self.min_hk_version = self.min_hk_version.take().or(hkrc.min_hk_version);
        self.recheck_after_fix = self.recheck_after_fix.or(hkrc.recheck_after_fix);
        self.stash_backup_count = self.stash_backup_count.or(hkrc.stash_backup_count);
        self.terminal_progress = self.terminal_progress.or(hkrc.terminal_progress);
        self.walk_ignore = self.walk_ignore.or(hkrc.walk_ignore);
        self.skip_generated = self.skip_generated.or(hkrc.skip_generated);

        // Top-level steps are additive, with project definitions winning.
        for (step_name, hkrc_step) in hkrc.steps {
            self.steps.entry(step_name).or_insert(hkrc_step);
        }

        // Hooks: additive, project wins on same-named step collision
        for (hook_name, mut hkrc_hook) in hkrc.hooks {
            if let Some(project_hook) = self.hooks.get_mut(&hook_name) {
                if self.implicit_default_hooks.contains(&hook_name) {
                    // Hooks materialized from project top-level steps keep all
                    // of their execution settings. The global hook may only add
                    // environment, a missing report, and non-conflicting steps.
                    let project_hook_env_keys =
                        project_hook.env.keys().cloned().collect::<IndexSet<_>>();
                    for step_or_group in hkrc_hook.steps.values_mut() {
                        Self::retain_step_env(step_or_group, |key| {
                            !project_env_keys.contains(key) && !project_hook_env_keys.contains(key)
                        });
                    }
                    hkrc_hook
                        .env
                        .retain(|key, _| !project_env_keys.contains(key));
                    for (key, value) in hkrc_hook.env {
                        project_hook.env.entry(key).or_insert(value);
                    }
                    if project_hook.report.is_none() {
                        project_hook.report = hkrc_hook.report;
                    }
                    for (step_name, hkrc_step) in hkrc_hook.steps {
                        project_hook.steps.entry(step_name).or_insert(hkrc_step);
                    }
                    project_hook.init(&hook_name)?;
                } else if hkrc_hook.enabled {
                    for (step_name, mut hkrc_step) in hkrc_hook.steps {
                        Self::retain_step_env(&mut hkrc_step, |key| {
                            !project_env_keys.contains(key) && !project_hook.env.contains_key(key)
                        });
                        project_hook.steps.entry(step_name).or_insert(hkrc_step);
                    }
                    project_hook.init(&hook_name)?;
                }
            } else {
                for step_or_group in hkrc_hook.steps.values_mut() {
                    Self::retain_step_env(step_or_group, |key| !project_env_keys.contains(key));
                }
                hkrc_hook
                    .env
                    .retain(|key, _| !project_env_keys.contains(key));
                self.hooks.insert(hook_name, hkrc_hook);
            }
        }
        Ok(())
    }

    fn retain_step_env(
        step_or_group: &mut crate::hook::StepOrGroup,
        retain: impl Fn(&str) -> bool,
    ) {
        match step_or_group {
            crate::hook::StepOrGroup::Step(step) => {
                step.env.retain(|key, _| retain(key));
            }
            crate::hook::StepOrGroup::Group(group) => {
                for step in group.steps.values_mut() {
                    step.env.retain(|key, _| retain(key));
                }
            }
        }
    }

    /// Load configs from `subprojects` directories and merge their hooks into
    /// this config, scoped to each subdirectory. Entries may be literal
    /// directories ("subproject") or glob patterns ("packages/*").
    fn load_subprojects(&mut self) -> Result<()> {
        let Some(patterns) = self.subprojects.clone() else {
            return Ok(());
        };
        if patterns.is_empty() {
            return Ok(());
        }
        for pattern in &patterns {
            let p = Path::new(pattern);
            if p.is_absolute()
                || p.components()
                    .any(|c| matches!(c, std::path::Component::ParentDir))
            {
                bail!("subprojects entries must be relative paths without '..': {pattern}");
            }
        }
        let root = Self::project_root_of(&self.path);
        // This config can come from a subdirectory search (see
        // `apply_implicit_root_dir`). In that case its own steps already use
        // that subdirectory as the base path. But a subproject's directory is
        // relative to `root` only. Get the offset one time. Then
        // `merge_subproject` can use the work tree root as the base path, not
        // this config's own directory.
        let implicit_root = Self::implicit_root_dir(&self.path);
        for (dir, config_path) in Self::discover_subprojects(&root, &patterns, true)? {
            debug!("loading subproject config: {}", config_path.display());
            let sub = Self::load_config_cached_with(config_path.clone(), false)?;
            self.source_files.extend(sub.source_files.iter().cloned());
            self.source_globs.extend(sub.source_globs.iter().cloned());
            self.merge_subproject(&dir, implicit_root.as_deref(), sub)
                .wrap_err_with(|| {
                    format!(
                        "failed to merge subproject config: {}",
                        config_path.display()
                    )
                })?;
        }
        Ok(())
    }

    /// The project root a config file belongs to. Configs may live at the root
    /// itself (hk.pkl) or under a `.config/` directory (.config/hk.pkl), in
    /// which case the root is one level further up.
    fn project_root_of(config_path: &Path) -> PathBuf {
        let parent = config_path.parent().filter(|p| !p.as_os_str().is_empty());
        let parent = match parent {
            Some(p) => p,
            None => return PathBuf::from("."),
        };
        if parent.file_name().is_some_and(|name| name == ".config") {
            parent
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."))
        } else {
            parent.to_path_buf()
        }
    }

    /// Resolve `subprojects` entries to (relative dir, config file) pairs.
    /// Literal entries warn when missing; glob matches without a config file
    /// are silently skipped. `report` turns the warnings off for a second look.
    fn discover_subprojects(
        root: &Path,
        patterns: &[String],
        report: bool,
    ) -> Result<Vec<(String, PathBuf)>> {
        let is_glob = |p: &str| p.chars().any(|c| matches!(c, '*' | '?' | '[' | '{'));
        let mut out: IndexMap<String, PathBuf> = IndexMap::new();
        // Walk the tree once (bounded by the deepest glob) if any globs are present
        let glob_patterns = patterns.iter().filter(|p| is_glob(p)).collect::<Vec<_>>();
        let walked: Vec<String> = if glob_patterns.is_empty() {
            vec![]
        } else {
            // `**` patterns get a generous but bounded depth so a pathological
            // tree can't make discovery walk forever
            const MAX_WALK_DEPTH: usize = 32;
            let max_depth = glob_patterns
                .iter()
                .map(|p| {
                    if p.contains("**") {
                        MAX_WALK_DEPTH
                    } else {
                        p.split('/').count()
                    }
                })
                .max()
                .unwrap();
            let mut dirs = vec![];
            Self::walk_dirs(root, root, max_depth, &mut dirs);
            dirs.sort();
            dirs
        };
        for pattern in patterns {
            if is_glob(pattern) {
                let matcher = globset::GlobBuilder::new(pattern)
                    .literal_separator(true)
                    .empty_alternates(true)
                    .build()
                    .wrap_err_with(|| format!("invalid subprojects glob: {pattern}"))?
                    .compile_matcher();
                for dir in walked.iter().filter(|d| matcher.is_match(d)) {
                    if out.contains_key(dir) {
                        continue;
                    }
                    if let Some(config_path) = Self::find_subproject_config(&root.join(dir)) {
                        out.insert(dir.clone(), config_path);
                    } else {
                        debug!("subprojects: no hk config in {dir}, skipping");
                    }
                }
            } else {
                let dir = pattern.trim_end_matches('/').to_string();
                if !root.join(&dir).is_dir() {
                    if report {
                        warn!("subprojects: directory not found: {dir}");
                    }
                    continue;
                }
                if out.contains_key(&dir) {
                    continue;
                }
                match Self::find_subproject_config(&root.join(&dir)) {
                    Some(config_path) => {
                        out.insert(dir, config_path);
                    }
                    None if report => warn!("subprojects: no hk config found in {dir}"),
                    None => {}
                }
            }
        }
        Ok(out.into_iter().collect())
    }

    /// Recursively collect directories (relative, '/'-separated) up to max_depth,
    /// skipping hidden directories, node_modules, and symlinks.
    fn walk_dirs(root: &Path, dir: &Path, max_depth: usize, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || name == "node_modules" {
                continue;
            }
            let path = entry.path();
            if path.is_symlink() || !path.is_dir() {
                continue;
            }
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel = rel.to_string_lossy().replace('\\', "/");
            let depth = rel.split('/').count();
            if depth <= max_depth {
                out.push(rel);
            }
            if depth < max_depth {
                Self::walk_dirs(root, &path, max_depth, out);
            }
        }
    }

    fn find_subproject_config(dir: &Path) -> Option<PathBuf> {
        [
            "hk.local.pkl",
            ".config/hk.local.pkl",
            "hk.pkl",
            ".config/hk.pkl",
            "hk.toml",
            "hk.yaml",
            "hk.yml",
            "hk.json",
        ]
        .iter()
        .map(|name| dir.join(name))
        .find(|p| p.exists())
    }

    /// Merge a subproject config into this one.
    ///
    /// Add prefix `{subdir}:` to each step name and group name. Apply the
    /// subproject's `env` to its own steps only.
    ///
    /// Set each working directory to `root_offset` + `subdir` + the step's own
    /// directory. This also sets the base path for glob matching.
    /// `subdir` alone is correct only when it is relative to this config's own
    /// directory. When this config comes from a subdirectory search (see
    /// `apply_implicit_root_dir`), directories must be relative to the work
    /// tree root instead. In that case, add `root_offset` (this config's own
    /// implicit root) to the front of the path first.
    fn merge_subproject(
        &mut self,
        subdir: &str,
        root_offset: Option<&str>,
        mut sub: Config,
    ) -> Result<()> {
        sub.materialize_default_hooks()?;
        if sub.subprojects.as_ref().is_some_and(|s| !s.is_empty()) {
            warn!(
                "subprojects: nested `subprojects` in {} is ignored (only one level is supported)",
                sub.path.display()
            );
        }
        let dir_scope = match root_offset {
            Some(root_offset) => Self::join_subdir(root_offset, Some(subdir)),
            None => subdir.to_string(),
        };
        let sub_env = std::mem::take(&mut sub.env);
        let sub_skip_steps = sub.skip_steps.take().unwrap_or_default();
        let ignored = sub.ignored_subproject_settings();
        if !ignored.is_empty() {
            warn!(
                "subprojects: ignoring top-level {} in {}; only `steps`, `hooks`, `env` and `skip_steps` of a subproject config apply, so set these in the root config",
                ignored.join(", "),
                sub.path.display()
            );
        }
        for (hook_name, sub_hook) in std::mem::take(&mut sub.hooks) {
            if !sub_hook.enabled {
                continue;
            }
            let sub_hook_is_implicit = sub.implicit_default_hooks.contains(&hook_name);
            if !sub_hook_is_implicit
                && (sub_hook.fix.is_some()
                    || sub_hook.stash.is_some()
                    || sub_hook.stage.is_some()
                    || sub_hook.fail_on_fix
                    || sub_hook.jobs.is_some()
                    || sub_hook.hide_when_done.is_some()
                    || sub_hook.report.is_some()
                    || sub_hook.timeout.is_some())
            {
                debug!(
                    "subprojects: ignoring hook-level settings for '{hook_name}' in {}",
                    sub.path.display()
                );
            }
            if sub_hook_is_implicit && !self.hooks.contains_key(&hook_name) {
                self.implicit_default_hooks.insert(hook_name.clone());
            }
            let root_hook = self.hooks.entry(hook_name.clone()).or_insert_with(|| {
                let mut hook = Hook {
                    name: hook_name.clone(),
                    ..Default::default()
                };
                if sub_hook_is_implicit {
                    hook.fix = sub_hook.fix;
                    hook.stage = sub_hook.stage;
                    hook.stash = sub_hook.stash.clone();
                }
                hook
            });
            // Names of the subproject hook's steps and groups, for rewriting
            // `depends` references to their scoped names.
            let sibling_names = sub_hook.steps.keys().cloned().collect::<IndexSet<_>>();
            for (name, step_or_group) in sub_hook.steps {
                let scoped_name = format!("{subdir}:{name}");
                if root_hook.steps.contains_key(&scoped_name) {
                    bail!("duplicate step name '{scoped_name}' in hook '{hook_name}'");
                }
                let step_or_group = match step_or_group {
                    crate::hook::StepOrGroup::Step(mut step) => {
                        Self::scope_subproject_step(&mut step, &dir_scope, &sub_hook.env, &sub_env);
                        step.name = scoped_name.clone();
                        step.depends = step
                            .depends
                            .iter()
                            .map(|dep| {
                                if sibling_names.contains(dep) {
                                    format!("{subdir}:{dep}")
                                } else {
                                    dep.clone()
                                }
                            })
                            .collect();
                        crate::hook::StepOrGroup::Step(step)
                    }
                    crate::hook::StepOrGroup::Group(mut group) => {
                        group.name = Some(scoped_name.clone());
                        group.dir = Some(Self::join_subdir(&dir_scope, group.dir.as_deref()));
                        for step in group.steps.values_mut() {
                            Self::scope_subproject_step(step, &dir_scope, &sub_hook.env, &sub_env);
                        }
                        crate::hook::StepOrGroup::Group(group)
                    }
                };
                root_hook.steps.insert(scoped_name, step_or_group);
            }
        }
        // The subproject's `skip_steps` name its own steps, which the root
        // config knows by their scoped names. Execution matches skips against
        // step names only, and the steps inside a group keep their unscoped
        // names, so a group (or a step inside one) cannot be skipped by name.
        for name in sub_skip_steps {
            let scoped_name = format!("{subdir}:{name}");
            let mut is_step = false;
            let mut is_group = false;
            for step_or_group in self
                .hooks
                .values()
                .filter_map(|hook| hook.steps.get(&scoped_name))
            {
                match step_or_group {
                    crate::hook::StepOrGroup::Step(_) => is_step = true,
                    crate::hook::StepOrGroup::Group(_) => is_group = true,
                }
            }
            if !is_step {
                let reason = if is_group {
                    "names a group, and skipping a group is not supported"
                } else {
                    "names no step of that subproject"
                };
                warn!(
                    "subprojects: skip_steps entry '{name}' in {} {reason}, so it is ignored (a step inside a group cannot be skipped from a subproject)",
                    sub.path.display()
                );
                continue;
            }
            self.subproject_skip_steps.insert(scoped_name);
        }
        Ok(())
    }

    /// Adds the steps subprojects skip to `skip_steps`, after the user config
    /// has been merged so that it neither hides nor is hidden by them.
    fn apply_subproject_skip_steps(&mut self) {
        if self.subproject_skip_steps.is_empty() {
            return;
        }
        let skip_steps = self.skip_steps.get_or_insert_default();
        for name in std::mem::take(&mut self.subproject_skip_steps) {
            if !skip_steps.contains(&name) {
                skip_steps.push(name);
            }
        }
    }

    /// Names of the top-level settings this config sets that have no effect
    /// when it is loaded as a subproject.
    fn ignored_subproject_settings(&self) -> Vec<&'static str> {
        [
            ("baseline", self.baseline.is_some()),
            ("default_branch", self.default_branch.is_some()),
            ("display_skip_reasons", self.display_skip_reasons.is_some()),
            ("exclude", self.exclude.is_some()),
            ("fail_fast", self.fail_fast.is_some()),
            ("github_annotations", self.github_annotations.is_some()),
            ("hide_warnings", self.hide_warnings.is_some()),
            ("jobs", self.jobs.is_some()),
            ("profiles", self.profiles.is_some()),
            ("recheck_after_fix", self.recheck_after_fix.is_some()),
            ("skip_generated", self.skip_generated.is_some()),
            ("skip_hooks", self.skip_hooks.is_some()),
            ("stage", self.stage.is_some()),
            ("stash_backup_count", self.stash_backup_count.is_some()),
            ("terminal_progress", self.terminal_progress.is_some()),
            ("walk_ignore", self.walk_ignore.is_some()),
            ("warnings", self.warnings.is_some()),
        ]
        .into_iter()
        .filter_map(|(name, set)| set.then_some(name))
        .collect()
    }

    fn scope_subproject_step(
        step: &mut crate::step::Step,
        subdir: &str,
        hook_env: &IndexMap<String, String>,
        config_env: &IndexMap<String, String>,
    ) {
        step.dir = Some(Self::join_subdir(subdir, step.dir.as_deref()));
        // step env wins over the subproject's hook env, which wins over its config env
        for (key, value) in hook_env.iter().chain(config_env.iter()) {
            step.env.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }

    fn join_subdir(subdir: &str, dir: Option<&str>) -> String {
        match dir {
            Some(dir) if !dir.is_empty() && dir != "." => format!("{subdir}/{dir}"),
            _ => subdir.to_string(),
        }
    }
}

/// Get the HTTP proxy address from environment variables.
/// Checks http_proxy, HTTP_PROXY, https_proxy, HTTPS_PROXY in that order.
fn get_http_proxy() -> Option<String> {
    std::env::var("http_proxy")
        .or_else(|_| std::env::var("HTTP_PROXY"))
        .or_else(|_| std::env::var("https_proxy"))
        .or_else(|_| std::env::var("HTTPS_PROXY"))
        .ok()
        .filter(|s| !s.is_empty())
}

/// The release archive URL `hk init` writes into `hk.pkl` for this version.
fn embedded_pkl_package_url() -> String {
    let version = version::version();
    format!("https://github.com/jdx/hk/releases/download/v{version}/hk@{version}.zip")
}

fn run_pklr<T: DeserializeOwned>(path: &Path) -> Result<T> {
    Ok(eval_pklr(path)?.0)
}

/// Environment variables an evaluation read, with the value it saw; `None`
/// when unset.
type EnvReads = BTreeMap<String, Option<String>>;

/// The inputs an evaluation read besides its modules.
#[derive(Debug)]
struct EvalReads {
    env: EnvReads,
    resources: ResourceReads,
}

/// The files `read`, `read?` and `read*` looked for.
#[derive(Debug, Default)]
struct ResourceReads {
    files: BTreeSet<PathBuf>,
    globs: BTreeSet<GlobImport>,
    /// The evaluation also depended on files that are not listed here.
    incomplete: bool,
}

impl ResourceReads {
    /// Adds `other`, returning whether it held anything new.
    fn extend(&mut self, other: ResourceReads) -> bool {
        let before = (self.files.len(), self.globs.len());
        self.files.extend(other.files);
        self.globs.extend(other.globs);
        self.incomplete |= other.incomplete;
        before != (self.files.len(), self.globs.len())
    }

    /// Whether a path is now something like a pipe or a device, which could
    /// block or never end if it were opened again to see what it holds.
    fn has_special_file(&self) -> bool {
        self.files.iter().any(|path| is_special_file(path))
    }

    /// What the reads would find now: each file's contents or absence, and
    /// what each glob matches.
    fn cache_key(&self) -> String {
        let globs = self
            .globs
            .iter()
            .map(|glob| format!("{:?} {:?} {:?}", glob.base, glob.pattern, glob.expand()));
        let files = self.files.iter().map(|path| {
            if is_special_file(path) {
                return format!("{path:?} special");
            }
            match std::fs::read(path) {
                Ok(contents) => format!("{path:?} {}", hash::hash_to_str(&contents)),
                Err(err) => format!("{path:?} {:?}", err.kind()),
            }
        });
        globs.chain(files).collect::<Vec<_>>().join("\n")
    }
}

fn is_special_file(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| !meta.is_file() && !meta.is_dir())
}

fn eval_pklr<T: DeserializeOwned>(path: &Path) -> Result<(T, EvalReads)> {
    let client = build_pklr_http_client()?;
    let http_rewrites = env::HK_PKL_HTTP_REWRITE
        .as_deref()
        .map(|s| s.split(',').map(String::from).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut evaluator = pklr::EvaluatorBuilder::new()
        .http_client(client)
        .http_rewrites(http_rewrites)
        .package_cache_dir(env::HK_PKL_CACHE_DIR.clone())
        .offline(*env::HK_PKL_OFFLINE)
        // `amends "hk:/Config.pkl"` reads the modules of this hk.
        .module_reader(crate::pkl_modules::SCHEME, crate::pkl_modules::pklr_reader);
    // A config pinning this version then needs no network on a cold cache; any
    // other version keys a different URL and is fetched as usual.
    if *env::HK_PKL_EMBEDDED && !EMBEDDED_PKL_PACKAGE.is_empty() {
        evaluator =
            evaluator.preload_package(embedded_pkl_package_url(), "zip", EMBEDDED_PKL_PACKAGE);
    }
    let (outcome, resources) = run_pklr_blocking(|| evaluator.eval_with_resource_reads(path))
        .map_err(|e| match pklr_syntax_error(&e) {
            Some(err) => jdx_err::Report::new(err),
            None => handle_pklr_eval_error(&redact_url_credentials(&e.to_string()), path),
        })?;
    let value = serde_json::from_value(outcome.json)
        .map_err(|e| handle_pklr_deserialize_error(&e.to_string(), path))?;
    let reads = EvalReads {
        env: outcome.env_reads,
        resources: ResourceReads {
            incomplete: resources.incomplete,
            files: resources.files,
            globs: resources
                .globs
                .into_iter()
                .map(|(base, pattern)| GlobImport { base, pattern })
                .collect(),
        },
    };
    Ok((value, reads))
}

/// Keeps an unset variable distinct from an empty one. The values only ever
/// reach the cache file name as part of its hash.
fn env_cache_key(env: &EnvReads) -> String {
    env.iter()
        .map(|(name, value)| format!("env:{name}={value:?}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The commit each followed branch is at, so a config that used a branch is
/// cached for one commit of it.
fn git_branches_cache_key(branches: &BTreeMap<String, String>) -> String {
    branches
        .iter()
        .map(|(id, commit)| format!("git-branch:{id}={commit}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn pkl_http_rewrite_cache_key() -> String {
    match env::HK_PKL_HTTP_REWRITE.as_deref() {
        Some(rewrite) => format!("HK_PKL_HTTP_REWRITE={rewrite}"),
        None => "HK_PKL_HTTP_REWRITE=<unset>".to_string(),
    }
}

/// Runs synchronous pklr work without pinning a Tokio worker when configuration
/// evaluation is reached from an async command handler. The hk CLI uses a
/// multi-thread runtime; current-thread embeddings receive a configuration
/// error rather than risking an indefinitely blocked HTTP import.
fn run_pklr_blocking<T>(operation: impl FnOnce() -> pklr::Result<T>) -> pklr::Result<T> {
    match tokio::runtime::Handle::try_current() {
        Ok(handle) if handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
            tokio::task::block_in_place(operation)
        }
        // `block_in_place` panics on Tokio's current-thread runtime. Running
        // the evaluator inline can instead deadlock an HTTP import whose
        // response is driven by another task on that runtime, so reject this
        // unsupported embedding rather than blocking indefinitely.
        Ok(_) => Err(pklr::Error::Unsupported(
            "Pkl configuration evaluation requires a multi-thread Tokio runtime".to_string(),
        )),
        Err(_) => operation(),
    }
}

/// Build a reqwest::Client with proxy and CA certificate settings
/// matching proxy and HK_PKL_* environment variables.
fn build_pklr_http_client() -> Result<pklr::reqwest::Client> {
    let mut builder = pklr::reqwest::Client::builder();
    if let Some(proxy_url) = get_http_proxy() {
        let mut proxy = pklr::reqwest::Proxy::all(&proxy_url)
            .map_err(|e| jdx_err::err!("invalid proxy URL: {e}"))?;
        if let Some(no_proxy) = get_no_proxy() {
            proxy = proxy.no_proxy(pklr::reqwest::NoProxy::from_string(&no_proxy));
        }
        builder = builder.proxy(proxy);
    }
    if let Some(ca_path) = env::HK_PKL_CA_CERTIFICATES.as_ref() {
        let cert_pem = std::fs::read(ca_path).map_err(|e| {
            jdx_err::err!("failed to read CA certificate {}: {e}", ca_path.display())
        })?;
        let certs = pklr::reqwest::Certificate::from_pem_bundle(&cert_pem)
            .map_err(|e| jdx_err::err!("invalid CA certificate: {e}"))?;
        for cert in certs {
            builder = builder.add_root_certificate(cert);
        }
    }
    builder
        .build()
        .map_err(|e| jdx_err::err!("failed to build HTTP client: {e}"))
}

/// Get the no_proxy list from environment variables.
/// Checks no_proxy and NO_PROXY.
fn get_no_proxy() -> Option<String> {
    std::env::var("no_proxy")
        .or_else(|_| std::env::var("NO_PROXY"))
        .ok()
        .filter(|s| !s.is_empty())
}

/// A Pkl lex or parse error with the file it is in and where.
#[derive(Debug, PartialEq, Eq)]
struct PklSyntaxError {
    /// `file:line:col`, as the source names itself (an imported file is
    /// reported under its own name, not the config that imports it).
    location: String,
    message: String,
    /// The offending source line, if the offset falls inside the source.
    excerpt: Option<(usize, String, String)>,
}

impl std::fmt::Display for PklSyntaxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Failed to evaluate Pkl config\n\n{}: {}",
            self.location, self.message
        )?;
        if let Some((line, text, pad)) = &self.excerpt {
            let gutter = " ".repeat(line.to_string().len());
            write!(f, "\n {gutter} |\n {line} | {text}\n {gutter} | {}^", pad)?;
        }
        Ok(())
    }
}

impl std::error::Error for PklSyntaxError {}

/// 1-based line and column of a byte `offset` into `source`. An offset past the
/// end, or inside a multi-byte character, is clamped to the nearest position
/// before it.
fn line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut end = offset.min(source.len());
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    let before = &source[..end];
    let line = before.matches('\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    (line, before[line_start..].chars().count() + 1)
}

/// A source name for display: `./` segments dropped, and relative to the
/// current directory when the file lives under it.
fn display_source_name(name: &str) -> String {
    // A module fetched by URI keeps its name; treating it as a path would
    // collapse the `//` after the scheme.
    if name.contains("://") {
        return name.to_string();
    }
    let path: PathBuf = Path::new(name).components().collect();
    let relative = std::env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(cwd).ok().map(Path::to_path_buf));
    relative.unwrap_or(path).display().to_string()
}

fn syntax_error(name: &str, source: &str, offset: usize, message: &str) -> PklSyntaxError {
    let (line, col) = line_col(source, offset);
    PklSyntaxError {
        location: format!("{}:{line}:{col}", display_source_name(name)),
        message: message.to_string(),
        excerpt: source.lines().nth(line - 1).map(|text| {
            // Keep tabs as tabs so the caret lines up whatever width the
            // terminal gives them.
            let pad = text
                .chars()
                .take(col.saturating_sub(1))
                .map(|c| if c == '\t' { '\t' } else { ' ' })
                .collect();
            (line, text.trim_end().to_string(), pad)
        }),
    }
}

fn pklr_syntax_error(error: &pklr::Error) -> Option<PklSyntaxError> {
    match error {
        pklr::Error::Lex { src, span, message } | pklr::Error::Parse { src, span, message } => {
            Some(syntax_error(
                src.name(),
                src.inner(),
                span.offset(),
                message,
            ))
        }
        _ => None,
    }
}

fn pklr_error_report(error: &pklr::Error) -> jdx_err::Report {
    match pklr_syntax_error(error) {
        Some(err) => jdx_err::Report::new(err),
        None => jdx_err::err!("{error}"),
    }
}

/// Replaces the `user:password@` part of every URL in `text` with `***@`.
///
/// An `HK_PKL_HTTP_REWRITE` target may carry credentials
/// (`https://user:token@mirror.example/`), and pklr echoes the rewritten URL
/// in its download errors. The user-info runs through the last `@` before the
/// path, so a password that itself contains `@` is hidden too.
pub(crate) fn redact_url_credentials(text: &str) -> String {
    static USERINFO: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)\b([a-z][a-z0-9+.-]*://)[^/?#\s]*@").unwrap());
    USERINFO.replace_all(text, "${1}***@").into_owned()
}

fn handle_pklr_eval_error(error: &str, path: &Path) -> jdx_err::Report {
    if error.contains("unsupported package URI")
        || (error.contains("Module URI") && error.contains("has invalid syntax"))
    {
        return invalid_module_uri_error(path);
    }
    // Without `amends` nothing declares hk's types, so evaluation fails on the
    // first one the config names.
    if !pkl_file_has_amends(path) && cannot_find_hk_type(error) {
        return missing_amends_error(path);
    }
    match git_module_not_found_hint(error) {
        Some(hint) => failed_pkl_config_error(path, &format!("{error}\n\n{hint}")),
        None => failed_pkl_config_error(path, error),
    }
}

/// For an import of a `hk:/git/` module the repository does not have, say
/// which repository, ref and path were looked in.
fn git_module_not_found_hint(error: &str) -> Option<String> {
    let prefix = format!("Import not found: hk:/{}", crate::pkl_git::PREFIX);
    let start = error.find(&prefix)? + prefix.len();
    // The URI runs to the end of its line; a path can contain spaces.
    let rest = error[start..].lines().next()?.trim_end();
    Some(crate::pkl_git::not_found_message(rest))
}

/// True when `error` reports an unqualified type that `Config.pkl` declares as
/// unknown.
fn cannot_find_hk_type(error: &str) -> bool {
    const CONFIG_PKL: &str = include_str!("../pkl/Config.pkl");
    CONFIG_PKL
        .lines()
        .filter_map(|line| {
            let line = line.strip_prefix("open ").unwrap_or(line);
            line.strip_prefix("class ")
                .or_else(|| line.strip_prefix("typealias "))?
                .split_whitespace()
                .next()
        })
        .any(|name| error.contains(&format!("Cannot find type `{name}`.")))
}

fn handle_pklr_deserialize_error(error: &str, path: &Path) -> jdx_err::Report {
    if !pkl_file_has_amends(path) && error.contains("unknown field") {
        return missing_amends_error(path);
    }
    failed_pkl_config_error(path, error)
}

/// Looks for the `amends` keyword among the tokens, so a commented-out
/// declaration does not count and any layout of a real one does.
fn pkl_file_has_amends(path: &Path) -> bool {
    xx::file::read_to_string(path)
        .ok()
        .and_then(|source| pklr::lexer::lex(&source).ok())
        .is_some_and(|tokens| {
            tokens
                .iter()
                .any(|token| matches!(token.kind, pklr::lexer::TokenKind::KwAmends))
        })
}

fn missing_amends_error(path: &Path) -> jdx_err::Report {
    let version = env!("CARGO_PKG_VERSION");
    jdx_err::err!(
        "Missing 'amends' declaration in {}. \n\n\
        Your hk.pkl file should start with one of:\n\
        • amends \"hk:/Config.pkl\" (the modules of the installed hk)\n\
        • amends \"package://github.com/jdx/hk/releases/download/v{version}/hk@{version}#/Config.pkl\" (a pinned release)\n\
        • amends \"pkl/Config.pkl\" (if vendored)\n\n\
        See https://github.com/jdx/hk for more information.",
        path.display()
    )
}

fn invalid_module_uri_error(path: &Path) -> jdx_err::Report {
    let version = env!("CARGO_PKG_VERSION");
    jdx_err::err!(
        "Invalid module URI in {}. \n\n\
        Make sure your 'amends' declaration uses a valid path or package URL.\n\
        Examples:\n\
        • amends \"hk:/Config.pkl\"\n\
        • amends \"package://github.com/jdx/hk/releases/download/v{version}/hk@{version}#/Config.pkl\"\n\
        • amends \"pkl/Config.pkl\" (if vendored)",
        path.display()
    )
}

fn failed_pkl_config_error(path: &Path, stderr: &str) -> jdx_err::Report {
    let source = std::fs::read_to_string(path).unwrap_or_default();
    let mut hints = Vec::new();
    let combined = format!("{source}\n{stderr}");
    let uses_legacy_environment = source.contains("environment {")
        || source.contains("environment=")
        || source.contains("environment =");
    let uses_legacy_defaults = source.contains("defaults {")
        || source.contains("defaults=")
        || source.contains("defaults =");
    if combined.contains("UserConfig.pkl") || uses_legacy_environment || uses_legacy_defaults {
        hints.push(
            "UserConfig.pkl was removed in hk v2; amend Config.pkl, rename `environment` to `env`, and move settings from `defaults` to the top level (for example `jobs`, `skip_steps`, `skip_hooks`, and `profiles`).",
        );
    }
    if combined.contains("Types.pkl") || combined.contains("Types.Regex") {
        hints.push("Types.pkl was removed in hk v2; use Pkl's built-in `Regex` type directly.");
    }
    if combined.contains("Config.Regex") {
        hints.push("Config.Regex was removed in hk v2; use Pkl's built-in `Regex` directly.");
    }
    if combined.contains("check_byte_order_marker") {
        hints.push(
            "Builtins.check_byte_order_marker was removed in hk v2; use Builtins.byte_order_marker.",
        );
    }
    if combined.contains("fix_byte_order_marker") {
        hints.push(
            "Builtins.fix_byte_order_marker was removed in hk v2; use Builtins.byte_order_marker.",
        );
    }
    let hint = if hints.is_empty() {
        String::new()
    } else {
        format!(
            "\n\nMigration:\n- {}\n\nSee {V2_MIGRATION_URL}",
            hints.join("\n- ")
        )
    };
    jdx_err::err!(
        "Failed to evaluate Pkl config at {}\n\nError output:\n{}{}",
        path.display(),
        stderr,
        hint
    )
}

/// The target of a module's `amends "..."` declaration, if it is a local path.
fn amends_target(module: &Path) -> Option<PathBuf> {
    let source = std::fs::read_to_string(module).ok()?;
    let line = source
        .lines()
        .map(str::trim_start)
        .find(|l| l.starts_with("amends "))?;
    let target = line
        .strip_prefix("amends ")?
        .trim_start()
        .strip_prefix('"')?;
    let target = &target[..target.find('"')?];
    if let Some(path) = target.strip_prefix("file://") {
        // `file:///C:/x` carries a leading slash before a Windows drive letter.
        let bytes = path.as_bytes();
        let path = if bytes.len() > 2 && bytes[0] == b'/' && bytes[2] == b':' {
            &path[1..]
        } else {
            path
        };
        return Some(PathBuf::from(path));
    }
    if target.contains("://") {
        // Other schemes cannot be traced back to a local file.
        return None;
    }
    Some(module.parent()?.join(target))
}

/// True when following `amends` declarations from `start` (a plain `import` does
/// not count, since it inherits nothing) reaches one of `shared`.
fn amends_chain_reaches(start: &Path, shared: &[PathBuf]) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let shared: Vec<PathBuf> = shared.iter().map(|p| canon(p)).collect();
    let mut current = start.to_path_buf();
    for _ in 0..16 {
        let Some(next) = amends_target(&current) else {
            return false;
        };
        if shared.contains(&canon(&next)) {
            return true;
        }
        current = next;
    }
    false
}

/// How a module in `dir` refers to `target`, which sits in `dir`, `dir/.config`
/// or the parent of `dir`.
fn relative_module_path(dir: &Path, target: &Path) -> String {
    let name = target.file_name().map_or_else(
        || "hk.pkl".to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    match target.parent() {
        Some(p) if p == dir => format!("./{name}"),
        Some(p) if Some(p) == dir.parent() => format!("../{name}"),
        Some(p) if p.file_name().is_some_and(|n| n == ".config") => format!("./.config/{name}"),
        _ => target.display().to_string(),
    }
}

/// `HK_HIDE_WARNINGS` tag for the "local config ignores the shared config" warning.
const LOCAL_CONFIG_WARNING_TAG: &str = "local-config-replaces-shared";

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(debug_assertions, serde(deny_unknown_fields))]
pub struct Config {
    pub min_hk_version: Option<String>,
    #[serde(default)]
    pub steps: IndexMap<String, crate::hook::StepOrGroup>,
    #[serde(skip)]
    #[serde(default)]
    default_hooks_materialized: bool,
    #[serde(skip)]
    #[serde(default)]
    implicit_default_hooks: IndexSet<String>,
    /// Scoped names of steps that subprojects' `skip_steps` skip. Kept apart
    /// from `skip_steps` until the user config is merged, which uses its own
    /// `skip_steps` only when the project sets none.
    #[serde(skip)]
    #[serde(default)]
    subproject_skip_steps: IndexSet<String>,
    #[serde(default)]
    pub hooks: IndexMap<String, Hook>,
    /// Preferred default branch to compare against (e.g. "main"). If not set, hk will detect it.
    pub default_branch: Option<String>,
    /// Path to the findings baseline; see the `baseline` setting.
    pub baseline: Option<String>,
    #[serde(skip)]
    #[serde(default)]
    pub path: PathBuf,
    /// The project config files and the local modules they import, including
    /// those of subprojects.
    #[serde(skip)]
    #[serde(default)]
    pub source_files: IndexSet<PathBuf>,
    /// The directory config discovery started in, before hk moved to the work
    /// tree root.
    #[serde(skip)]
    #[serde(default)]
    start_dir: PathBuf,
    /// The `import*` patterns in those files.
    #[serde(skip)]
    #[serde(default)]
    source_globs: Vec<GlobImport>,
    /// True when a project config file (not just the built-in default or the
    /// user-level config) was found and loaded.
    #[serde(skip)]
    pub project_config_loaded: bool,
    #[serde(default)]
    pub env: IndexMap<String, String>,
    /// Parallel steps; `0` or unset means auto-detect.
    pub jobs: Option<usize>,
    pub fail_fast: Option<bool>,
    pub display_skip_reasons: Option<Vec<String>>,
    pub github_annotations: Option<bool>,
    pub hide_warnings: Option<Vec<String>>,
    pub warnings: Option<Vec<String>>,
    /// Global file patterns to exclude from all steps
    pub exclude: Option<Exclude>,
    pub stage: Option<bool>,
    pub profiles: Option<Vec<String>>,
    pub recheck_after_fix: Option<bool>,
    pub skip_generated: Option<bool>,
    pub skip_hooks: Option<Vec<String>>,
    pub skip_steps: Option<Vec<String>>,
    pub stash_backup_count: Option<usize>,
    /// Directories (or glob patterns) containing their own hk config files.
    /// Their hooks are merged into this config, scoped to the subdirectory.
    pub subprojects: Option<Vec<String>>,
    pub terminal_progress: Option<bool>,
    pub walk_ignore: Option<bool>,
}

impl std::fmt::Display for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", toml::to_string(self).unwrap())
    }
}

impl Config {
    fn materialize_default_hooks(&mut self) -> Result<()> {
        if self.default_hooks_materialized || self.steps.is_empty() {
            return Ok(());
        }

        for (name, fix, stash) in [
            ("check", Some(false), None),
            ("fix", Some(true), None),
            (
                "pre-commit",
                Some(true),
                Some(crate::hook::StashSetting::Method(
                    crate::git::StashMethod::Git,
                )),
            ),
        ] {
            let is_implicit = !self.hooks.contains_key(name);
            let hook = self.hooks.entry(name.to_string()).or_default();
            if is_implicit {
                self.implicit_default_hooks.insert(name.to_string());
            }
            let explicit_steps = std::mem::take(&mut hook.steps);
            hook.steps = self.steps.clone();
            hook.steps.extend(explicit_steps);
            hook.fix = hook.fix.or(fix);
            hook.stash = hook.stash.clone().or(stash);
            hook.init(name)?;
        }
        self.default_hooks_materialized = true;
        Ok(())
    }

    /// The project config exactly as Pkl evaluated it, before hk drops
    /// properties it does not know. `None` when there is no project config.
    pub fn project_config_json() -> Result<Option<serde_json::Value>> {
        let paths = Self::project_config_search_paths();
        let Some(path) = Self::find_project_config(&paths) else {
            return Ok(None);
        };
        Ok(Some(eval_pklr::<serde_json::Value>(&path)?.0))
    }

    /// Warnings about a config that loads but probably does not do what its
    /// author meant. Run by `hk validate`; never fatal.
    pub fn lint(&self) -> Vec<String> {
        crate::lint::lint_hooks(&self.hooks, &self.implicit_default_hooks)
    }

    pub fn validate(&self) -> Result<()> {
        for pattern in self.exclude.iter().flat_map(|e| &e.regexes) {
            regex::Regex::new(pattern)
                .wrap_err_with(|| format!("invalid regex in top-level 'exclude': {pattern}"))?;
        }
        for (hook_name, hook) in &self.hooks {
            for (step_name, step_or_group) in &hook.steps {
                match step_or_group {
                    crate::hook::StepOrGroup::Step(step) => {
                        validate_step(step, step_name, &format!("in hook '{hook_name}'"))?;
                    }
                    crate::hook::StepOrGroup::Group(group) => {
                        for (group_step_name, group_step) in &group.steps {
                            validate_step(
                                group_step,
                                group_step_name,
                                &format!("in group '{step_name}' of hook '{hook_name}'"),
                            )?;
                        }
                    }
                }
            }
            validate_dependencies(hook_name, hook)?;
        }
        Ok(())
    }
}

/// Reject `depends` that can never be satisfied. `depends` only orders steps
/// that run in the same execution group, so each group is checked on its own;
/// a hook-wide graph would reject configs that run fine today.
fn validate_dependencies(hook_name: &str, hook: &crate::hook::Hook) -> Result<()> {
    let groups = crate::step_group::StepGroup::build_all(hook.steps.values().cloned().collect());
    for group in groups {
        for (name, step) in &group.steps {
            if step.depends.iter().any(|dep| dep == name) {
                bail!("Step '{name}' in hook '{hook_name}' depends on itself.");
            }
        }
        // Depth-first search; `state` is 1 while a step is on the stack, 2 once done.
        fn visit<'a>(
            name: &'a str,
            group: &'a crate::step_group::StepGroup,
            state: &mut HashMap<&'a str, u8>,
            stack: &mut Vec<&'a str>,
        ) -> Option<Vec<&'a str>> {
            match state.get(name) {
                Some(2) => return None,
                Some(_) => {
                    let start = stack.iter().position(|n| *n == name).unwrap_or(0);
                    let mut cycle = stack[start..].to_vec();
                    cycle.push(name);
                    return Some(cycle);
                }
                None => {}
            }
            state.insert(name, 1);
            stack.push(name);
            if let Some(step) = group.steps.get(name) {
                for dep in &step.depends {
                    if group.steps.contains_key(dep.as_str())
                        && let Some(cycle) = visit(dep, group, state, stack)
                    {
                        return Some(cycle);
                    }
                }
            }
            stack.pop();
            state.insert(name, 2);
            None
        }
        let mut state = HashMap::new();
        for name in group.steps.keys() {
            if let Some(cycle) = visit(name, &group, &mut state, &mut vec![]) {
                bail!(
                    "Steps in hook '{hook_name}' have a circular dependency: {}. \
                    These steps would wait on each other forever.",
                    cycle.join(" -> ")
                );
            }
        }
    }
    Ok(())
}

fn validate_patterns(step: &crate::step::Step, step_name: &str, location: &str) -> Result<()> {
    let selectors = step
        .match_any
        .iter()
        .flatten()
        .map(|s| ("match_any glob", s.glob.as_ref()));
    let patterns = [
        ("glob", step.glob.as_ref()),
        ("exclude", step.exclude.as_ref()),
    ]
    .into_iter()
    .chain(selectors);
    for (field, pattern) in patterns {
        if let Some(pattern) = pattern {
            crate::glob::validate_pattern(pattern, step.dir_prefix())
                .map_err(|e| err!("Step '{step_name}' {location} has an invalid {field}: {e}"))?;
        }
    }
    Ok(())
}

fn validate_step(step: &crate::step::Step, step_name: &str, location: &str) -> Result<()> {
    validate_patterns(step, step_name, location)?;
    if step.stage.is_some() && step.fix.is_none() {
        bail!(
            "Step '{}' {} has 'stage' attribute but no 'fix' command. \
            Steps that stage files must have a fix command.",
            step_name,
            location
        );
    }

    let Some(selectors) = &step.match_any else {
        return Ok(());
    };

    if step.glob.is_some() || step.types.is_some() {
        bail!(
            "Step '{}' {} cannot combine 'match_any' with top-level 'glob' or 'types'.",
            step_name,
            location
        );
    }
    if selectors.is_empty() {
        bail!(
            "Step '{}' {} has an empty 'match_any'; add at least one selector.",
            step_name,
            location
        );
    }
    for (index, selector) in selectors.iter().enumerate() {
        if selector
            .glob
            .as_ref()
            .is_some_and(crate::step::Pattern::is_empty)
        {
            bail!(
                "Step '{}' {} has an empty 'glob' in 'match_any' selector {}.",
                step_name,
                location,
                index + 1
            );
        }
        if selector.types.as_ref().is_some_and(Vec::is_empty) {
            bail!(
                "Step '{}' {} has an empty 'types' in 'match_any' selector {}.",
                step_name,
                location,
                index + 1
            );
        }
        if selector.is_empty() {
            bail!(
                "Step '{}' {} has an empty 'match_any' selector {}. \
                Each selector must define a non-empty 'glob' or 'types'.",
                step_name,
                location,
                index + 1
            );
        }
    }

    Ok(())
}

/// Add the user's entries that the project's list does not already have.
fn union_lists(project: &mut Option<Vec<String>>, user: Option<Vec<String>>) {
    match (project, user) {
        (Some(project), Some(user)) => {
            for item in user {
                if !project.contains(&item) {
                    project.push(item);
                }
            }
        }
        (project @ None, user) => *project = user,
        (Some(_), None) => {}
    }
}

/// Top-level `exclude` patterns.
///
/// Pkl accepts a glob string, a list of globs, or a `Regex`. Patterns from the
/// project config and the user config are unioned, so one value can hold both
/// globs and regexes. It serializes as a list of glob strings followed by
/// `{"_type": "regex", "pattern": ...}` objects, which it also deserializes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exclude {
    pub globs: Vec<String>,
    pub regexes: Vec<String>,
}

impl Exclude {
    /// Add the other value's patterns that this one does not already have.
    fn union(&mut self, other: Exclude) {
        for glob in other.globs {
            if !self.globs.contains(&glob) {
                self.globs.push(glob);
            }
        }
        for regex in other.regexes {
            if !self.regexes.contains(&regex) {
                self.regexes.push(regex);
            }
        }
    }

    fn add_value<E: serde::de::Error>(&mut self, value: serde_json::Value) -> Result<(), E> {
        use serde_json::Value;
        match value {
            Value::String(glob) => self.globs.push(glob),
            Value::Object(mut map) if map.get("_type").and_then(Value::as_str) == Some("regex") => {
                let Some(Value::String(pattern)) = map.remove("pattern") else {
                    return Err(E::custom("exclude Regex is missing its pattern"));
                };
                self.regexes.push(pattern);
            }
            _ => {
                return Err(E::custom(
                    "exclude must be a string, a list of strings, or a Regex",
                ));
            }
        }
        Ok(())
    }
}

impl<'de> Deserialize<'de> for Exclude {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let mut exclude = Exclude::default();
        match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::Array(values) => {
                for value in values {
                    exclude.add_value(value)?;
                }
            }
            value => exclude.add_value(value)?,
        }
        Ok(exclude)
    }
}

impl Serialize for Exclude {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(self.globs.len() + self.regexes.len()))?;
        for glob in &self.globs {
            seq.serialize_element(glob)?;
        }
        for pattern in &self.regexes {
            seq.serialize_element(&crate::step::Pattern::Regex {
                _type: "regex".to_string(),
                pattern: pattern.clone(),
            })?;
        }
        seq.end()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ImportAnalysis {
    local_paths: IndexSet<PathBuf>,
    has_untracked_imports: bool,
    /// Glob imports found anywhere in the module graph, kept so a later run can
    /// re-expand them and notice files that were added or removed since.
    #[serde(default)]
    glob_imports: Vec<GlobImport>,
    /// What `glob_imports` expanded to when this analysis ran.
    #[serde(default)]
    glob_matches: Vec<PathBuf>,
    /// Digest of every source in the module graph when this analysis ran.
    #[serde(default)]
    sources_digest: String,
    /// Environment variables that evaluations of this config have read. The
    /// config cache key includes their values; only names are stored here.
    #[serde(default)]
    env_names: BTreeSet<String>,
    /// `hk:/git/` branches (`<host>/<repository>@~<branch>`) that evaluations
    /// of this config have used. The config cache key includes the commit each
    /// is at now, so a branch that moved is evaluated again.
    #[serde(default)]
    git_branches: BTreeSet<String>,
    /// Files that evaluations of this config have looked for with `read()`,
    /// found or not. The config cache key includes their contents.
    #[serde(default)]
    read_files: BTreeSet<PathBuf>,
    /// `read*()` globs of this config. The config cache key includes what each
    /// matches.
    #[serde(default)]
    read_globs: BTreeSet<GlobImport>,
}

impl ImportAnalysis {
    /// True when this cached analysis no longer describes what is on disk, so
    /// the module graph has to be walked again.
    ///
    /// Two things can go stale without the root config file changing: a source
    /// somewhere in the graph edited its own imports, and a glob pattern now
    /// matches a different set of files. Both checks only re-read what the
    /// analysis already recorded.
    fn is_stale(&self, path: &Path) -> bool {
        if self.sources_digest != Config::sources_digest(path, &self.local_paths) {
            return true;
        }
        !self.glob_imports.is_empty()
            && Config::expand_glob_imports(&self.glob_imports) != self.glob_matches
    }
}

/// The URI of an `amends`, `import` or `import*` clause, and whether it came
/// from `import*`.
#[derive(Debug, PartialEq, Eq)]
struct ImportUri {
    uri: String,
    glob: bool,
}

/// An `import*` or `read*` glob pattern together with the directory it
/// resolves against.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct GlobImport {
    base: PathBuf,
    pattern: String,
}

impl GlobImport {
    fn expand(&self) -> Vec<PathBuf> {
        pklr::eval::expand_glob(&self.base, &self.pattern).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::{Hook, StepOrGroup};
    use crate::step::Step;
    use crate::step_group::StepGroup;

    #[cfg(unix)]
    #[test]
    fn special_files_are_not_opened_for_the_cache_key() {
        let resources = ResourceReads {
            files: BTreeSet::from([PathBuf::from("/dev/zero")]),
            ..Default::default()
        };

        assert!(resources.has_special_file());
        // Reading it would never end.
        assert!(resources.cache_key().ends_with("special"));
    }

    #[test]
    fn eval_error_for_an_unknown_hk_type_hints_at_missing_amends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hk.pkl");
        let report = |error: &str| handle_pklr_eval_error(error, &path).to_string();

        std::fs::write(&path, "hooks {}\n").unwrap();
        // A class, an open class and a typealias of Config.pkl.
        for name in ["Hook", "Step", "StashMethod"] {
            let message = report(&format!("Eval error: Cannot find type `{name}`."));
            assert!(
                message.starts_with("Missing 'amends' declaration"),
                "{message}"
            );
        }
        for error in [
            "Eval error: Cannot find type `Hok`.",
            "Eval error: Cannot find type `Hook` in module `C`.",
        ] {
            let message = report(error);
            assert!(message.starts_with("Failed to evaluate"), "{message}");
        }

        for source in [
            "amends \"hk:/Config.pkl\"\n",
            "amends\n\t\"hk:/Config.pkl\"\n",
            "module hk amends \"hk:/Config.pkl\"\n",
        ] {
            std::fs::write(&path, source).unwrap();
            let message = report("Eval error: Cannot find type `Hook`.");
            assert!(message.starts_with("Failed to evaluate"), "{message}");
        }

        std::fs::write(&path, "/*\namends \"hk:/Config.pkl\"\n*/\n").unwrap();
        let message = report("Eval error: Cannot find type `Hook`.");
        assert!(message.starts_with("Missing"), "{message}");
    }

    #[test]
    fn a_missing_git_module_names_its_repository_ref_and_path() {
        let hint =
            git_module_not_found_hint("Import not found: hk:/git/github.com/acme/cfg@v1/lib/x.pkl")
                .unwrap();
        assert!(hint.contains("github.com/acme/cfg@v1"), "{hint}");
        assert!(hint.contains("`lib/x.pkl`"), "{hint}");
        assert!(git_module_not_found_hint("Import not found: hk:/Nope.pkl").is_none());
        let spaced = git_module_not_found_hint(
            "Import not found: hk:/git/h.example/o/r@v1/my dir/x.pkl\nmore",
        )
        .unwrap();
        assert!(spaced.contains("`my dir/x.pkl`"), "{spaced}");
    }

    #[test]
    fn redact_url_credentials_hides_userinfo_only() {
        assert_eq!(
            redact_url_credentials(
                "HTTP fetch failed for http://alice:s3cret@127.0.0.1:1/a.zip: error (https://tok@host/x?y=a@b)"
            ),
            "HTTP fetch failed for http://***@127.0.0.1:1/a.zip: error (https://***@host/x?y=a@b)"
        );
        assert_eq!(
            redact_url_credentials("failed for http://alice@corp:s3cret@mirror.example/a.zip"),
            "failed for http://***@mirror.example/a.zip"
        );
        let plain = "failed for https://example.com/a@1.0.zip (user@example.com)";
        assert_eq!(redact_url_credentials(plain), plain);
    }

    fn exclude_from(value: serde_json::Value) -> Exclude {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn exclude_deserializes_string_list_and_regex() {
        assert_eq!(
            exclude_from(serde_json::json!("dist")),
            Exclude {
                globs: vec!["dist".into()],
                regexes: vec![],
            }
        );
        assert_eq!(
            exclude_from(serde_json::json!(["dist", "**/*.map"])),
            Exclude {
                globs: vec!["dist".into(), "**/*.map".into()],
                regexes: vec![],
            }
        );
        assert_eq!(
            exclude_from(serde_json::json!({"_type": "regex", "pattern": "^vendor/"})),
            Exclude {
                globs: vec![],
                regexes: vec!["^vendor/".into()],
            }
        );
        assert!(serde_json::from_value::<Exclude>(serde_json::json!(1)).is_err());
        assert!(serde_json::from_value::<Exclude>(serde_json::json!({"_type": "regex"})).is_err());
    }

    #[test]
    fn exclude_serialization_round_trips_and_keeps_globs_as_strings() {
        let exclude = Exclude {
            globs: vec!["dist".into()],
            regexes: vec!["^vendor/".into()],
        };
        let value = serde_json::to_value(&exclude).unwrap();
        // Settings read string elements as glob excludes and skip the regex object.
        assert_eq!(
            value,
            serde_json::json!(["dist", {"_type": "regex", "pattern": "^vendor/"}])
        );
        assert_eq!(exclude_from(value), exclude);
    }

    #[test]
    fn hkrc_exclude_unions_with_project_exclude() {
        let mut project = Config {
            exclude: Some(Exclude {
                globs: vec!["dist".into()],
                regexes: vec!["^vendor/".into()],
            }),
            ..Default::default()
        };
        let hkrc = Config {
            exclude: Some(Exclude {
                globs: vec!["dist".into(), "build".into()],
                regexes: vec![r"\.gen\.".into()],
            }),
            ..Default::default()
        };
        project.merge_from_hkrc(hkrc).unwrap();
        assert_eq!(
            project.exclude,
            Some(Exclude {
                globs: vec!["dist".into(), "build".into()],
                regexes: vec!["^vendor/".into(), r"\.gen\.".into()],
            })
        );

        let mut project = Config::default();
        let hkrc = Config {
            exclude: Some(Exclude {
                globs: vec![],
                regexes: vec!["^vendor/".into()],
            }),
            ..Default::default()
        };
        project.merge_from_hkrc(hkrc).unwrap();
        assert_eq!(
            project.exclude.map(|e| e.regexes),
            Some(vec!["^vendor/".to_string()])
        );
    }

    #[test]
    fn validate_rejects_invalid_exclude_regex() {
        let config = Config {
            exclude: Some(Exclude {
                globs: vec![],
                regexes: vec!["vendor/(".into()],
            }),
            ..Default::default()
        };
        let err = config.validate().unwrap_err();
        assert!(format!("{err:#}").contains("invalid regex in top-level 'exclude'"));
    }

    fn step_depending_on(name: &str, depends: &[&str]) -> Step {
        Step {
            name: name.to_string(),
            depends: depends.iter().map(|d| d.to_string()).collect(),
            ..Default::default()
        }
    }

    fn config_with_steps(steps: Vec<Step>) -> Config {
        let mut hook = hook("check");
        for step in steps {
            hook.steps.insert(
                step.name.clone(),
                crate::hook::StepOrGroup::Step(Box::new(step)),
            );
        }
        let mut config = Config::default();
        config.hooks.insert("check".to_string(), hook);
        config
    }

    #[test]
    fn validate_rejects_dependency_cycles_and_self_dependencies() {
        let cycle = config_with_steps(vec![
            step_depending_on("a", &["b"]),
            step_depending_on("b", &["a"]),
        ]);
        let err = format!("{:#}", cycle.validate().unwrap_err());
        assert!(err.contains("a -> b -> a"), "{err}");

        let selfish = config_with_steps(vec![step_depending_on("a", &["a"])]);
        let err = format!("{:#}", selfish.validate().unwrap_err());
        assert!(err.contains("depends on itself"), "{err}");
    }

    #[test]
    fn validate_scopes_dependency_cycles_to_execution_groups() {
        let mut later = step_depending_on("b", &["a"]);
        later.exclusive = true;
        let config = config_with_steps(vec![step_depending_on("a", &["b"]), later]);
        config.validate().unwrap();
    }

    #[test]
    fn validate_compiles_globs_relative_to_the_steps_dir() {
        // Globs match paths relative to `dir`, so glob characters in the
        // directory's name are literal and never make a pattern invalid.
        let mut bracketed = step("lint");
        bracketed.dir = Some("foo[".into());
        bracketed.glob = Some(crate::step::Pattern::Globs(vec!["*".into()]));
        config_with_steps(vec![bracketed]).validate().unwrap();

        let mut bad_glob = step("lint");
        bad_glob.dir = Some("foo".into());
        bad_glob.glob = Some(crate::step::Pattern::Globs(vec!["src/[abc".into()]));
        let err = format!(
            "{:#}",
            config_with_steps(vec![bad_glob]).validate().unwrap_err()
        );
        assert!(
            err.contains("Step 'lint'") && err.contains("invalid glob 'src/[abc'"),
            "{err}"
        );
    }

    #[test]
    fn validate_rejects_invalid_step_patterns() {
        let mut bad_glob = step("lint");
        bad_glob.glob = Some(crate::step::Pattern::Globs(vec!["src/[abc".into()]));
        let err = format!(
            "{:#}",
            config_with_steps(vec![bad_glob]).validate().unwrap_err()
        );
        assert!(
            err.contains("Step 'lint'") && err.contains("invalid glob"),
            "{err}"
        );

        let mut bad_regex = step("lint");
        bad_regex.exclude = Some(crate::step::Pattern::Regex {
            _type: "regex".into(),
            pattern: "a(".into(),
        });
        let err = format!(
            "{:#}",
            config_with_steps(vec![bad_regex]).validate().unwrap_err()
        );
        assert!(err.contains("invalid exclude"), "{err}");
    }

    #[test]
    fn line_col_counts_lines_and_characters() {
        let source = "a = 1\nb = \"é\" +\n";
        assert_eq!(line_col(source, 0), (1, 1));
        assert_eq!(line_col(source, 4), (1, 5));
        // `+` follows the two-byte `é`: column counts characters, not bytes.
        let plus = source.find('+').unwrap();
        assert_eq!(line_col(source, plus), (2, 9));
        // Inside a multi-byte character, or past the end, clamps.
        assert_eq!(line_col(source, plus - 2), (2, 7));
        assert_eq!(line_col(source, 999), (3, 1));
    }

    #[test]
    fn syntax_errors_report_the_failing_file_with_line_and_column() {
        let err = syntax_error("steps/./lint.pkl", "a = 1\nglob = = 2\n", 13, "bad token");
        let file = Path::new("steps").join("lint.pkl").display().to_string();
        assert_eq!(err.location, format!("{file}:2:8"));
        let text = err.to_string();
        assert!(text.contains(&format!("{file}:2:8: bad token")), "{text}");
        assert!(text.contains(" 2 | glob = = 2"), "{text}");
        assert!(text.ends_with("|        ^"), "{text}");
    }

    #[test]
    fn syntax_errors_keep_uri_names_and_tabs() {
        let err = syntax_error("https://host/dir/m.pkl", "\tx = =\n", 5, "bad");
        assert_eq!(err.location, "https://host/dir/m.pkl:1:6");
        // The caret padding repeats the line's tab instead of one space.
        assert!(err.to_string().ends_with("| \t    ^"), "{err}");
    }

    #[test]
    fn pklr_lex_and_parse_errors_are_located() {
        let source = "x = 1\ny = @\n";
        let error = pklr::Error::parse("dir/other.pkl", source, 10, "unexpected".to_string());
        let located = pklr_syntax_error(&error).unwrap();
        let file = Path::new("dir").join("other.pkl").display().to_string();
        assert_eq!(located.location, format!("{file}:2:5"));
        assert!(pklr_syntax_error(&pklr::Error::Eval("boom".into())).is_none());
    }

    #[test]
    fn union_lists_combines_project_and_user_entries() {
        let list = |items: &[&str]| Some(items.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let mut project = list(&["a", "b"]);
        union_lists(&mut project, list(&["b", "c"]));
        assert_eq!(project, list(&["a", "b", "c"]));

        let mut none = None;
        union_lists(&mut none, list(&["x"]));
        assert_eq!(none, list(&["x"]));

        let mut kept = list(&["a"]);
        union_lists(&mut kept, None);
        assert_eq!(kept, list(&["a"]));
    }

    #[test]
    fn untracked_import_detection_covers_declarations_and_expressions() {
        let untracked = [
            r#"amends "https://example.com/Config.pkl""#,
            r#"extends "package://example.com/pkg@1#/Base.pkl""#,
            r#"import "https://example.com/Step.pkl" as Step"#,
            r#"import* "https://example.com/steps/*.pkl" as Steps"#,
            // Expression forms, which pklr allows anywhere an expression is allowed.
            r#"local remote = import("https://example.com/Step.pkl")"#,
            r#"value = import("http://example.com/Step.pkl").check"#,
            r#"steps = import*("package://example.com/pkg@1#/steps/*.pkl")"#,
            r##"  local remote = import(#"https://example.com/Step.pkl"#)"##,
            // The URI may sit on a later line than the keyword.
            "local remote = import(\n    \"https://example.com/Step.pkl\"\n)",
            "import*(\n  \"package://example.com/pkg@1#/steps/*.pkl\"\n)",
            "amends\n  \"https://example.com/Config.pkl\"",
            // Comments may sit between the keyword and its URI.
            r#"a = import(/* reason */ "https://example.com/Step.pkl").check"#,
            "b = import( // reason\n  \"https://example.com/Step.pkl\").check",
            r#"import /* why */ "https://example.com/Step.pkl" as Step"#,
            // pklr parses a multiline URI even though Apple Pkl rejects one.
            "a = import(\"\"\"\n  https://example.com/Step.pkl\n  \"\"\")",
        ];
        for source in untracked {
            assert!(
                Config::source_may_reference_untracked_import(source),
                "expected untracked import in {source:?}"
            );
        }

        let tracked = [
            r#"amends "./Config.pkl""#,
            r#"import "steps/lint.pkl" as Lint"#,
            r#"local generated = import*("generated/*.pkl")"#,
            r#"// amends "https://example.com/Config.pkl""#,
            // A property whose name merely ends in the keyword.
            r#"myimport = "https://example.com/Step.pkl""#,
            // A remote URL that is not reached through a module reference.
            r#"check = "curl https://example.com/lint.sh""#,
            // A remote URI that is not the module reference's own argument.
            "import \"steps/lint.pkl\" as Lint\ncheck = \"https://example.com\"",
        ];
        for source in tracked {
            assert!(
                !Config::source_may_reference_untracked_import(source),
                "expected no untracked import in {source:?}"
            );
        }
    }

    fn step(name: &str) -> Step {
        Step {
            name: name.to_string(),
            ..Default::default()
        }
    }

    fn hook(name: &str) -> Hook {
        Hook {
            name: name.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn top_level_steps_create_default_hooks_with_explicit_overrides() {
        let mut config = Config::default();
        config.steps.insert(
            "shared".to_string(),
            StepOrGroup::Step(Box::new(step("shared"))),
        );
        let mut check = hook("check");
        check.steps.insert(
            "shared".to_string(),
            StepOrGroup::Step(Box::new(Step {
                env: IndexMap::from([("SOURCE".to_string(), "explicit".to_string())]),
                ..Default::default()
            })),
        );
        config.hooks.insert("check".to_string(), check);

        config.materialize_default_hooks().unwrap();

        assert_eq!(
            config.hooks.keys().collect::<Vec<_>>(),
            ["check", "fix", "pre-commit"]
        );
        let check = config.hooks.get("check").unwrap();
        let StepOrGroup::Step(shared) = check.steps.get("shared").unwrap() else {
            panic!("expected step");
        };
        assert_eq!(
            shared.env.get("SOURCE").map(String::as_str),
            Some("explicit")
        );
        assert_eq!(check.fix, Some(false));
        assert_eq!(check.stage, None);
        assert_eq!(config.hooks["fix"].fix, Some(true));
        assert_eq!(config.hooks["fix"].stage, None);
        assert_eq!(config.hooks["pre-commit"].fix, Some(true));
        assert_eq!(config.hooks["pre-commit"].stage, None);
        assert_eq!(
            config.hooks["pre-commit"].stash,
            Some(crate::hook::StashSetting::Method(
                crate::git::StashMethod::Git
            ))
        );
    }

    #[test]
    fn implicit_root_dir_scopes_materialized_top_level_steps() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir(tmp.path().join(".git")).unwrap();
        let project_dir = tmp.path().join("packages/web");
        std::fs::create_dir_all(&project_dir).unwrap();

        let mut config = Config {
            path: project_dir.join("hk.pkl"),
            ..Default::default()
        };
        config.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );

        config.apply_implicit_root_dir().unwrap();

        for hook_name in ["check", "fix", "pre-commit"] {
            let StepOrGroup::Step(lint) = &config.hooks[hook_name].steps["lint"] else {
                panic!("expected step");
            };
            assert_eq!(lint.dir.as_deref(), Some("packages/web"));
        }
    }

    #[test]
    fn hkrc_top_level_steps_are_additive_and_project_wins() {
        let mut project = Config::default();
        project.steps.insert(
            "shared".to_string(),
            StepOrGroup::Step(Box::new(Step {
                env: IndexMap::from([("SOURCE".to_string(), "project".to_string())]),
                ..Default::default()
            })),
        );
        let mut user = Config::default();
        user.steps.insert(
            "shared".to_string(),
            StepOrGroup::Step(Box::new(step("user"))),
        );
        user.steps.insert(
            "user-only".to_string(),
            StepOrGroup::Step(Box::new(step("user-only"))),
        );
        let mut user_check = hook("check");
        user_check.steps.insert(
            "shared".to_string(),
            StepOrGroup::Step(Box::new(Step {
                env: IndexMap::from([("SOURCE".to_string(), "user-hook".to_string())]),
                ..Default::default()
            })),
        );
        user.hooks.insert("check".to_string(), user_check);

        project.materialize_default_hooks().unwrap();
        user.materialize_default_hooks().unwrap();
        project.merge_from_hkrc(user).unwrap();

        let StepOrGroup::Step(shared) = &project.hooks["check"].steps["shared"] else {
            panic!("expected step");
        };
        assert_eq!(
            shared.env.get("SOURCE").map(String::as_str),
            Some("project")
        );
        assert!(project.hooks["check"].steps.contains_key("user-only"));
    }

    #[test]
    fn hkrc_disabled_hook_does_not_add_steps_to_enabled_project_hook() {
        let mut project = Config::default();
        let mut project_check = hook("check");
        project_check.steps.insert(
            "project".to_string(),
            StepOrGroup::Step(Box::new(step("project"))),
        );
        project.hooks.insert("check".to_string(), project_check);

        let mut user = Config::default();
        let mut user_check = hook("check");
        user_check.enabled = false;
        user_check.steps.insert(
            "user".to_string(),
            StepOrGroup::Step(Box::new(step("user"))),
        );
        user.hooks.insert("check".to_string(), user_check);

        project.merge_from_hkrc(user).unwrap();

        let check = &project.hooks["check"];
        assert!(check.enabled);
        assert!(check.steps.contains_key("project"));
        assert!(!check.steps.contains_key("user"));
    }

    #[test]
    fn merge_subproject_scopes_flat_steps() {
        let mut root = Config::default();
        let mut sub = Config::default();
        sub.env.insert("FOO".to_string(), "from-config".to_string());

        let mut hook = hook("check");
        let lint = Step {
            depends: vec!["fmt".to_string(), "external".to_string()],
            ..step("lint")
        };
        let mut fmt = Step {
            dir: Some("nested".to_string()),
            ..step("fmt")
        };
        fmt.env.insert("FOO".to_string(), "from-step".to_string());
        hook.steps
            .insert("lint".to_string(), StepOrGroup::Step(Box::new(lint)));
        hook.steps
            .insert("fmt".to_string(), StepOrGroup::Step(Box::new(fmt)));
        sub.hooks.insert("check".to_string(), hook);

        root.merge_subproject("packages/web", None, sub).unwrap();

        let hook = root.hooks.get("check").unwrap();
        let StepOrGroup::Step(lint) = hook.steps.get("packages/web:lint").unwrap() else {
            panic!("expected step");
        };
        assert_eq!(lint.name, "packages/web:lint");
        assert_eq!(lint.dir.as_deref(), Some("packages/web"));
        // sibling references are rewritten; unknown names are left alone
        assert_eq!(
            lint.depends,
            vec!["packages/web:fmt".to_string(), "external".to_string()]
        );
        assert_eq!(lint.env.get("FOO").map(String::as_str), Some("from-config"));

        let StepOrGroup::Step(fmt) = hook.steps.get("packages/web:fmt").unwrap() else {
            panic!("expected step");
        };
        assert_eq!(fmt.dir.as_deref(), Some("packages/web/nested"));
        // step env wins over subproject config env
        assert_eq!(fmt.env.get("FOO").map(String::as_str), Some("from-step"));
    }

    #[test]
    fn merge_subproject_scopes_skip_steps_to_the_subproject() {
        let mut root = Config {
            skip_steps: Some(vec!["root-step".to_string()]),
            ..Default::default()
        };
        let mut sub = Config {
            skip_steps: Some(vec![
                "lint".to_string(),
                "grouped".to_string(),
                "missing".to_string(),
            ]),
            ..Default::default()
        };
        let mut check = hook("check");
        check.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );
        check
            .steps
            .insert("fmt".to_string(), StepOrGroup::Step(Box::new(step("fmt"))));
        let group = crate::step_group::StepGroup {
            name: Some("grouped".to_string()),
            ..Default::default()
        };
        check
            .steps
            .insert("grouped".to_string(), StepOrGroup::Group(Box::new(group)));
        sub.hooks.insert("check".to_string(), check);

        root.merge_subproject("web", None, sub).unwrap();

        // Only the subproject's own steps are skipped, by scoped name; `fmt`
        // still runs, and a group or a name that matches nothing is dropped.
        // The root's own list is untouched until the user config is merged.
        assert_eq!(root.skip_steps, Some(vec!["root-step".to_string()]));
        assert_eq!(
            root.subproject_skip_steps,
            IndexSet::from(["web:lint".to_string()])
        );
        root.apply_subproject_skip_steps();
        assert_eq!(
            root.skip_steps,
            Some(vec!["root-step".to_string(), "web:lint".to_string()])
        );
    }

    #[test]
    fn merge_subproject_skip_steps_do_not_leak_to_other_subprojects() {
        let mut root = Config::default();
        for dir in ["a", "b"] {
            let mut sub = Config::default();
            if dir == "a" {
                sub.skip_steps = Some(vec!["lint".to_string()]);
            }
            let mut check = hook("check");
            check.steps.insert(
                "lint".to_string(),
                StepOrGroup::Step(Box::new(step("lint"))),
            );
            sub.hooks.insert("check".to_string(), check);
            root.merge_subproject(dir, None, sub).unwrap();
        }

        root.apply_subproject_skip_steps();
        assert_eq!(root.skip_steps, Some(vec!["a:lint".to_string()]));
    }

    #[test]
    fn subproject_skip_steps_do_not_displace_the_user_configs() {
        // The root sets no `skip_steps`, so the user config's apply; a
        // subproject's skip must add to them, not replace them.
        let mut root = Config::default();
        let mut sub = Config {
            skip_steps: Some(vec!["lint".to_string()]),
            ..Default::default()
        };
        let mut check = hook("check");
        check.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );
        sub.hooks.insert("check".to_string(), check);
        root.merge_subproject("web", None, sub).unwrap();

        let user = Config {
            skip_steps: Some(vec!["user-step".to_string()]),
            ..Default::default()
        };
        root.merge_from_hkrc(user).unwrap();
        root.apply_subproject_skip_steps();

        assert_eq!(
            root.skip_steps,
            Some(vec!["user-step".to_string(), "web:lint".to_string()])
        );
    }

    #[test]
    fn subproject_settings_with_no_effect_are_listed() {
        let sub = Config {
            fail_fast: Some(false),
            exclude: Some(Exclude::default()),
            jobs: Some(2),
            skip_steps: Some(vec!["lint".to_string()]),
            env: IndexMap::from([("FOO".to_string(), "bar".to_string())]),
            ..Default::default()
        };
        // `skip_steps` and `env` are honored, so they are not listed
        assert_eq!(
            sub.ignored_subproject_settings(),
            ["exclude", "fail_fast", "jobs"]
        );
        assert!(Config::default().ignored_subproject_settings().is_empty());
    }

    #[test]
    fn merge_subproject_materializes_top_level_steps() {
        let mut root = Config::default();
        let mut sub = Config::default();
        sub.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );

        root.merge_subproject("packages/web", None, sub).unwrap();

        for hook_name in ["check", "fix", "pre-commit"] {
            let StepOrGroup::Step(lint) = &root.hooks[hook_name].steps["packages/web:lint"] else {
                panic!("expected step");
            };
            assert_eq!(lint.dir.as_deref(), Some("packages/web"));
            assert!(root.implicit_default_hooks.contains(hook_name));
        }
        assert_eq!(root.hooks["check"].fix, Some(false));
        assert_eq!(root.hooks["check"].stage, None);
        assert_eq!(root.hooks["fix"].fix, Some(true));
        assert_eq!(root.hooks["fix"].stage, None);
        assert_eq!(root.hooks["pre-commit"].fix, Some(true));
        assert_eq!(root.hooks["pre-commit"].stage, None);
        assert_eq!(
            root.hooks["pre-commit"].stash,
            Some(crate::hook::StashSetting::Method(
                crate::git::StashMethod::Git
            ))
        );
    }

    #[test]
    fn subproject_hook_settings_are_ignored_before_root_hook_materialization() {
        let mut root = Config::default();
        root.steps.insert(
            "root".to_string(),
            StepOrGroup::Step(Box::new(step("root"))),
        );

        let mut sub = Config {
            path: PathBuf::from("packages/web/hk.pkl"),
            ..Default::default()
        };
        let mut sub_check = hook("check");
        sub_check.fix = Some(true);
        sub_check.stage = Some(true);
        sub_check.stash = Some(crate::hook::StashSetting::Method(
            crate::git::StashMethod::Git,
        ));
        sub_check.fail_on_fix = true;
        sub_check.report = Some("echo report".parse().unwrap());
        sub_check
            .steps
            .insert("sub".to_string(), StepOrGroup::Step(Box::new(step("sub"))));
        sub.hooks.insert("check".to_string(), sub_check);

        root.merge_subproject("packages/web", None, sub).unwrap();
        root.materialize_default_hooks().unwrap();

        let check = &root.hooks["check"];
        assert_eq!(check.fix, Some(false));
        assert_eq!(check.stage, None);
        assert_eq!(check.stash, None);
        assert!(!check.fail_on_fix);
        assert_eq!(check.report, None);
        assert!(check.steps.contains_key("root"));
        assert!(check.steps.contains_key("packages/web:sub"));
    }

    #[test]
    fn rematerializing_does_not_apply_root_hook_env_to_subproject_steps() {
        let mut root = Config::default();
        root.steps.insert(
            "root".to_string(),
            StepOrGroup::Step(Box::new(step("root"))),
        );
        let mut root_check = hook("check");
        root_check
            .env
            .insert("ROOT_ONLY".to_string(), "root".to_string());
        root.hooks.insert("check".to_string(), root_check);
        root.materialize_default_hooks().unwrap();

        let mut sub = Config::default();
        sub.env
            .insert("SUB_ONLY".to_string(), "subproject".to_string());
        sub.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );
        root.merge_subproject("packages/web", None, sub).unwrap();

        root.materialize_default_hooks().unwrap();

        let StepOrGroup::Step(lint) = &root.hooks["check"].steps["packages/web:lint"] else {
            panic!("expected step");
        };
        assert_eq!(
            lint.env.get("SUB_ONLY").map(String::as_str),
            Some("subproject")
        );
        assert!(!lint.env.contains_key("ROOT_ONLY"));
    }

    #[test]
    fn merge_subproject_scopes_dirs_under_root_offset_but_not_names() {
        // This test copies a case where a config comes from a subdirectory
        // search (e.g. found by walking up from `packages/web/`), and this
        // config also has `subprojects = ["api"]`.
        // The merged step's directory must be relative to the work tree root
        // (`packages/web/api`).
        // The merged step's name must stay relative to the subproject config
        // that declared it (`api:lint`). The name must not use the full
        // nested path.
        let mut root = Config::default();
        let mut sub = Config::default();
        let mut hook = hook("check");
        hook.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );
        sub.hooks.insert("check".to_string(), hook);

        root.merge_subproject("api", Some("packages/web"), sub)
            .unwrap();

        let hook = root.hooks.get("check").unwrap();
        let StepOrGroup::Step(lint) = hook.steps.get("api:lint").unwrap() else {
            panic!("expected step");
        };
        assert_eq!(lint.name, "api:lint");
        assert_eq!(lint.dir.as_deref(), Some("packages/web/api"));
    }

    #[test]
    fn merge_subproject_scopes_groups() {
        let mut root = Config::default();
        root.hooks.insert("check".to_string(), hook("check"));

        let mut sub = Config::default();
        let mut sub_hook = hook("check");
        let mut group = StepGroup {
            name: Some("build".to_string()),
            dir: Some("ui".to_string()),
            ..Default::default()
        };
        let ts = Step {
            dir: Some("ui".to_string()), // as propagated by group.init
            ..step("ts")
        };
        let tsc = Step {
            depends: vec!["ts".to_string()],
            ..step("tsc")
        };
        group.steps.insert("ts".to_string(), ts);
        group.steps.insert("tsc".to_string(), tsc);
        sub_hook
            .steps
            .insert("build".to_string(), StepOrGroup::Group(Box::new(group)));
        sub.hooks.insert("check".to_string(), sub_hook);

        root.merge_subproject("sub", None, sub).unwrap();

        let hook = root.hooks.get("check").unwrap();
        let StepOrGroup::Group(group) = hook.steps.get("sub:build").unwrap() else {
            panic!("expected group");
        };
        assert_eq!(group.name.as_deref(), Some("sub:build"));
        assert_eq!(group.dir.as_deref(), Some("sub/ui"));
        let ts = group.steps.get("ts").unwrap();
        assert_eq!(ts.name, "ts");
        assert_eq!(ts.dir.as_deref(), Some("sub/ui"));
        // Group child names are NOT prefixed, and hk builds a per-group
        // dependency tracker keyed by those child names, so intra-group
        // `depends` must stay unprefixed to keep resolving after merge.
        let tsc = group.steps.get("tsc").unwrap();
        assert_eq!(tsc.depends, vec!["ts".to_string()]);
    }

    #[test]
    fn merge_subproject_duplicate_name_errors() {
        let mut root = Config::default();
        let mut root_hook = hook("check");
        root_hook.steps.insert(
            "sub:lint".to_string(),
            StepOrGroup::Step(Box::new(step("sub:lint"))),
        );
        root.hooks.insert("check".to_string(), root_hook);

        let mut sub = Config::default();
        let mut sub_hook = hook("check");
        sub_hook.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );
        sub.hooks.insert("check".to_string(), sub_hook);

        let err = root.merge_subproject("sub", None, sub).unwrap_err();
        assert!(err.to_string().contains("duplicate step name 'sub:lint'"));
    }

    #[test]
    fn merge_subproject_ignores_disabled_hooks() {
        let mut root = Config::default();
        let mut sub = Config::default();
        let mut disabled = hook("pre-commit");
        disabled.enabled = false;
        disabled.steps.insert(
            "lint".to_string(),
            StepOrGroup::Step(Box::new(step("lint"))),
        );
        sub.hooks.insert("pre-commit".to_string(), disabled);

        root.merge_subproject("sub", None, sub).unwrap();

        assert!(!root.hooks.contains_key("pre-commit"));
    }

    #[test]
    fn join_subdir_handles_nested_and_empty() {
        assert_eq!(Config::join_subdir("sub", None), "sub");
        assert_eq!(Config::join_subdir("sub", Some("")), "sub");
        assert_eq!(Config::join_subdir("sub", Some(".")), "sub");
        assert_eq!(Config::join_subdir("sub", Some("ui")), "sub/ui");
    }

    #[test]
    fn project_root_of_handles_config_directory() {
        assert_eq!(
            Config::project_root_of(Path::new("/repo/hk.pkl")),
            PathBuf::from("/repo")
        );
        assert_eq!(
            Config::project_root_of(Path::new("/repo/.config/hk.pkl")),
            PathBuf::from("/repo")
        );
        assert_eq!(
            Config::project_root_of(Path::new("hk.pkl")),
            PathBuf::from(".")
        );
        assert_eq!(
            Config::project_root_of(Path::new(".config/hk.pkl")),
            PathBuf::from(".")
        );
    }

    #[test]
    fn discover_subprojects_literal_and_glob() {
        let base = std::env::temp_dir().join(format!(
            "hk-test-discover-subprojects-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        for dir in [
            "sub",
            "packages/a",
            "packages/b",
            "packages/.hidden",
            "node_modules/pkg",
        ] {
            std::fs::create_dir_all(base.join(dir)).unwrap();
        }
        for config in [
            "sub/hk.pkl",
            "packages/a/hk.pkl",
            "packages/.hidden/hk.pkl",
            "node_modules/pkg/hk.pkl",
        ] {
            std::fs::write(base.join(config), "").unwrap();
        }

        let found = Config::discover_subprojects(
            &base,
            &["sub".to_string(), "packages/*".to_string()],
            true,
        )
        .unwrap();
        let dirs = found.iter().map(|(d, _)| d.as_str()).collect::<Vec<_>>();
        // packages/b has no config, hidden dirs and node_modules are skipped
        assert_eq!(dirs, vec!["sub", "packages/a"]);
        assert_eq!(found[0].1, base.join("sub/hk.pkl"));

        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn collect_import_uris_reads_declaration_and_expression_glob_imports() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hk.pkl");
        std::fs::write(
            &path,
            concat!(
                "amends \"./base.pkl\"\n",
                "import \"package://example.com/pkg@1.0.0#/Builtins.pkl\"\n",
                "import \"./other.pkl\"\n",
                "import* \"generated/*.pkl\" as generated\n",
                "local extra = import*(\"extra/**/*.pkl\")\n",
                "import* \"optional.pkl\" as optional\n",
            ),
        )
        .unwrap();

        let uri = |uri: &str, glob| ImportUri {
            uri: uri.to_string(),
            glob,
        };
        assert_eq!(
            Config::collect_import_uris(&path).unwrap(),
            [
                uri("./base.pkl", false),
                uri("package://example.com/pkg@1.0.0#/Builtins.pkl", false),
                uri("./other.pkl", false),
                uri("generated/*.pkl", true),
                uri("extra/**/*.pkl", true),
                uri("optional.pkl", true),
            ]
        );
    }

    #[test]
    fn import_star_without_wildcard_tracks_file_appearing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("hk.pkl");
        std::fs::write(&root, "import* \"extra.pkl\" as extra\n").unwrap();

        let globs = Config::collect_glob_imports(&root, &IndexSet::new());
        assert_eq!(
            globs,
            [GlobImport {
                base: dir.path().to_path_buf(),
                pattern: "extra.pkl".to_string(),
            }]
        );
        let a = analysis(&root, &[], globs);
        assert!(a.glob_matches.is_empty());
        assert!(!a.is_stale(&root));

        std::fs::write(dir.path().join("extra.pkl"), "").unwrap();
        assert!(a.is_stale(&root));
    }

    /// Build an analysis describing `root` plus `local_paths` as they are on
    /// disk right now, the way a fresh `analyze_imports` would record them.
    fn analysis(root: &Path, local_paths: &[PathBuf], globs: Vec<GlobImport>) -> ImportAnalysis {
        let mut local_paths: IndexSet<PathBuf> = local_paths.iter().cloned().collect();
        let glob_matches = Config::expand_glob_imports(&globs);
        local_paths.extend(glob_matches.iter().cloned());
        ImportAnalysis {
            sources_digest: Config::sources_digest(root, &local_paths),
            local_paths,
            has_untracked_imports: false,
            glob_imports: globs,
            glob_matches,
            env_names: BTreeSet::new(),
            git_branches: BTreeSet::new(),
            read_files: BTreeSet::new(),
            read_globs: BTreeSet::new(),
        }
    }

    #[test]
    fn is_stale_tracks_glob_matches_appearing_and_disappearing() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("hk.pkl");
        std::fs::write(&root, "").unwrap();
        let generated = dir.path().join("generated");
        std::fs::create_dir(&generated).unwrap();
        std::fs::write(generated.join("one.pkl"), "").unwrap();

        let glob = GlobImport {
            base: dir.path().to_path_buf(),
            pattern: "generated/*.pkl".to_string(),
        };
        let mut a = analysis(&root, &[], vec![glob]);
        assert_eq!(a.glob_matches.len(), 1);
        assert!(!a.is_stale(&root));

        std::fs::write(generated.join("two.pkl"), "").unwrap();
        assert!(a.is_stale(&root));

        a = analysis(&root, &[], a.glob_imports);
        assert!(!a.is_stale(&root));

        // A file that does not match the pattern is ignored.
        std::fs::write(generated.join("three.txt"), "").unwrap();
        assert!(!a.is_stale(&root));

        std::fs::remove_file(generated.join("two.pkl")).unwrap();
        assert!(a.is_stale(&root));
    }

    #[test]
    fn is_stale_tracks_edits_to_transitive_sources() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("hk.pkl");
        let other = dir.path().join("other.pkl");
        std::fs::write(&root, "import \"./other.pkl\"\n").unwrap();
        std::fs::write(&other, "STEPS = 1\n").unwrap();

        let a = analysis(&root, std::slice::from_ref(&other), vec![]);
        assert!(!a.is_stale(&root));

        // An imported module that edits its own imports — here gaining a glob
        // the analysis never recorded — must re-run the walk.
        std::fs::write(&other, "import* \"generated/*.pkl\" as g\n").unwrap();
        assert!(a.is_stale(&root));

        // So must the root, and a source disappearing entirely.
        let a = analysis(&root, std::slice::from_ref(&other), vec![]);
        std::fs::write(&root, "import \"./other.pkl\"\n// changed\n").unwrap();
        assert!(a.is_stale(&root));

        let a = analysis(&root, std::slice::from_ref(&other), vec![]);
        std::fs::remove_file(&other).unwrap();
        assert!(a.is_stale(&root));
    }

    #[test]
    fn unchanged_analysis_without_glob_imports_is_not_stale() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("hk.pkl");
        std::fs::write(&root, "amends \"./base.pkl\"\n").unwrap();

        let a = analysis(&root, &[], vec![]);
        assert!(!a.is_stale(&root));
    }

    #[test]
    fn eval_pklr_reports_env_values_read_including_misses() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("env.pkl");
        let unset = format!("HK_TEST_UNSET_{}", std::process::id());
        std::fs::write(
            &path,
            format!("path = read(\"env:PATH\")\nmissing = read?(\"env:{unset}\")\n"),
        )
        .unwrap();

        let (_, reads): (serde_json::Value, _) = eval_pklr(&path).unwrap();
        assert_eq!(
            reads.env,
            BTreeMap::from([
                (unset, None),
                ("PATH".to_string(), std::env::var("PATH").ok()),
            ])
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn synchronous_pklr_work_yields_the_tokio_worker() {
        assert_eq!(run_pklr_blocking(|| Ok::<_, pklr::Error>(42)).unwrap(), 42);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn current_thread_runtime_rejects_http_pkl_evaluation_without_blocking_server() {
        use tokio::io::AsyncWriteExt;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let mut server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            socket
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\nvalue = 1\n")
                .await
                .unwrap();
        });
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hk.pkl");
        std::fs::write(&path, format!("amends \"http://{addr}/Config.pkl\"\n")).unwrap();

        let error = eval_pklr::<serde_json::Value>(&path).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("requires a multi-thread Tokio runtime")
        );
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(100), &mut server)
                .await
                .is_err()
        );
        server.abort();
    }

    #[test]
    fn relative_module_path_points_at_the_shared_file() {
        let dir = Path::new("/repo/.config");
        assert_eq!(
            relative_module_path(dir, Path::new("/repo/hk.pkl")),
            "../hk.pkl"
        );
        assert_eq!(
            relative_module_path(dir, Path::new("/repo/.config/hk.pkl")),
            "./hk.pkl"
        );
        let root = Path::new("/repo");
        assert_eq!(
            relative_module_path(root, Path::new("/repo/hk.pkl")),
            "./hk.pkl"
        );
        assert_eq!(
            relative_module_path(root, Path::new("/repo/.config/hk.pkl")),
            "./.config/hk.pkl"
        );
    }

    #[test]
    fn file_uri_amends_reach_the_shared_config() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("hk.pkl");
        std::fs::write(&shared, "amends \"pkl/Config.pkl\"\n").unwrap();
        let local = dir.path().join("hk.local.pkl");
        std::fs::write(&local, format!("amends \"file://{}\"\n", shared.display())).unwrap();
        let other = dir.path().join("other.pkl");
        std::fs::write(&other, "amends \"https://example.com/hk.pkl\"\n").unwrap();
        let shared = [shared];
        if cfg!(unix) {
            assert!(amends_chain_reaches(&local, &shared));
        }
        assert!(!amends_chain_reaches(&other, &shared));
    }

    #[test]
    fn only_amends_declarations_reach_the_shared_config() {
        let dir = tempfile::tempdir().unwrap();
        let shared = dir.path().join("hk.pkl");
        std::fs::write(&shared, "amends \"pkl/Config.pkl\"\n").unwrap();
        let amending = dir.path().join("a.pkl");
        std::fs::write(&amending, "amends \"./hk.pkl\"\n").unwrap();
        let chained = dir.path().join("b.pkl");
        std::fs::write(&chained, "amends \"./a.pkl\"\n").unwrap();
        let importing = dir.path().join("c.pkl");
        std::fs::write(
            &importing,
            "amends \"pkl/Config.pkl\"\nimport \"./hk.pkl\" as S\n",
        )
        .unwrap();
        let shared = [shared];
        assert!(amends_chain_reaches(&amending, &shared));
        assert!(amends_chain_reaches(&chained, &shared));
        assert!(!amends_chain_reaches(&importing, &shared));
    }

    #[test]
    fn env_cache_key_distinguishes_values_and_unset_from_empty() {
        let key = |value: Option<&str>| {
            env_cache_key(&BTreeMap::from([(
                "HK_TEST_VAR".to_string(),
                value.map(String::from),
            )]))
        };
        assert_eq!(key(Some("a")), key(Some("a")));
        assert_ne!(key(Some("a")), key(Some("b")));
        assert_ne!(key(None), key(Some("")));
    }
}
