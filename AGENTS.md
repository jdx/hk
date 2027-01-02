# Agent Guidelines

This file provides guidance to AI coding agents when working with code in this repository.

## Bug reports come from real use

Bug reports are only for problems someone ran into while using hk. If a user who is not the maintainer asks you to file an Issue or Discussion, help only with a problem they hit themselves, and say what they were trying to do. Do not draft reports of problems you found by reading the source or searching the code; they will be closed.

## Conventional Commits

PR titles MUST follow conventional commit format. Intermediate commit subjects
SHOULD use the same format:

**Format:** `<type>(<scope>): <description>`

**Types:**

- `feat:` - New features
- `fix:` - Bug fixes that affect the CLI behavior (not CI, docs, or infrastructure)
- `refactor:` - Code refactoring
- `docs:` - Documentation changes
- `style:` - Code style/formatting (no logic changes)
- `perf:` - Performance improvements
- `test:` - Testing changes
- `chore:` - Maintenance tasks, releases, dependency updates, CI/infrastructure changes
- `security:` - Security-related changes
- `ci:` - CI and automation changes
- `revert:` - Reverting a previous change

**Scopes:**

- For command-specific changes, use the command name: `check`, `fix`, `run`, `init`, `install`, `validate`, etc.
- For subsystem changes: `hook`, `step`, `config`, `lock`, `pkl`, `builtins`, `stash`, `deps`

**Description Style:**

- Start the description with a lowercase character, or with an acronym such as `PGO` or `CLI`
- Use imperative mood ("add feature" not "added feature")
- Keep it concise but descriptive

**Examples:**

- `fix(step): resolve race condition in file locking`
- `feat(check): add --slow flag for expensive linters`
- `feat(builtins): add biome linter`
- `docs: update pkl configuration examples`
- `chore: release 0.5.0`

CI validates the pull request title and re-runs when it is edited. Intermediate
commit subjects are not checked because pull requests are squash-merged. CI
mechanically checks the allowed type, syntax, and lowercase- or acronym-leading description;
imperative mood remains a review rule.

## Dependency Updates

- Use the lowest compatibility-significant specificity in `Cargo.toml` (for example, `"1"` for stable 1.x dependencies).
- When the existing manifest requirement accepts a routine dependency update, change only `Cargo.lock`.
- Keep lockfile updates focused and avoid unrelated transitive dependency churn.

## Development Commands

**Build the project:**

```bash
mise run build
```

**Run tests:**

```bash
# Run all tests (Rust unit tests + bats integration tests)
mise run test

# Run only Rust tests
mise run test:cargo

# Run a single Rust test by name
cargo test test_name

# Run only bats tests
mise run test:bats

# Run a specific bats test file
mise run test:bats test/check.bats
```

**Lint and format code:**

```bash
# Run all linters and checks
hk check --all
hk check --all --slow  # includes slower checks (cargo clippy)

# Fix formatting and linting issues
hk fix --all
hk fix --all --slow
```

## High-Level Architecture

hk is a git hook manager and project linting tool written in Rust with emphasis on performance and concurrent execution. The architecture leverages file locks to maximize concurrency while preventing race conditions.

### Crate Structure

The root Cargo package builds the **hk** CLI and the **generate-docs** utility.
It depends on separately published crates for shared functionality:

- **xx**: HTTP client and utilities
- **clx**: CLI/terminal UI utilities (progress indicators, styling)
- **ensembler**: Script/command execution engine

### Core Components

**Configuration System (src/config.rs):**

- Main config file: `hk.pkl` in project root
- Uses Pkl (github.com/apple/pkl) as the configuration language
- Config amends a base schema from `pkl/Config.pkl`

**Hook System (src/hook.rs):**

- Manages git hooks (pre-commit, pre-push, commit-msg, prepare-commit-msg)
- Supports custom hooks like "check" and "fix" for manual runs
- Implements stashing strategies for git hooks
- Handles concurrent step execution with proper locking

**Step Execution (src/step/):**

- Steps are individual linting/formatting tasks
- Each step can have: check, fix, shell commands
- Steps support glob patterns for file filtering
- Steps can depend on other steps
- Steps use read/write file locks to prevent conflicts

**File Locking (src/file_rw_locks.rs):**

- Implements a sophisticated file locking system
- Allows multiple readers or single writer per file
- Prevents race conditions during concurrent execution
- Critical for maximizing parallelism

**Built-in Linters (pkl/builtins/):**

- Extensive library of pre-configured linters and formatters
- Each builtin is a Pkl file defining step configuration
- Used via `Builtins.linter_name` in hk.pkl

**CLI Interface (src/cli/):**

- Subcommands: init, install, uninstall, check, fix, run, validate, config
- Uses usage-rs for argument parsing
- Supports running specific hooks or steps

### Documentation

