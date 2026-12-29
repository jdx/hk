use crate::{Result, config::Config, git::Git, settings::Settings, tera::Context};
use std::path::PathBuf;

#[derive(usage_rs::Args, Clone)]
pub(crate) struct HookOptions {
    /// Run on specific files
    #[usage(
        arg,
        value_hint = ValueHint::FilePath,
        conflicts("--all", "--files0-from", "--pr", "--staged", "--unstaged")
    )]
    pub files: Option<Vec<PathBuf>>,
    /// Select all tracked and eligible untracked files, then apply step filters
    #[usage(short, long, conflicts("--staged", "--unstaged"))]
    pub all: bool,
    /// Run check command instead of fix command
    #[usage(short, long, overrides = "--fix")]
    pub check: bool,
    /// Exclude files that otherwise would have been selected
    #[usage(short, long, value_hint = ValueHint::FilePath)]
    pub exclude: Option<Vec<String>>,
    /// Run fix commands instead of check commands for this invocation
    #[usage(short, long, overrides = "--check")]
    pub fix: bool,
    /// Run on files that match these glob patterns
    #[usage(short, long, value_hint = ValueHint::FilePath)]
    pub glob: Option<Vec<String>>,
    /// Output the plan as JSON when combined with --plan or --why
    #[usage(short = 'J', long)]
    pub json: bool,
    /// Print the plan instead of running the hook
    #[usage(short = 'P', long)]
    pub plan: bool,
    /// Run only specific step(s)
    #[usage(short = 'S', long)]
    pub step: Vec<String>,
    /// Show detailed reasons for inclusion/exclusion. Pass a step name to focus on one step, or omit the value to show reasons for all steps. Implies --plan.
    #[usage(short = 'W', long, value_name = "STEP", default_missing = "")]
    pub why: Option<String>,
    /// Abort on first failure
    #[usage(long, overrides = "--no-fail-fast")]
    pub fail_fast: bool,
    /// Read the exact file list from a NUL-delimited file, or from stdin with `-` (except hooks that reserve stdin)
    #[usage(
        long,
        value_name = "PATH",
        value_hint = ValueHint::FilePath,
        conflicts("--all", "--from-ref", "--glob", "--pr", "--staged", "--to-ref", "--unstaged")
    )]
    pub files0_from: Option<PathBuf>,
    /// Select human or machine-readable execution output
    #[usage(long, value_enum)]
    pub format: Option<crate::structured_output::OutputFormat>,
    /// Invoked by an installed git hook — gracefully exit 0 when no hk.pkl is
    /// present or the event isn't defined. Set automatically by `hk install`.
    #[usage(long, hide)]
    pub from_hook: bool,
    /// Select files changed since this reference; optionally pair with --to-ref
    #[usage(long)]
    pub from_ref: Option<String>,
    /// Print GitHub Actions annotations for findings and failed steps, and append a job summary to $GITHUB_STEP_SUMMARY when it is set to a nonempty path and has room under GitHub's size limit. On by default in GitHub Actions, except with JSON output and in installed git hooks
    #[usage(long, overrides = "--no-github-annotations")]
    pub github_annotations: bool,
    /// Write normalized diagnostics as a GitLab Code Quality report
    #[usage(long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub gitlab_code_quality: Option<PathBuf>,
    /// Write step results as a JUnit XML report
    #[usage(long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub junit_xml: Option<PathBuf>,
    /// Continue on failures (opposite of --fail-fast)
    #[usage(long, overrides = "--fail-fast")]
    pub no_fail_fast: bool,
    /// Do not print GitHub Actions annotations or write a job summary
    #[usage(long, overrides = "--github-annotations")]
    pub no_github_annotations: bool,
    /// Disable auto-staging of fixed files
    #[usage(long, overrides = "--stage")]
    pub no_stage: bool,
    /// Check only files changed in the current PR/branch (shortcut for --from-ref DEFAULT_BRANCH --to-ref HEAD)
    #[usage(long, conflicts("--all", "--from-ref", "--glob", "--to-ref"))]
    pub pr: bool,
    /// Reject commands with unknown or destructive effects before execution
    #[usage(long)]
    pub safe: bool,
    /// Experimental: run commands declared `read` in an OS sandbox that refuses writes outside their temp
    /// directory, `sandbox_writable`, and (on Linux) /dev/shm, and network access unless `sandbox_network` is set.
    /// See https://hk.jdx.dev/security#sandbox for what each platform enforces
    #[usage(long)]
    pub sandbox: bool,
    /// Write normalized diagnostics as SARIF
    #[usage(long, value_name = "PATH", value_hint = ValueHint::FilePath)]
    pub sarif: Option<PathBuf>,
    /// Skip specific step(s)
    #[usage(long, value_name = "STEP")]
    pub skip_step: Vec<String>,
    /// Enable auto-staging of fixed files
    #[usage(long, overrides = "--no-stage")]
    pub stage: bool,
    /// Run on staged files only without stashing unstaged changes
    #[usage(
        long,
        conflicts(
            "--all",
            "--from-ref",
            "--glob",
            "--pr",
            "--stash",
            "--to-ref",
            "--unstaged"
        )
    )]
    pub staged: bool,
    /// Stash method to use for git hooks
    #[usage(long, choices("git", "patch-file", "none"))]
    pub stash: Option<String>,
    /// Display statistics about files matching each step
    #[usage(long)]
    pub stats: bool,
    /// End reference for comparison with --from-ref
    #[usage(long)]
    pub to_ref: Option<String>,
    /// Run on unstaged and untracked files only (excludes staged files),
    /// without stashing. Useful for linting files an agent just changed.
    #[usage(
        long,
        conflicts(
            "--all",
            "--from-ref",
            "--glob",
            "--pr",
            "--stash",
            "--to-ref",
            "--staged"
        )
    )]
    pub unstaged: bool,
    /// Prefilled tera context
    #[usage(skip)]
    pub tctx: Context,
    /// Hook-specific variables, such as Git hook arguments, exposed to both
    /// command templates and condition expressions
    #[usage(skip)]
    pub hook_vars: indexmap::IndexMap<String, serde_json::Value>,
    /// Regexes from the top-level `exclude` config, matched against
    /// repo-relative paths. Glob excludes arrive through `Settings::exclude`.
    #[usage(skip)]
    pub exclude_regexes: Vec<String>,
    /// Every `(from, to)` range of a `pre-push` that updates more than one
    /// ref. Files are selected from all of them; `from_ref`/`to_ref` hold the
    /// first. Empty for a run with a single range or none.
    #[usage(skip)]
    pub ref_ranges: Vec<(String, String)>,
    /// What this run does with the findings baseline; set by `hk check`'s
    /// baseline flags. Other commands use the baseline as it is.
    #[usage(skip)]
    pub baseline_mode: crate::baseline::Mode,
}

