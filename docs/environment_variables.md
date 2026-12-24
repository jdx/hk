---
outline: [2, 2]
description: Configure hk with environment variables for files, profiles, execution, logging, Pkl evaluation, and stashing.
---

# Environment variables

Use environment variables for a single invocation or an environment-wide preference. Runtime settings generally override Git and Pkl settings; CLI flags take precedence. See [configuration precedence](/configuration#configuration-precedence).

Boolean settings accept `1`/`true` and `0`/`false`. List settings use commas. Set hk’s variables in the environment that launches hk; hook and step `env` blocks are for child commands.

Common overrides:

```sh
HK_PROFILE=slow hk check --all
HK_SKIP_STEPS=eslint hk check
HK_LOG=debug hk run pre-commit
```

## `HK` {#hk}

**Type:** boolean · **Default:** enabled in installed launchers

Set `HK=0` to bypass hk’s installed Git hook launcher for one command, for example `HK=0 git commit`. This is handled by the launcher, not by every direct hk invocation.

## `HK_BASELINE` {#hk-baseline}

**Type:** path · **Default:** `hk-baseline.json`

The [findings baseline](/configuration#baselines), relative to the repository root. While the file exists, check runs fail only on findings that are not in it; without it every finding counts. Also set by `baseline` in `hk.pkl` or `hk.baseline` in Git config.

## `HK_CACHE` {#hk-cache}

**Type:** boolean · **Default:** true in release builds; false in debug builds

Enable or disable the evaluated-configuration cache. Use `HK_CACHE=0 hk validate` when diagnosing stale configuration, or `hk cache clear` to remove hk’s cache.

## `HK_CACHE_DIR` {#hk-cache-dir}

**Type:** path · **Default:** platform cache directory plus `hk`

Directory for cached configuration and other cache files. On Linux this is typically `~/.cache/hk`; on macOS it is typically `~/Library/Caches/hk`. Modules fetched from Git repositories are kept in its `git` directory; see [Git repository](/configuration#share-git-cache).

## `HK_CHECK` {#hk-check}

**Type:** boolean · **Default:** false

Request check commands instead of fix commands. This setting wins when both `HK_CHECK` and `HK_FIX` are enabled; explicit `--check` and `--fix` flags take precedence. Check commands should leave files unchanged, but hk does not enforce that convention.

## `HK_CHECK_FIRST` {#hk-check-first}

**Type:** boolean · **Default:** true

Allow steps to run their check before fixing and skip the fix when the check passes. Steps do this when they set `check_first = true` (and another step writes the same files), and always when their `check` and `fix` are the same command, as in steps migrated from pre-commit. Setting this to `false` turns it off for both; such a migrated fixer then fails whenever it fixes something, because it exits 1 after fixing.

Some steps check first regardless of this setting, because fixing or staging depends on it: a step with `check_diff` in fix mode applies the diff instead of running `fix`, and in a hook that stages its fixes, a step with `check_diff` or `check_list_files` lists the files it would change so only those are fixed and staged. With the default `stage`, that happens only when one of the step's files has unstaged changes that hk didn't stash.

## `HK_CONFIG_DIR` {#hk-config-dir}

**Type:** path · **Default:** `$XDG_CONFIG_HOME/hk` or `~/.config/hk`

Directory containing the user `config.pkl`. See [user configuration](/configuration#hkrc) for discovery and legacy paths.

## `HK_DISPLAY_SKIP_REASONS` {#hk-display-skip-reasons}

**Type:** comma-separated strings · **Default:** `profile-not-enabled`

Select skip reasons to display. Use `hk check --why <step>` for a detailed explanation of a particular step’s selection.

## `HK_EXCLUDE` {#hk-exclude}

**Type:** comma-separated patterns · **Default:** empty

Exclude files or directories from processing. These patterns combine with exclusions from other sources. Example: `HK_EXCLUDE='node_modules,dist,**/*.min.js' hk check --all`.

## `HK_FAIL_FAST` {#hk-fail-fast}

**Type:** boolean · **Default:** true

Stop remaining work after a failure. Use `HK_FAIL_FAST=0 hk check --all` or `--no-fail-fast` to collect failures from remaining steps.

## `HK_FILE` {#hk-file}

**Type:** path · **Default:** automatic project config discovery

Select a specific Pkl configuration instead of searching for `hk.local.pkl` or `hk.pkl`. Example: `HK_FILE=./config/ci.pkl hk check --all`.

## `HK_FIX` {#hk-fix}

**Type:** boolean · **Default:** true

Permit fix mode when the hook requests it. Setting this to `false` disables configured fixes unless an explicit fix flag overrides it. A value of `true` does not make a normal `hk check` run fixes. `HK_CHECK=1` takes precedence when both settings are enabled.

## `HK_GITHUB_ANNOTATIONS` {#hk-github-annotations}

**Type:** boolean · **Default:** on in GitHub Actions, otherwise off

Report findings as GitHub Actions annotations and write a job summary. Set `HK_GITHUB_ANNOTATIONS=0` to turn off what hk does by itself in GitHub Actions. See [Report findings in GitHub Actions](/ci#report-findings-in-github-actions).

## `HK_HIDE_WARNINGS` {#hk-hide-warnings}

**Type:** comma-separated tags · **Default:** empty

Suppress named warning categories, such as `missing-profiles` or `local-config-replaces-shared`. Suppressed tags combine across configuration sources.

## `HK_HIDE_WHEN_DONE` {#hk-hide-when-done}

**Type:** boolean · **Default:** false

Hide progress output after a successful hook finishes. Failed runs keep their diagnostics. Takes precedence over a hook's `hide_when_done` setting in `hk.pkl`.

## `HK_JOBS` {#hk-jobs}

**Type:** nonnegative integer · **Default:** 0 (detect CPU count)

Limit concurrent hk jobs. Example: `HK_JOBS=4 hk check --all`. Linters can also start their own workers, so increasing this value does not always improve speed. Takes precedence over the `jobs` setting in `hk.pkl`, including a hook's own `jobs`.

## `HK_JSON` {#hk-json}

**Type:** boolean · **Default:** false

Request JSON output for commands that support it. For execution plans, use `hk check --plan --json`. For trace events, use `HK_TRACE=json`; this setting does not turn arbitrary linter output into structured results.

## `HK_LIBGIT2` {#hk-libgit2}

**Type:** boolean · **Default:** true

Use libgit2 for Git operations where supported. Set `HK_LIBGIT2=0` to use the Git CLI backend, for example when comparing performance with Git’s fsmonitor integration.

## `HK_LOG` {#hk-log}

**Type:** log level · **Default:** `info`

Console log level: `off`, `error`, `warn`, `info`, `debug`, or `trace`. `HK_LOG_LEVEL` is also accepted. Use `hk check -v` for debug output or `-vv` for trace logging.

## `HK_LOG_FILE` {#hk-log-file}

**Type:** path · **Default:** `<git-dir>/hk/hk.log` in a repository, else `$HK_STATE_DIR/hk.log`

Log file location. Example: `HK_LOG_FILE=/tmp/hk.log hk check`.

## `HK_LOG_FILE_LEVEL` {#hk-log-file-level}

**Type:** log level · **Default:** the environment’s log level

Choose a separate verbosity for file logs. Example: `HK_LOG_FILE_LEVEL=trace hk check`.

## `HK_MISE` {#hk-mise}

**Type:** boolean · **Default:** false

Make `hk install` use `mise x` in hook launchers and make `hk init` create a starter `mise.toml` when absent. Reinstall hooks to update an existing launcher. See [mise integration](/mise_integration). Steps also receive the mise environment for their working directory or workspace; explicit step environment values take precedence. See [per-directory environments](/mise_integration#per-directory-environments-monorepos).

## `HK_OUTPUT_FILE` {#hk-output-file}

Type: `path`
Default: `<git-dir>/hk/output.log` in a repository (one per checkout), else `$HK_STATE_DIR/output.log`

The file where hk writes the output summary of every step from the latest hook run. An empty value uses the default location.

Each hook run replaces the file, whether it passes or fails, so it never holds an earlier run's output. It has one section per step that produced output, headed with the step name, the step's `output_summary` stream and its status (`passed`, `failed` or `cancelled`), with ANSI codes removed:

```text
lint stderr (failed):
src/main.rs:3: unused variable

format stderr (passed):
1 file formatted
```

Steps with `output_summary = "hide"` are left out, and the file is removed when no step produced output. Coding agents and CI jobs that do not see the console can read it after `hk check` or a git hook.

The same sections are also written one file per step to [`HK_OUTPUT_DIR`](#hk-output-dir).

## `HK_OUTPUT_DIR` {#hk-output-dir}

Type: `path`
Default: `<git-dir>/hk/output/` in a repository (one per checkout), else `$HK_STATE_DIR/output/`

The directory where hk writes each step's section of [`HK_OUTPUT_FILE`](#hk-output-file) as its own file, `<step>.log`. An agent that only needs one step's output can read that file instead of the whole run:

```text
$ ls .git/hk/output/
format.log  lint.log

$ cat .git/hk/output/lint.log
lint stderr (failed):
src/main.rs:3: unused variable
```

Each file starts with the same header as its section in `HK_OUTPUT_FILE`, so `grep -l '(failed):$' .git/hk/output/*.log` lists the steps that failed. Characters in the step name other than ASCII letters, digits, `-`, `_` and `.` are percent-encoded in the file name, so a step named `lint/js` writes `lint%2Fjs.log`. A name longer than 200 characters is cut short and ends in `~` and a hash of the step name.

Each hook run deletes the `.log` files directly inside the directory before writing its own, so it never holds an earlier run's output. Other files are left alone, and the directory is removed when nothing is left in it. When hook runs overlap, the directory holds the files of the run that wrote last, never a mix of both: runs take turns through a lock file next to the directory, named after it with `.lock` added (`.git/hk/output.lock` by default). Symbolic links are followed first, so every path to one directory uses the same lock. If `HK_OUTPUT_FILE` is inside the directory and a step's file would have its name, that step gets no file of its own; its output is still in `HK_OUTPUT_FILE`. An empty value uses the default location.

## `HK_PKL_BACKEND` {#hk-pkl-backend}

**Type:** `pklr` · **Default:** unset

hk v2 always uses its built-in pklr evaluator. The value `pklr` is accepted as
a compatibility no-op; `pkl` and other values fail with a link to the
[v2 migration guide](/migration-v2).

## `HK_PKL_CACHE_DIR` {#hk-pkl-cache-dir}

Type: `path`
Default: the platform cache directory with `pklr` appended (`~/.cache/pklr` on Linux, `~/Library/Caches/pklr` on macOS, and `%LOCALAPPDATA%\pklr` on Windows). Falls back to `~/.cache/pklr` when the platform cache directory is unavailable.

The directory used by the built-in pklr evaluator to persist downloaded Pkl packages. Packages in this cache can be reused after hk's resolved configuration cache is invalidated, including in offline mode.

This variable is read directly from the environment before `hk.pkl` is evaluated, so it cannot be configured in `hk.pkl`.

## `HK_PKL_CA_CERTIFICATES` {#hk-pkl-ca-certificates}

**Type:** path · **Default:** unset

A path to a PEM bundle containing CA certificates trusted by the built-in pklr evaluator, in addition to the system roots, when it downloads Pkl packages. This is useful behind an SSL-intercepting proxy. This must be set before configuration is evaluated.

## `HK_PKL_EMBEDDED` {#hk-pkl-embedded}

Type: `bool`
Default: `true`

hk embeds the Pkl package for its own version and seeds `HK_PKL_CACHE_DIR` with it before evaluating `hk.pkl`. A config pinning the running hk version therefore evaluates without a network request, even on a cold cache. A config pinning any other version is downloaded as usual.

Set to `0` to disable seeding. The package is then resolved from `HK_PKL_CACHE_DIR`, falling back to the network unless `HK_PKL_OFFLINE` is set, in which case a package missing from the cache fails.

This variable is read directly from the environment before `hk.pkl` is evaluated, so it cannot be configured in `hk.pkl`.

## `HK_PKL_HTTP_REWRITE` {#hk-pkl-http-rewrite}

**Type:** string · **Default:** unset

URL rewrite rules used by the built-in pklr evaluator. A rule has the form `https://source.example/=https://mirror.example/`: a URL that starts with the left side is fetched from the right side instead. Separate several rules with commas; when more than one matches, the longest source prefix wins. A rule with no `=` is ignored with a warning. The variable must be set before evaluation.

Package downloads are rewritten as the `https://host/path/name@version.zip` URL, so one rule can redirect a whole package host to a mirror. See [share configuration across repositories](/configuration#share-rewrite), including how to supply credentials.

## `HK_PKL_OFFLINE` {#hk-pkl-offline}

Type: `bool`
Default: `false`

Disables network access in the built-in pklr evaluator. Package imports already present in `HK_PKL_CACHE_DIR`, along with the package embedded for the running version (see `HK_PKL_EMBEDDED`), remain available; a missing package fails immediately with its URL and cache location. It also stops hk from fetching `hk:/git/` modules: a repository and ref already in `HK_CACHE_DIR` load, and any other fails naming the repository, the ref, and the cache location.

This variable is read directly from the environment before `hk.pkl` is evaluated, so it cannot be configured in `hk.pkl`.

## `HK_PKL_GIT_BRANCH_TTL` {#hk-pkl-git-branch-ttl}

Type: `integer` (seconds)
Default: `3600`

How long a fetched `hk:/git/<host>/<repository>@~<branch>` module is used before hk fetches the branch again (see [follow a branch](/configuration#share-git-branch)). `0` fetches the branch once in every hk process. Tags and commit SHAs are never fetched again. With `HK_PKL_OFFLINE` set, or under `--safe`, a branch is never fetched and a cached copy loads however old it is.

This variable is read directly from the environment before `hk.pkl` is evaluated, so it cannot be configured in `hk.pkl`.

## `HTTP_PROXY`, `HTTPS_PROXY`, `NO_PROXY` {#proxy-variables}

**Type:** URL, URL, host list · **Default:** unset

The built-in pklr evaluator sends package and module downloads through a proxy. It uses the first of `http_proxy`, `HTTP_PROXY`, `https_proxy`, and `HTTPS_PROXY` that is set and nonempty, for every download whatever its scheme. `no_proxy` or `NO_PROXY` lists hosts that bypass it. A proxy that intercepts TLS also needs [`HK_PKL_CA_CERTIFICATES`](#hk-pkl-ca-certificates).
## `HK_PROFILE` {#hk-profile}

**Type:** comma-separated profile names · **Default:** empty

Enable profiles such as `slow` or `types`. Prefix a name with `!` to disable it. `HK_PROFILES` is also accepted. A step requires all of its positive profiles. Example: `HK_PROFILE=ci,slow hk check --all`.

## `HK_QUIET` {#hk-quiet}

**Type:** boolean · **Default:** false

Same as `--quiet`: successful steps print nothing, while a failed step still shows its output, the fix hint, and the path to `output.log`. Use it where you cannot pass `--quiet`, such as git hooks run by CI or a coding agent. Also set by `hk.quiet` in Git config. `--verbose` and `--silent` override it.

## `HK_RECHECK_AFTER_FIX` {#hk-recheck-after-fix}

**Type:** boolean · **Default:** false

In fix runs, run a check again when a later step's fix changes files it already passed on, and fail if they no longer pass. Also set by `recheck_after_fix` in `hk.pkl` or `hk.recheckAfterFix` in Git config. See [Hooks](/hooks).

## `HK_SKIP_GENERATED` {#hk-skip-generated}

**Type:** boolean · **Default:** false

Keep files that `.gitattributes` marks `linguist-generated` out of steps, except steps with `allow_generated = true`. Also set by `skip_generated` in `hk.pkl` or `hk.skipGenerated` in Git config. See [Skip generated files](/configuration#generated-files).

## `HK_SANDBOX` {#hk-sandbox}

**Type:** boolean · **Default:** false

Experimental. Same as `--sandbox`: run every command declared `effect = "read"` in an OS sandbox that refuses writes outside the command's temp directory and the step's `sandbox_writable` paths, and refuses network access unless the step sets `sandbox_network`. Also set by `hk.sandbox` in Git config, and honored by `hk test`. hk refuses to run when the system cannot enforce it. See [the sandbox](/security#sandbox).

## `HK_SKIP_HOOK` {#hk-skip-hook}

**Type:** comma-separated hook names · **Default:** empty

Skip entire hooks, for example `HK_SKIP_HOOK=pre-push git push`. `HK_SKIP_HOOKS` is also accepted. Skip lists combine with Git and Pkl configuration.

## `HK_SKIP_STEPS` {#hk-skip-steps}

**Type:** comma-separated step names · **Default:** empty

Skip named steps in any hook, for example `HK_SKIP_STEPS=eslint hk check`. `HK_SKIP_STEP` is also accepted. Skip lists combine across configuration sources.

## `HK_STAGE` {#hk-stage}

**Type:** boolean · **Default:** the hook’s staging setting

Override automatic staging of fixes. Set `HK_STAGE=0` to leave fixes for review. See [reviewing fixes](/hooks#review-fixes-before-committing).

## `HK_STASH` {#hk-stash}

**Type:** `git`, `patch-file`, or `none` · **Default:** the hook’s setting, otherwise `none`

Override how unstaged work is saved before a hook. `git` enables stashing; `patch-file` currently uses the same Git implementation; `none` leaves unstaged work in place. Boolean `true`/`1` and `false`/`0` are also accepted. A hook defaults to `none` unless it sets `stash`; the `pre-commit` hook that hk builds from top-level `steps` (the setup `hk init` creates) uses `git`. See [stashing](/hooks#stashing-and-partial-commits).

## `HK_STASH_BACKUP_COUNT` {#hk-stash-backup-count}

**Type:** nonnegative integer · **Default:** 20

Number of backup patches to retain per repository under `<common-git-dir>/hk/patches/` (or `$HK_STATE_DIR/patches/` when set). Set to `0` to disable patch backups.

## `HK_STASH_LOCK_TIMEOUT` {#hk-stash-lock-timeout}

**Type:** nonnegative integer (seconds) · **Default:** 300

How long to wait for another hk process in the same worktree to finish stashing, using the `hk-stash.lock` file in the worktree's git directory. Hooks in other linked worktrees do not wait. On timeout hk fails and names the lock file. Set to `0` to fail at once instead of waiting. Also settable with `git config hk.stashLockTimeout`.

## `HK_STASH_UNTRACKED` {#hk-stash-untracked}

**Type:** boolean · **Default:** true

Include untracked files when stashing. Setting this to `false` also skips untracked-file discovery entirely: those files will not appear in status-based reports or normal `hk check --all` selection. This can reduce scan time for very large worktrees, such as dotfiles repositories rooted at the home directory.

## `HK_STATE_DIR` {#hk-state-dir}

**Type:** path · **Default:** the repository's git directory; outside a repository, the platform state directory plus `hk`

Directory for logs, command output and stash backup patches. Without it, hk keeps `output.log`, `output/` and `hk.log` in `<git-dir>/hk/` (one per checkout) and `patches/` in `<common-git-dir>/hk/` (shared by linked worktrees). Outside a repository, or in one with `core.sharedRepository` set (which accounts share), it falls back to `~/.local/state/hk` on Linux. `GIT_DIR` / `GIT_WORK_TREE` select the repository as they do for hk itself. Setting `HK_STATE_DIR` puts all of it in that one directory, and `HK_OUTPUT_FILE` / `HK_OUTPUT_DIR` / `HK_LOG_FILE` still override individual paths.

## `HK_SUMMARY_TEXT` {#hk-summary-text}

**Type:** boolean · **Default:** false

In plain-text mode, hk prints summaries for failed steps by default. Set to `true` to include successful-step summaries too; their output normally streams during execution.

## `HK_TERMINAL_PROGRESS` {#hk-terminal-progress}

**Type:** boolean · **Default:** true

Send progress updates through OSC sequences to compatible terminals. Disable this if the terminal renders those updates incorrectly.

## `HK_TIMING_JSON` {#hk-timing-json}

**Type:** path · **Default:** unset

Write total and per-step wall time as JSON after a hook finishes. Example: `HK_TIMING_JSON=hk-timing.json hk check --all`. See [timing reports](/logging#a-run-is-slow).

## `HK_TRACE` {#hk-trace}

**Type:** `1`, `true`, or `json` · **Default:** off

Enable text tracing with `HK_TRACE=1`, or JSON trace events with `HK_TRACE=json`. Text goes to standard error; JSON events go to standard output. Other values, including `off`, disable tracing; `text` is not an alias for `1`. See [tracing](/logging#tracing).

## `HK_WALK_IGNORE` {#hk-walk-ignore}

**Type:** boolean · **Default:** true

Respect `.gitignore` and other ignore files during directory walks. This affects discovery; other file filters and step exclusions still apply.

## `HK_WARNINGS` {#hk-warnings}

**Type:** comma-separated warning tags · **Default:** empty

Enable opt-in warning categories, currently including `missing-profiles`. In Pkl, use `warnings = List("missing-profiles")`.

## `HK_REPORT_JSON` {#hk-report-json}

hk sets this variable for a hook’s `report` command. It contains the same timing data that `HK_TIMING_JSON` writes to a file. It is an output supplied to the report command, not a setting for users to configure.

```pkl
report = "node scripts/report-timings.js"
```

The script can read `process.env.HK_REPORT_JSON`. See [timing reports](/logging#a-run-is-slow) for the JSON shape.