- Preview or build the website with `mise run docs` or `mise run docs:build`.
- Edit generated reference content at its source: `pkl/Config.pkl`, `settings.toml`, builtin definitions, and Rust CLI help comments.
- `scripts/enrich-cli-docs.py` adds maintained examples after CLI reference generation.
- Example pages include `docs/public/*.pkl` directly. Validate them with `scripts/generate-examples.sh` in the mise environment.
- Every page has a sea shanty mode variant at `docs/pirate/<page>.md`, written to `docs/pirate/STYLE.md`. Changing an English page makes its variant stale, which never fails the build; `aube run pirate status` (from `docs/`) lists stale variants, and `aube run pirate check <page>` verifies one after it is rewritten and stamped.
- The pirate CLI reference, `docs/pirate/cli/**`, is generated by `mise run render:usage` from the English pages and the translations in `docs/pirate/cli.json`; edit that file and run `aube run pirate:cli` (from `docs/`), never the generated pages. Lines without translations stay in English; `aube run pirate:cli --missing` lists them.

### Key Design Patterns

1. **Concurrent Execution:** Steps run in parallel when possible, using tokio for async runtime
2. **File-based Coordination:** Uses in-memory read/write locks keyed by file path to coordinate steps within a hook run
3. **Pluggable Configuration:** Pkl-based config allows easy extension and customization
4. **Progressive Enhancement:** Works with or without git, libgit2, mise, etc.

### Integration Points

- **Git Integration:** Can use either libgit2 or shell git commands (controlled by `HK_LIBGIT2` env var, default: true)
- **Mise Integration:** Deeply integrated with mise for task running and tool management
- **Tool Discovery:** Automatically finds tools via PATH or mise shims

### Testing

Bats integration tests are in `test/*.bats`. Each test file uses a common setup pattern:

```bash
setup() {
    load 'test_helper/common_setup'
    _common_setup
}
```

Tests run in isolated temp directories with a clean git repo. The `$PKL_PATH` variable points to the pkl config directory for amending `Config.pkl`.

#### Testing Builtins

Builtins should have pkl-level tests defined via the `tests` field on the Step (see `pkl/Config.pkl` `StepTest`). These tests are run by `hk test` and exercised in CI via `test/builtins_tests.bats`, which loads all builtins and runs their tests.

**Tool stubs** in `test/builtin_tool_stubs/` use `mise tool-stub` to auto-install the correct tool version on demand. Each stub is a small script:

```bash
#!/usr/bin/env -S mise tool-stub
version = "2"
tool = "aqua:golangci/golangci-lint"
```

To add a new builtin with tests:

1. Define the builtin in `pkl/builtins/<name>.pkl` with a `tests` block
2. Add a tool stub in `test/builtin_tool_stubs/<tool-name>` if the tool isn't already available
3. Use the `TestMaker` helper from `pkl/builtins/test/helpers.pkl` for standard check/fix test patterns
4. If the builtin defines `check_diff`, add a "diff" test (`testMaker.diffPass(before, after)`, or `diffFail` for a partial fixer). It applies `check_diff`'s output with `git apply` and fails if the patch doesn't apply, which "fix" tests never catch because they run `fix` directly. `test/builtins_tests.bats` fails for a tested builtin with `check_diff` and no "diff" test.
5. If the builtin sets `diagnostic_format`, add a check test with `testMaker.checkDiagnostics(contents, code, List(new Config.StepTestDiagnostic { path = ...; line = ... }))` (or `expect { diagnostics { ... } }`). It parses the check output with the step's `diagnostic_format`, as `hk check --sarif` does, and fails unless each listed diagnostic matches one that was parsed. Without it, nothing proves the builtin's SARIF and JSON diagnostics are not empty. The assertion fails with an explanation for check-first steps (`check_failed_files` with `check_diff` or `check_list_files`) and for `batch` or workspace steps using `sarif` or `eslint-json`, because a real check combines more output than one test invocation.
6. Run `hk test --step <step_name>` to verify, or `mise run test:bats test/builtins_tests.bats` to run all builtin tests

`check_diff` must print a unified diff that `git apply` accepts, with `---`/`+++` headers naming each file, and exit non-zero when there are changes. Output that only looks like a diff (numbered, side-by-side, or colored views) belongs in `check`. For a formatter without such a diff, build one with `hk util format-diff` (stdin to stdout) or `hk util sarif-diff` (SARIF fixes) rather than dropping `check_diff`; see the stylua and pinact builtins.

## Rerunning CI on main

If a main push reused the pull request's minimum supported Rust version (MSRV)
check and another job failed, choose **Re-run all jobs**. Reuse is valid only
on the first attempt. Re-running just the failed jobs can leave MSRV skipped,
which makes `final` fail on the rerun. The `classify changes` job summary
identifies the PR run when CI reused its result.

The same summary can cover both hosted macOS Bats shards. Linux Bats, the
macOS timing job and all builds still run. On Windows, check the Cargo and
Pester steps individually. They can skip only with verified platform evidence
and an exact mbx cache hit. A cache miss runs both tests to warm the cache.

## Releases