/// What the command line says about GitHub Actions annotations. Kept apart from
/// the answer, because the CLI records it before settings can load.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct AnnotationRequest {
    /// `--github-annotations` or `--no-github-annotations`.
    flag: Option<bool>,
    from_hook: bool,
}

impl AnnotationRequest {
    pub(crate) fn from_options(opts: &HookOptions) -> Self {
        let flag = if opts.github_annotations {
            Some(true)
        } else if opts.no_github_annotations {
            Some(false)
        } else {
            None
        };
        Self {
            flag,
            from_hook: opts.from_hook,
        }
    }

    /// The flag, else the `github_annotations` setting, else on in GitHub
    /// Actions.
    pub(crate) fn enabled(&self, format: crate::structured_output::OutputFormat) -> bool {
        self.flag
            .or_else(Settings::github_annotations_setting)
            .unwrap_or_else(|| {
                Self::on_by_default(
                    std::env::var("GITHUB_ACTIONS").is_ok_and(|value| value == "true"),
                    self.from_hook,
                    format,
                )
            })
    }

    /// A git hook may run for every commit a workflow makes, and a program
    /// reading JSON handles the findings itself, so neither is annotated
    /// unless asked.
    fn on_by_default(
        github_actions: bool,
        from_hook: bool,
        format: crate::structured_output::OutputFormat,
    ) -> bool {
        github_actions && !from_hook && format == crate::structured_output::OutputFormat::Human
    }
}

impl HookOptions {
    /// Expose a hook-specific variable to command templates and conditions.
    pub(crate) fn insert_hook_var<T: serde::Serialize + ?Sized>(&mut self, key: &str, val: &T) {
        self.tctx.insert(key, val);
        if let Ok(val) = serde_json::to_value(val) {
            self.hook_vars.insert(key.to_string(), val);
        }
    }