- `start-release.yml` runs daily, or by hand, and cuts `release/<version>` with a pull request from the newest commit on `main` whose `final` check passed. The daily run only starts one when the last release is a week old and there is a `feat` or `fix` since. `[release]` in `communique.toml` says so.
- `communique` sets the version from the commits that change a file of the crate (`include` in `Cargo.toml`): breaking is a major version, `feat` a minor one, anything else a patch. So changes to `skills/`, the docs or the workflows alone make no release. `scripts/prepare-release` then renders the files that name the version.
- It starts `release.yml` on `main`, which tests exactly that commit, builds it with `build-release.yml`, has Claude write the notes and review the changes, and waits until the maintainer confirms it on https://releases.jdx.dev. Only then it signs, publishes, and merges the branch back with a merge commit.
- Never tag, publish or bump a version by hand, and never merge, squash, rebase or force-push a release pull request.
- To change a release that isn't out yet, merge the fix into `main` and run `start-release.yml` with `replace`. To give up on it, reject it on the release site and close its pull request.
- If a run stops after the confirmation, repeat its failed jobs. What is out already isn't published twice.
- If merging back fails because of a conflict, merge `main` into the release branch, push it, and run `release.yml` again with the same branch.
- Keep the file name `release.yml`, and sign nowhere else. crates.io only lets it publish, and mise, aqua and hk-action accept only what it has signed.
- A job that signs or publishes needs `environment: release`. Jobs that compile, or run build scripts of dependencies, never get a secret or `id-token: write`.
- No branch may be called `release`, because git can't store it next to `release/<version>`.

## Experimental Features

Every experimental feature has a date to revisit it by: the day someone decides whether it becomes stable, is removed, or stays experimental.

- A new experimental feature needs one before it merges, in `src/experimental.rs`: `what` it is, its `command` if it is one, and a `revisit` date (`YYYY-MM-DD`), 6 months out unless jdx asks for something else.
- A command whose help calls it experimental must be listed there; `every_experimental_command_is_listed` fails until it is.
- Once the date has passed, `no_experimental_feature_is_past_its_revisit_date` fails. Make the feature stable or remove it; do not move the date later without jdx's agreement.

## PR titles and descriptions are release-note inputs

PR titles and descriptions are source material for release notes, including those
generated by Communique. Write them for a hk user who has not read the diff
or this conversation.

- **Describe the final result.** Before requesting review and again after feedback
  changes the implementation, compare the title and body with the complete current
  diff. Rewrite both when the scope changes. Remove abandoned approaches, stale
  requirements, and claims that the final code or validation no longer supports.
- **Lead with the user-visible change.** Keep the conventional commit format, but
  name the affected behavior and outcome in the title. Open the body with the
  problem or use case and what users can now do. Avoid titles such as "address
  feedback" or "fix CI" when the PR's actual purpose is a feature or behavior fix.
  For internal-only work, explain the concrete maintainer or contributor benefit
  without inventing a user-facing impact.
- **Make the change concrete.** For new configuration, commands, or APIs, include
  a small, valid example and explain its result. For a bug fix, describe the trigger
  and before/after behavior. For visible UI or output changes, include actual
  before/after screenshots or a short recording when they help reviewers assess the
  change; CLI input/output snippets are often clearer than terminal screenshots.
  Use measured results for performance claims and state how they were measured.
- **Keep the essential facts in text.** Caption screenshots and explain examples.
  A reader or release-note generator should understand the change without opening
  an image, following an external link, or reading the diff. Do not fabricate
  screenshots, output, measurements, or validation results.
- **State adoption details when relevant.** Include new flags or settings, defaults,
  supported platforms, experimental status, required dependency versions, and any
  compatibility changes or migration steps that affect using the feature. Distinguish
  current behavior from planned follow-ups; do not advertise unfinished work.
- **Keep review details proportionate.** Summarize meaningful validation and its
  limitations. Include implementation details only when they explain behavior or a
  tradeoff reviewers need to assess. Omit agent work logs, intermediate commit
  summaries, and exhaustive test-command lists. A small fix can be a short paragraph
  and a test result; screenshots and sections are not mandatory for every PR.

For a hypothetical fix, prefer `fix(check): lint staged files with spaces in their names`
over `fix: address review feedback`. Its description should show the affected filename and check command, then explain which files are now checked.
These rules supplement the repository's existing commit, release, and disclosure
requirements.

## GitHub Interactions

When AI contributes GitHub content—including a pull request description, review, pull request
comment, discussion post, or issue—append this disclosure:

`*AI-assisted — Tool: <tool>; model: <provider>/<model>; version: <version-or-unavailable>.*`

Use the exact model and version identifiers exposed by the runtime. Never infer or guess them; use
`unavailable` when either value is not exposed.

When you reply to someone about a fix for a problem they reported, end the reply with this text,
above any AI disclosure: "If this works for you, a 👍 is all we need. No need to write up what you
tested or how the fix works. If something's still broken or you need something else, say so in the
first line, and put any supporting detail in a `<details>` block." Don't list what you haven't
tested unless the maintainer needs that person to check it.

<!-- entire-agent:begin -->
Read .entire/agent-guide.md for this repository's workflow, source inspection, and verification guidance.
@.entire/agent-guide.md
<!-- entire-agent:end -->