    /// Hook variables plus `from_ref`/`to_ref`, empty when the run has no range.
    /// `to_ref` is `HEAD` when only `from_ref` is set.
    pub(crate) fn hook_vars_with_refs(&self) -> indexmap::IndexMap<String, serde_json::Value> {
        let mut vars = self.hook_vars.clone();
        // A range with only a start ends at HEAD, as `files_between_refs` does.
        let to_ref = self
            .to_ref
            .as_deref()
            .or(self.from_ref.is_some().then_some("HEAD"));
        for (key, val) in [("from_ref", self.from_ref.as_deref()), ("to_ref", to_ref)] {
            vars.insert(key.to_string(), serde_json::Value::from(val.unwrap_or("")));
        }
        vars
    }

    fn validate(&self) -> Result<()> {
        if self.staged && self.stash.is_some() {
            return Err(jdx_err::err!(
                "argument '--staged' cannot be used with '--stash <STASH>'"
            ));
        }
        if self.unstaged && self.stash.is_some() {
            return Err(jdx_err::err!(
                "argument '--unstaged' cannot be used with '--stash <STASH>'"
            ));
        }
        Ok(())
    }

    pub(crate) fn reads_file_list_from_stdin(&self) -> bool {
        self.files0_from.as_deref() == Some(std::path::Path::new("-"))
    }

    fn load_files0(&mut self) -> Result<()> {
        use std::io::Read;

        let Some(source) = self.files0_from.take() else {
            return Ok(());
        };
        let mut bytes = Vec::new();
        if source == std::path::Path::new("-") {
            std::io::stdin().read_to_end(&mut bytes)?;
        } else {
            std::fs::File::open(&source)?.read_to_end(&mut bytes)?;
        }

        let mut files = Vec::new();
        for raw in bytes.split(|byte| *byte == 0) {
            if raw.is_empty() {
                continue;
            }
            #[cfg(unix)]
            let path = {
                use std::os::unix::ffi::OsStringExt;
                std::str::from_utf8(raw).map_err(|_| {
                    jdx_err::err!("--files0-from contains a path that is not valid UTF-8")
                })?;
                PathBuf::from(std::ffi::OsString::from_vec(raw.to_vec()))
            };
            #[cfg(not(unix))]
            let path = PathBuf::from(String::from_utf8(raw.to_vec()).map_err(|_| {
                jdx_err::err!("--files0-from contains a path that is not valid UTF-8")
            })?);
            files.push(path);
        }
        self.files = Some(files);
        Ok(())
    }

    /// hk runs from the repository root, but file arguments are written relative
    /// to the directory the user invoked it from. Rewrite them as repo-relative
    /// paths before the working directory changes.
    fn resolve_file_args(&mut self) {
        let Some(files) = &mut self.files else {
            return;
        };
        let Ok(cwd) = std::env::current_dir() else {
            return;
        };
        let root = crate::git_util::find_work_tree_root();
        let canonical_root = root.canonicalize().ok();
        for file in files.iter_mut() {
            let joined = cwd.join(&*file);
            let has_parent_dir = file
                .components()
                .any(|c| c == std::path::Component::ParentDir);
            // `..` after a symlinked directory leaves the symlink's target, so
            // resolve the parent on disk. The file name is kept so a symlinked
            // file still matches by its own path.
            let on_disk = has_parent_dir
                .then(|| {
                    // An argument ending in `..` (`sub/..`) has no file name to keep.
                    let Some(name) = joined.file_name() else {
                        return joined.canonicalize().ok();
                    };
                    Some(joined.parent()?.canonicalize().ok()?.join(name))
                })
                .flatten();
            let abs = match on_disk {
                Some(p) => p,
                // A `..` that cannot be resolved on disk is kept as written:
                // collapsing it lexically could select a different file.
                None if has_parent_dir => joined,
                None => crate::hook::normalize_lexically(&joined),
            };
            // The work tree may be spelled through a symlink (`GIT_WORK_TREE`),
            // while on-disk resolution yields the canonical spelling.
            let rel = abs.strip_prefix(&root).ok().or_else(|| {
                canonical_root
                    .as_deref()
                    .and_then(|r| abs.strip_prefix(r).ok())
            });
            *file = match rel {
                Some(rel) if rel.as_os_str().is_empty() => PathBuf::from("."),
                Some(rel) => crate::hook::with_forward_slashes(rel.to_path_buf()),
                None => abs,
            };
        }
    }

    pub fn should_stage(&self) -> Option<bool> {
        if self.stage {
            Some(true)
        } else if self.no_stage {
            Some(false)
        } else {
            None
        }
    }

    /// Whether to print GitHub Actions annotations and write a job summary.
    pub(crate) fn github_annotations(&self) -> bool {
        AnnotationRequest::from_options(self).enabled(Settings::cli_output_format())
    }

    /// The branch `--pr` compares against: the config's `default_branch`, else
    /// the repository's default branch, else `main`.
    pub(crate) fn pr_base_ref(config: &Config) -> Result<String> {
        let repo = Git::new()?;
        Ok(config
            .default_branch
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| repo.default_branch().unwrap_or_else(|_| "main".to_string())))
    }

    /// `--json` only has meaning with `--plan`/`--why`, or as trace output.
    pub(crate) fn validate_json(&self) -> Result<()> {
        if self.json
            && !self.plan
            && self.why.is_none()
            && !Settings::cli_trace()
            && !*crate::env::HK_JSON
            && !matches!(*crate::env::HK_TRACE, crate::env::TraceMode::Json)
        {
            return Err(jdx_err::err!("--json requires --plan or --why"));
        }
        Ok(())
    }

    pub(crate) async fn run(mut self, name: &str) -> Result<()> {
        self.validate()?;
        self.load_files0()?;
        self.resolve_file_args();
        // Under `--from-hook`, short-circuit *before* loading the config. A
        // broken user-global config shouldn't fail every `git commit` in a
        // repo that doesn't use hk — which is the main risk under
        // `hk install --global`. Legacy project configs deliberately count as
        // present so Config::get can report their v2 migration error.
        if self.from_hook && !Config::project_config_exists() {
            log::debug!("no hk config found for {name}, skipping (--from-hook)");
            crate::structured_output::emit_noop_run(
                Settings::cli_output_format(),
                name,
                chrono::Utc::now().to_rfc3339(),
                0,
                vec![],
                "no project configuration found for installed hook",
                crate::structured_output::ReportPaths::from_options(&self),
            )?;
            return Ok(());
        }
        let config = Config::get()?;
        if let Some(exclude) = &config.exclude {
            self.exclude_regexes = exclude.regexes.clone();
        }
        if self.pr {
            self.from_ref = Some(Self::pr_base_ref(&config)?);
            self.to_ref = Some("HEAD".to_string());
            // `--pr` is one range, replacing any a multi-ref pre-push found.
            self.ref_ranges.clear();
        }
        // Validate --json. Skip when the user passed --trace (or has
        // HK_TRACE/HK_JSON set) — in that case the global --json flag
        // controls trace output and legitimately populates this field too.
        self.validate_json()?;
        match config.hooks.get(name) {
            Some(hook) => {
                if !hook.enabled {
                    warn!("hook '{name}' is disabled by hooks[\"{name}\"].enabled = false");
                    crate::structured_output::emit_noop_run(
                        Settings::cli_output_format(),
                        name,
                        chrono::Utc::now().to_rfc3339(),
                        0,
                        vec![],
                        "hook disabled by configuration",
                        crate::structured_output::ReportPaths::from_options(&self),
                    )?;
                    return Ok(());
                }
                if self.stats {
                    hook.stats(self, name).await?;
                } else if self.plan || self.why.is_some() {
                    hook.plan(self).await?;
                } else {
                    hook.run(self).await?;
                }
                Ok(())
            }
            None => {
                if self.from_hook {
                    log::debug!(
                        "hook '{name}' not defined in {}, skipping (--from-hook)",
                        config.path.display()
                    );
                    crate::structured_output::emit_noop_run(
                        Settings::cli_output_format(),
                        name,
                        chrono::Utc::now().to_rfc3339(),
                        0,
                        vec![],
                        "hook not defined in project configuration",
                        crate::structured_output::ReportPaths::from_options(&self),
                    )?;
                    return Ok(());
                }
                let hook_names: Vec<&str> = config.hooks.keys().map(|s| s.as_str()).collect();
                let msg = if hook_names.is_empty() && !config.project_config_loaded {
                    format!(
                        "Hook '{name}' not found: no hk.pkl in this directory or any parent. Run `hk init` to create one."
                    )
                } else if hook_names.is_empty() {
                    format!(
                        "Hook '{name}' not found: {} defines no steps or hooks. Add steps to it (see https://hk.jdx.dev/configuration) or re-run `hk init --force` to detect linters.",
                        config.path.display()
                    )
                } else if let Some(suggestion) = xx::suggest::did_you_mean(name, &hook_names) {
                    format!(
                        "Hook '{name}' not found. {suggestion} Defined hooks: {}",
                        hook_names.join(", ")
                    )
                } else {
                    format!(
                        "Hook '{name}' not found. Defined hooks: {}",
                        hook_names.join(", ")
                    )
                };
                Err(jdx_err::err!("{}", msg))
            }
        }
    }
}
