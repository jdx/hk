---
outline: deep
description: Configure hooks, steps, file selection, profiles, local overrides, and runtime settings.
---

# Configuration

hk reads `hk.pkl` to decide which steps to run and how to run them. Start with a shared set of linters, then add file filters, dependencies, and profiles as your project needs them.

For a first setup, use [getting started](/getting_started). For complete configurations, see the [examples](/reference/examples/).

## `hk.pkl`

A configuration amends hk’s [Pkl schema](/pkl_introduction). For a shared set of linters, prefer top-level `steps`:

```pkl
amends "hk:/Config.pkl"
import "hk:/Builtins.pkl"

steps {
  ["eslint"] = Builtins.eslint
  ["oxfmt"] = Builtins.oxfmt
}
```

`pre-commit` applies fixes to staged files while unstaged work is saved. The `check` and `fix` hooks provide the local commands. They are hooks, not individual steps.

### `hk:` modules and pinned packages {#hk-scheme}

`hk:/Config.pkl` and `hk:/Builtins.pkl` are the modules of the hk that evaluates the configuration. hk serves them from its own binary, so there is no version to bump and nothing to download, and upgrading hk upgrades the schema. Each builtin is also available on its own, for example `hk:/builtins/prettier.pkl`. A configuration that uses `hk:` needs an hk newer than 2.14.0.

Import a release by its `package://` URL instead when the schema must not change with the installed hk, when your editor uses pkl-lsp, or when plain `pkl` reads the file without hk. pkl-lsp (0.9.0 and earlier) does not resolve `hk:` imports, so completion and type checking in the editor need a `package://` URL:

```pkl
amends "package://github.com/jdx/hk/releases/download/v2.20.0/hk@2.20.0#/Config.pkl"
import "package://github.com/jdx/hk/releases/download/v2.20.0/hk@2.20.0#/Builtins.pkl"
```

Keep both package URLs on the same version. Changing the hk executable does not rewrite pinned imports.

The `pkl` CLI can also read `hk:` modules, by starting [`hk read`](/cli/read) as an external module reader. Register it in a `PklProject` next to `hk.pkl`:

```pkl
amends "pkl:Project"

evaluatorSettings {
  externalModuleReaders {
    ["hk"] {
      executable = "hk"
      arguments { "read" }
    }
  }
}
```

or pass it on the command line: `pkl eval --external-module-reader 'hk=hk read' hk.pkl`. hk itself does not need either.

The [`pkl` builtin](/builtins) passes that flag for you, using the `hk` on `PATH`. The flag replaces the readers a `PklProject` registers, so the builtin leaves it off when the `PklProject` that applies to the step's directory (there or in a parent) sets `evaluatorSettings.externalModuleReaders`. Register `hk` there alongside your other readers.

### Hook defaults {#hook-defaults}

Top-level `steps` is optional. When nonempty, it creates the `check`, `fix`, and `pre-commit` hooks. `check`
runs checks without fixing or staging. `fix` applies fixes without staging.
`pre-commit` applies fixes, stages the resulting changes, and defaults to Git
stashing so unstaged work is restored after the hook runs.

An explicitly configured hook with one of those names keeps its hook-level
settings and replaces same-named inherited steps; top-level steps still supply
the remaining step names. Other hook names are custom hooks and must be declared
explicitly under `hooks` with their own steps. Configure `fix` or `stage` only
when needed; custom hooks are unstaged by default.

You can omit top-level `steps` and define steps only inside hooks. This is fully supported in v2 and is useful when each hook needs a different set of steps:

```pkl
hooks {
  ["check"] {
    steps {
      ["eslint"] = Builtins.eslint
    }
  }
  ["pre-commit"] {
    fix = true
    stage = true
    stash = "git"
    steps {
      ["oxfmt"] = Builtins.oxfmt
    }
  }
}
```

Without top-level steps, hk does not create the three default hooks. The example above declares only `check` and `pre-commit`; declare a `fix` hook too if you want `hk fix`. Existing typed mappings such as `local linters = new Mapping<String, Step> { ... }` and `steps = linters` remain supported.

### Staging generated files

Hook-level `stage` enables staging for a hook; step-level `stage` filters which
paths hk adds after a fix. They solve different problems. Staging is enabled by
default for `pre-commit`, but not for manual `hk fix` or custom hooks. A step's
`stage` list does not enable staging by itself. When set, it is the allowlist:
include both changed inputs you want committed and any generated outputs that
are outside the step's input file list.

For example, a dependency checker can read a changed manifest but regenerate a
repository-wide snapshot that is outside its input file list:

```pkl
hooks {
  ["pre-commit"] {
    steps {
      ["dependency-snapshot"] {
        glob = List("package.json")
        fix = "dependency-checker --fix {{files}}"
        stage = List("package.json", ".github/dependency-snapshot.json")
      }
    }
  }
}
```

The `pre-commit` hook enables staging, and the step-level allowlist includes
both the manifest edit and the generated snapshot. When `fail_on_fix` is not
`true`, enable staging for a custom hook with `stage = true` or for a manual
run with `hk fix --stage`. When `fail_on_fix = true`, hk does not stage fix
output. Prefer declaring generated outputs on the step rather than running
`git add` inside the command. Newly created outputs also depend on untracked-file
discovery: setting [`HK_STASH_UNTRACKED`](/environment_variables#hk-stash-untracked)
to `false` disables that discovery, so the generated file may not be staged.

### Config file paths

Starting in the current directory, hk walks upward. At each directory it checks these paths in order, using the first match:

| Order | Path                   | Purpose                               |
| ----- | ---------------------- | ------------------------------------- |
| 1     | `hk.local.pkl`         | Local project override                |
| 2     | `.config/hk.local.pkl` | Local override under `.config/`       |
| 3     | `hk.pkl`               | Shared project configuration          |
| 4     | `.config/hk.pkl`       | Shared configuration under `.config/` |

[`HK_FILE`](/environment_variables#hk-file) selects a specific configuration instead. hk selects one project file; it does not merge every file it finds.

### `hk.local.pkl`

Use Pkl’s `amends` to extend the shared project configuration locally:

```pkl
amends "./hk.pkl"

hooks {
  ["check"] {
    steps {
      ["local-check"] {
        check = "make local-check"
      }
    }
  }
}
```

hk selects `hk.local.pkl` instead of `hk.pkl` rather than merging the two, so a local file without `amends "./hk.pkl"` drops the shared configuration entirely. hk warns when that happens; hide the warning with `HK_HIDE_WARNINGS=local-config-replaces-shared`.

Add `hk.local.pkl` to `.git/info/exclude` or the project’s `.gitignore`. This example preserves inherited steps and adds one. Assign a new mapping when you want to replace the hook’s explicitly declared step list:

```pkl
amends "./hk.pkl"

hooks {
  ["check"] {
    steps = new Mapping<String, Step> {
      ["local-check"] { check = "make local-check" }
    }
  }
}
```

Top-level steps still supply missing names after a hook’s step mapping is replaced. To replace all shared steps for a local configuration, replace the top-level `steps` mapping too.

## Define a step

A step selects files and declares commands:

```pkl
local eslint = new Step {
  glob = List("*.js", "*.ts")
  exclude = List("**/generated/**")
  check = "eslint {{files}}"
  fix = "eslint --fix {{files}}"
}
```

- `glob` filters the files selected for the run. With no match, the step is skipped.
- `check` should return a nonzero status for problems and leave files unchanged.
- `fix` should apply available fixes and report any problems that remain.
- `{{files}}` expands to the selected file arguments. A path that starts with `-` is passed as `./-x`, so a file named `--help` is never read as an option.

A step without file patterns can run even when no files are selected. Use that for whole-project commands, and declare ordering when they read or write beyond a known file set.

### Step commands

Step commands such as `check`, `check_list_files`, `check_diff`, and `fix` accept either a shell command string or a structured `Command`.

String commands run through a shell. Use them when the command needs shell features such as pipes, redirects, `&&`, variable expansion, or glob expansion:

```pkl
check = "eslint {{files}} | tee eslint.log"
```

Use a structured command to execute a program directly, without a shell:

```pkl
check = new Command {
    argv = List("wc", "-c", "{{files}}")
}
```

The first `argv` entry is the executable, which hk resolves using `PATH`. Each remaining entry is passed to the program as one argument after template rendering. Exact, standalone `{{files}}` and `{{workspace_files}}` entries are special: hk expands them into one argument per file. `{{workspace_files}}` contains paths relative to the matched workspace when `workspace_indicator` is configured.

Structured commands preserve argument boundaries, so filenames containing spaces or shell metacharacters are passed literally. Shell syntax is not interpreted: entries such as `"*"`, `"$HOME"`, `"|"`, and `">"` remain literal arguments. Use a string command if shell interpretation is required.

Structured commands cannot be combined with the step's `shell` option or a string
`prefix`. Use an argv-list prefix such as `List("mise", "x", "--")` when the
structured command should run through a launcher. Other step behavior, including
`dir`, `env`, and automatic batching for large file lists, continues to apply.

### Shell commands on Windows

On Windows, a string command runs through `cmd.exe` unless the step sets `shell`. A command that is a plain program with arguments behaves the same there, but POSIX shell syntax such as `$(...)`, `for` loops, `[ ... ]`, `trap`, or `/dev/null` does not. A few builtins are written as POSIX scripts and need a POSIX shell on Windows: `go_fmt`, `go_imports`, `jq`, `pkl`, `terraform_docs`, `terraform_validate`, `terragrunt_hcl_fmt`, `terragrunt_hcl_validate`, `tf_lint`, `tofu_validate`, `typos`, and `yq`. `just_format` also needs a POSIX shell, with `xargs`, and `nix_fmt` has no Windows commands. Other builtins run as they are.

To run one of them, set its `shell` to a POSIX shell, such as the `sh` that comes with Git for Windows. A value that contains quotes groups the quoted words, so a path with spaces can be quoted (on Windows backslashes stay literal, except before a double quote, as in `CommandLineToArgvW`):

```pkl
["jq"] = (Builtins.jq) {
    shell = "\"C:/Program Files/Git/usr/bin/sh.exe\" -o errexit -c"
}
```

If `sh` is already on `PATH`, `shell = "sh -o errexit -c"` is enough. Include `-o errexit -c`: it is what hk uses on other platforms, and the scripts rely on it.

`go_imports` also defines a structured `fix`, which cannot be combined with `shell`. Replace it with a string command as well, keeping its write effect:

```pkl
["go_imports"] = (Builtins.go_imports) {
    shell = "sh -o errexit -c"
    fix = new CommandSpec {
        command = "goimports -w {{files}}"
        effect = "write"
    }
}
```

Set `shell` on the step itself, not on a group that also holds steps with structured commands: a step cannot combine `shell` with a structured `Command`, and a group passes its `shell` to every step that has none.

### Literal braces in commands

Commands are rendered as [Tera](https://keats.github.io/tera/) templates, so `{{` starts an expression. A tool whose own syntax uses `{{`, such as a Go template, fails to render:

```pkl
// error: "{{.ResourceKind}}" is parsed as a hk expression
check = "kubeconform -schema-location 'https://example.com/{{.ResourceKind}}.json' {{files}}"
```

Wrap the literal part in `{% raw %}` to pass it through unchanged:

```pkl
check = "kubeconform -schema-location 'https://example.com/{% raw %}{{.ResourceKind}}{% endraw %}.json' {{files}}"
```

### Step working directory

`dir` sets the directory a step's commands run in. It is rendered as a template, so a step with `workspace_indicator` can follow each job's workspace rather than opening every command with a `cd`:

```pkl
local linters = new Mapping {
    ["go-vet"] {
        glob = "**/*.go"
        workspace_indicator = "go.mod"
        dir = "{{workspace}}"
        check = "go vet ./..."
    }
}
```

hk creates one job per matched workspace, so this runs `go vet ./...` in `packages/api`, then in `packages/worker`, and so on. Because the `cd` is gone, the command no longer needs a shell and can be written as a structured `Command`.

`{{files}}` is relative to the rendered directory, the same as it already is for a literal `dir`.

File selection happens before hk knows which workspace a job will run in, so `glob` matching, `exclude`, and `stage` pathspecs use only the literal part of `dir` that precedes the first template expression — `sub/{{workspace}}` scopes them to `sub`, and `{{workspace}}` scopes them to nothing. Use `glob` and `workspace_indicator` to select files for a step with a fully templated `dir`.

For commands run with a literal `dir`, `{{workspace}}` and
`{{workspace_indicator}}` are relative to that directory, just like `{{files}}`.
For example, a command running in `packages/api` sees `.` and `go.mod` rather
than `packages/api` and `packages/api/go.mod`.

`stage` patterns are handled separately. Staging runs once per step, after every job, so hk re-resolves a templated `dir` against each matched workspace: `stage = List("generated/**")` stages `packages/a/generated/...` and `packages/b/generated/...`, and leaves a same-named path at the repo root alone. If no workspace matches, the patterns fall back to the repo root and hk warns.

One caveat: while rendering `dir` itself, `{{workspace}}` is relative to the repo
root, never to a subproject. A subproject config that sets a templated `dir`
therefore resolves to the wrong path. hk reports it as a missing working
directory rather than failing obscurely; use a literal `dir` in subprojects for
now.

### Git environment variables in steps {#git-env}

When hk runs from a git hook, steps inherit the environment git gives the hook, including `GIT_DIR`. A step with `dir` also gets `GIT_WORK_TREE` set to the repository root, so git commands run from the subdirectory still find the work tree. hk sets it only when the root contains a `.git` entry and `GIT_WORK_TREE` is not already set; otherwise hk does not set it, and an existing value is kept.

Because `GIT_DIR` points at the repository being committed or pushed, a `git init` in a step, such as `git -C "$tmp" init` in a test that builds a scratch repository, re-initializes that repository instead of creating a new one. In a linked worktree, that config is shared with the main checkout and every other worktree, so the damage reaches all of them. Plain git hooks behave the same way. Set `clean_git_env = true` on a step that runs git on another repository:

```pkl
["scratch-repo-test"] {
    clean_git_env = true
    check = "pytest tests/"
}
```

The step's commands then start without the variables listed by `git rev-parse --local-env-vars`, plus `GIT_CONFIG_KEY_*` and `GIT_CONFIG_VALUE_*`. Everything the command runs inherits that environment. Variables set in the step's `env` are still passed, and a step with `dir` does not get `GIT_WORK_TREE`.

Git in a clean step finds the repository from the working directory, with its usual index. This has consequences:

- `git commit -a` and `git commit <path>` give hooks a temporary index through `GIT_INDEX_FILE`. A clean step does not see it, so leave the option off for steps that inspect what is being committed.
- A repository that can only be found through `GIT_DIR`, such as a bare dotfiles repository, is not found.
- Settings passed with `git -c` do not reach the step.

To clear the variables for only part of a command, run `unset $(git rev-parse --local-env-vars)` in it instead.

### Focus checks on failing files

For tools whose detailed `check` output cannot identify failing files in a machine-readable form, set `check_failed_files = true` and provide either `check_list_files` or `check_diff`:

```pkl
local linters = new Mapping {
    ["my-linter"] {
        glob = List("**/*.py")
        check_list_files = "my-linter --list-failing-files {{files}}"
        check = "my-linter check {{files}}"
        fix = "my-linter fix {{files}}"
        check_failed_files = true
    }
}
```

In check mode, hk first runs `check_diff` or `check_list_files` over the complete job. If that command reports a failure, hk extracts and deduplicates the affected paths, then runs `check` only on those files so its full diagnostics remain available without rendering every input path again. If both file-reporting commands are configured, `check_diff` takes precedence.

This behavior is opt-in because it adds another process invocation and requires `check` to accept file arguments. Enabling it requires `check` and at least one of `check_diff` or `check_list_files`. Paths not present in the original job are ignored, focused commands retain automatic argument-limit batching, and a failure from the file-reporting command remains authoritative if the focused check unexpectedly succeeds.

For partial fixers, set `check_after_diff = true` alongside `check` and `check_diff`. After applying a nonempty diff in fix mode, hk reruns `check` on the original batch so non-fixable findings are not hidden by a successfully applied patch. Complete formatters can leave this disabled to retain the single-command fast path.

A tool that reports fixes in a SARIF log can get a `check_diff` from `hk util sarif-diff`, which runs it and turns the fixes into a patch, as the `pinact` builtin does. If any result has no fix, it prints no patch, so hk runs `fix` and the unfixable finding is still reported:

```pkl
check_diff = "hk util sarif-diff -- pinact run --check --format sarif {{files}}"
```

A fixer that only rewrites files that need it, and runs faster than hk can capture and apply a patch, can set `apply_check_diff = false`. Fix mode then runs `fix` instead of applying the diff, and `check_diff` still shows the diff in check mode. In a hook that stages fixes, hk still runs `check_diff` first and passes `fix` only the files the diff names, so a passing check skips both the fixer and staging.

A formatter that can read a file on stdin and print the formatted result doesn't need a diff mode of its own. `hk util format-diff` runs it once per file, in parallel, and prints the patch, as the `stylua`, `tombi_format`, `buildifier_format`, `terraform`, and `tofu` builtins do. `{}` stands for the file's path:

```pkl
check_diff = "hk util format-diff {{files}} -- stylua --stdin-filepath {} -"
```

If the formatter fails for any file, no patch is printed and hk runs `fix`, which reports the error. A formatter's stdin mode can ignore excludes in its configuration that it applies to files named on the command line, as yamlfmt's and taplo's do; their builtins ask the tool which files would change before formatting those.

### Diagnostics {#diagnostics}

`hk check --sarif`, the `diagnostics` arrays in `--format json` and `--format jsonl` output, and the MCP dashboard all show normalized diagnostics: findings with a file, position, severity, message, and rule. hk builds them by parsing the output of a step's `check` command, and it can't guess a tool's output format. A step reports diagnostics only when it sets `diagnostic_format`. Without it the step still runs, fails, and can carry its raw text in the result's `output` field (separate from `diagnostics`; `output_summary` and other step settings decide when it is present), but its `diagnostics` list and its SARIF results are empty. In `--format jsonl` output, each `step_completed` event carries that step's findings as soon as it finishes, and the final `run_completed` result carries every step's.

This applies to builtins too. hk never adds flags to a command, so a builtin that sets `diagnostic_format` either runs a tool whose default output is one of the formats below or passes the tool's own flag for one, as `osv_scanner` and `ox_lint` do for SARIF; a failed step then shows the parsed findings instead of the raw document. The common linters and type checkers report diagnostics, including `cargo_clippy`, `cargo_check`, `cargo_fmt`, `rustfmt`, `ruff`, `ty`, `mypy`, `pyright`, `flake8`, `eslint`, `biome`, `stylelint`, `tsc`, `tsserver`, `shellcheck`, `golangci_lint`, `staticcheck` and `actionlint`. Many other builtins don't (check a builtin's definition in `pkl/builtins`), so an unchanged step from one of those contributes no diagnostics even when it fails. To report diagnostics for one of those, set `diagnostic_format` on your own step, and add the tool's flag for a supported format to its `check` command if you accept the output changing.

| `diagnostic_format` | What hk reads                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `gcc`               | Lines like `path:line:column: warning: message [rule]`. The severity and the trailing `[rule]` are optional, and lines that follow a diagnostic are added to its message.                                                                                          |
| `gcc-paren`         | Lines like `path:line:column: message (rule)`, as golangci-lint and staticcheck print. Lines that follow a diagnostic are a source excerpt and are not added to its message.                                                                                       |
| `sarif`             | A SARIF 2.1.0 log. Each result becomes a diagnostic, with its rule and help link, and its rule's title and security severity when the log has them.                                                                                                                                                                                  |
| `eslint-json`       | The JSON array that `eslint --format json` prints.                                                                                                                                                                                                                 |
| `cargo-json`        | The stream that `cargo check --message-format=json` prints. Each `compiler-message` becomes a diagnostic.                                                                                                                                                          |
| `rustc`             | rustc's default output, an `error[E0308]: message` header and a ` --> path:line:column` line, which cargo, clippy, ty, deno lint and ruff 0.12 or later also print. The rule is the `[code]` (ruff's leading code), or the lint that a `#[warn(lint)]` note names. |
| `rustfmt`           | The `Diff in path:line:` hunks that `rustfmt --check` and `cargo fmt --check` print. Each hunk becomes a warning whose message holds the diff.                                                                                                                     |
| `stylish`           | ESLint's default output: a line naming the file, then a `line:column  severity  message  rule` row per finding. stylelint, and yamllint outside GitHub Actions, print the same rows.                                                                                                        |
| `tsc`               | Lines like `path(line,column): error TS2322: message`, which tsc prints when it isn't writing to a terminal.                                                                                                                                                       |
| `shellcheck`        | ShellCheck's default output: `In path line N:`, the source line, and a `^-- SC2086 (info): message` marker under it for each finding.                                                                                                                              |
| `pyright`           | pyright's default output: `path:line:column - error: message` lines, with the `(rule)` at the end of the message's last line.                                                                                                                                      |
| `biome`             | Biome's default output: a `path:line:column category ━━━` header per finding, then its message after a `×`, `!` or `i` marker.                                                                                                                                     |

A SARIF log can say two things about a rule that the other formats can't: its title (the rule's `shortDescription`) and, from a security scanner such as osv-scanner, a `security-severity` score from 0.0 to 10.0. hk keeps both. In `--format json` output a diagnostic from such a step has `rule_title` and `security_severity`, and `hk check --sarif` writes them as the `rules` of its report's `tool.driver`, along with each rule's help link, whichever format it came from. GitHub code scanning reads a rule's short description and `security-severity` from there, and rates a score above 9.0 as critical and one from 7.0 as high; without the score it has only each result's level, which is `warning` for every osv-scanner advisory. A `security-severity` on a result is used instead of its rule's. In hk's report a rule has the highest score among its findings, since code scanning rates every alert of a rule by the rule's score, and a finding whose own score or help link differs from its rule's, or that has no rule, keeps it in the result's `properties`. The report is still a single run whose tool is `hk`, so steps that report the same rule id share one rule, and each result's `properties` name the `step` and `tool` it came from.

hk parses the combined stdout and stderr of `check` runs, except that `sarif` and `eslint-json` are single JSON documents: when a command's stdout holds a whole one, hk parses stdout alone, so a tool can log to stderr without spoiling its report. Otherwise they are parsed from the combined output too, which covers a tool that prints its report on stderr. A SARIF log may name files by `file:` URI or relative to a `uriBaseId`; paths under the repository root are reported relative to it. If a step captured no `check` output, structured results fall back to the step's retained `output`, so a failing `fix` command's output can also be parsed. `diagnostic_tool` sets the tool name recorded on each diagnostic, which defaults to the step name. Raw text is reported in the separate `output` field, and `output_summary` and other step settings decide when it is present. Output that can't be parsed usually becomes an entry in the step's `parse_warnings`, but not always: the `gcc` parser appends an unrecognized line that follows a diagnostic to that diagnostic's message, the `cargo-json` parser skips valid JSON events that aren't `compiler-message`, and the parsers for other tools' default output (every format but `gcc`, `sarif`, `eslint-json` and `cargo-json`) skip the source excerpts, suggestions and summaries around each finding (`rustfmt` keeps each hunk's diff as its message), and report unrecognized lines only when no finding was read, leaving out a tool's success summary. Those parsers ignore terminal color codes. This step reports each line of the compiler's `path:line:column: message` output as a diagnostic:

```pkl
["compiler"] {
    check = "my-compiler {{files}}"
    diagnostic_format = "gcc"
    diagnostic_tool = "my-compiler"
}
```

A tool that reports in `sarif` or `eslint-json` prints its document whether or not it found anything. When a step's `check` fails without printing one (a scanner that can't reach its advisory database, a crash, a tool that isn't installed), the step's findings are unknown, and a report without them would look complete. `--sarif` then writes no report: hk removes a report that an earlier run left at that path, names the step in an error, and exits non-zero. This holds even when the step sets `allow_failure` and the hook would otherwise pass, because the error is about the report, not the hook. Without `--sarif` nothing changes, and with it the `--format json` result and the other reports are still written.

```console
$ hk check --all --sarif hk.sarif
Error: --sarif report not written to hk.sarif: it would be missing findings: step "audit" failed without printing a SARIF log
```

A `check` that exits non-zero and prints its document has reported findings (for SARIF, a log in which every run has a `results` array; a run without one carries no results), and one that exits 0 with no output has none; both are written to the report as before. hk makes this check only for the `check` command of a `sarif` or `eslint-json` step. For the other formats, which are read line by line, a failure with nothing parsed may be a finding hk did not recognize.

### Baselines {#baselines}

Turning on a strict linter in an existing codebase can fail on hundreds of findings that nobody will fix this week. A baseline records the findings a project has today, in a file you commit, so that `hk check` fails only on findings that are not in it. It works for every step that sets [`diagnostic_format`](#diagnostics), since it matches the findings hk parses.

```console
$ hk check --all --update-baseline
hk hk-baseline.json: 3 findings recorded
$ git add hk-baseline.json
$ hk check --all
✔ ruff
hk 3 findings matched the baseline in hk-baseline.json and were not reported
```

A later run with one new finding fails, and its summary shows only that finding:

```console
$ hk check --all
✗ ruff

ruff stderr:
util.py:2:8: error: `re` imported but unused [F401]
3 findings in the baseline (hk-baseline.json) not shown
```

The file is `hk-baseline.json` in the repository root; set `baseline` in `hk.pkl`, [`HK_BASELINE`](/environment_variables#hk-baseline) or `hk.baseline` in Git config to move it. Without the file nothing changes: every finding counts, as it does when no baseline was ever written. It is sorted, has one finding per line and holds no line numbers, timestamps or absolute paths, so it diffs and merges like source:

```json
{
  "version": 1,
  "findings": [
    {"step":"ruff","path":"app.py","rule":"F401","message":"`os` imported but unused"},
    {"step":"ruff","path":"util.py","rule":"F401","message":"`json` imported but unused","count":2}
  ]
}
```

A finding matches an entry with the same step, file (relative to the repository root), rule and first line of its message. Its line and column don't count, so code that moves keeps matching, but a message that quotes a line number changes when the code moves. `count` is how many such findings the file holds; a run that finds one more than that fails on it. A finding in a file outside the repository can't be recorded and always counts.

hk matches only a step that sets `diagnostic_format` and has a `check` command, in a run of check commands: `hk check` and any hook that runs checks, such as a `pre-push` hook without `fix = true`. A step's `check` that exits non-zero passes when every finding hk parsed from it is in the baseline, and only then. It still fails when hk parsed no finding (a crash, a configuration error, output the parser does not recognize), when parsing left [`parse_warnings`](#diagnostics), when the command was killed by a signal or could not run (exit 126 or 127), and, for `sarif` and `eslint-json`, when it did not print a whole report. Matching is per command: each job of a `batch` step or workspace step is matched on its own output, and they share the counts, so two jobs can't both use one entry. A tool that prints some findings and then fails for another reason while exiting with the same status it uses for findings will pass when those findings are all in the baseline; hk can't tell those apart.

Steps the baseline does not cover fail as before:

- steps without `diagnostic_format`;
- steps with `check_failed_files` that run `check_diff` or `check_list_files` first, because that command decides the result (`--update-baseline` warns about them);
- fix runs (`hk fix`, `--fix`, or a hook with `fix = true`): a fixer that exits non-zero on findings it can't fix still fails. `--update-baseline` and `--prune-baseline` refuse to run there.

A step's summary lists only its new findings, including those a passing step printed without failing, and how many baselined ones it left out. `--format json` and `jsonl` results list new findings in `diagnostics` and the rest in `baselined_diagnostics`, so the MCP dashboard shows only new ones. `--sarif` keeps every finding and marks each with SARIF's `baselineState`, `new` or `unchanged`, since code scanning tracks alerts itself. `--github-annotations` (annotations and job summary) and `--gitlab-code-quality` report only new findings. The live progress output of a running step is the tool's own output and still shows everything it prints.

Fixed findings shouldn't leave room for new ones, so a check that finds fewer than the file holds warns, once the run has no failures:

```console
$ hk check --all
hk WARN  2 findings in hk-baseline.json no longer occur; run `hk check --prune-baseline` on the same files to remove them
```

- `hk check --update-baseline` records this run's findings, adding new ones and dropping fixed ones, and passes on them.
- `hk check --prune-baseline` only drops entries the run no longer finds; new findings still fail and are not added.
- `hk check --no-baseline` ignores the file for one run.

Both writing flags change only what the run checked: entries for a file are replaced or cut down only when one of the step's commands ran on that file or reported on it, so a run over three files, or with `--step`, a profile or `--skip-step` leaving steps out, keeps every other entry. An entry with no file changes only with `--all` and no `--glob`, `--exclude` or `HK_EXCLUDE` (exclusions in config files hold for every run, so they don't count), or when the run reported that same finding. Entries for files that no longer exist are dropped, unless the run still reported findings in them. A step that fails without findings hk could read, passes with output hk could not fully read, or is stopped by fail-fast, keeps all of its entries, so pass `--no-fail-fast` when updating. These runs also ignore the [result cache](#cache), so every check reports its findings, and two of them in the same worktree take turns rather than overwrite each other's changes (runs in different linked worktrees that share one baseline file do not wait for each other). A renamed or removed step's entries are not removed; delete them by hand.

### Customize a builtin

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  glob = List("*.js", "*.ts", "*.json")
  exclude = List("**/generated/**")
}
```

The amended object keeps properties you do not override. See [builtins](/builtins) for the catalogue and command details.

### Skip generated files {#generated-files}

Some tools write files that are committed and then verified, such as agent skills installed by [apm](https://github.com/microsoft/apm). A formatter that rewrites them breaks the verification. If `.gitattributes` marks them `linguist-generated`, `skip_generated` keeps them out of steps:

```text
/.agents/skills/** linguist-generated
```

```pkl
skip_generated = true
```

It also works as `HK_SKIP_GENERATED=1` or `git config hk.skipGenerated true`, and can live in your [user configuration](#hkrc) or a [shared configuration](#share-configuration).

The built-in secret scanners and `check_added_large_files` set `allow_generated = true`, so they still check these files. Set it on any other step that should, or set `allow_generated = false` to skip them for one step without the global setting. As with `exclude`, this only changes which files hk selects: a command without `{{files}}` still walks the project itself. A step whose selection is only generated files is skipped, even if its command checks the whole project, and `hk test` ignores the attribute when selecting a test's files. `--safe` and the `--sandbox` warning ignore it too, so they cover a step's commands even if it ends up skipped. A change that a step makes to `.gitattributes` may not take effect until the next run.

### Skip checks that already passed {#cache}

A `pre-commit` hook often re-runs a check on files that `hk check` just passed. Set `cache = true` on a step and hk remembers a check that exited 0, then skips that command the next time the same check runs on the same file contents:

```pkl
["prettier"] {
    glob = "*.{js,ts}"
    check = "prettier --check {{files}}"
    fix = "prettier --write {{files}}"
    cache = true
}
```

The key is a SHA-256 of the hk version, the step name, the rendered command, the working directory, the step's `env`, `shell` and `stdin`, and the contents of each file (not its modification time). Change a file, the command, or the hk version and the check runs again. Only a passing check is recorded, and only checks are skipped: `fix` commands always run, and so do steps without `cache = true`. The default is off.

A check whose result depends on more than its file list, such as `cargo clippy` over a workspace, must declare everything it reads in `cache_inputs`. Those globs (relative to the repository root, files git ignores excluded) replace the job's files in the key, so the check is skipped whenever none of them changed, however a hook selected files. If none of the globs match a file, hk does not cache the check. If only some match, the key covers just the files that matched:

```pkl
["clippy"] {
    glob = "*.rs"
    check = "cargo clippy --workspace -- -D warnings"
    cache = true
    cache_inputs = List("**/*.rs", "**/Cargo.toml", "Cargo.lock", "mise.toml")
}
```

Both examples assume that tool configuration, tool versions, and other inputs outside the key stay unchanged. If they can change, declare the relevant files in `cache_inputs` and keep installed tool versions aligned with a keyed version pin, or disable caching.

hk does not look up tool versions. List the file that pins them, such as `mise.toml`, in `cache_inputs`. With `cache_inputs` unset, the key covers only the job's files, so a command that reads anything else should not set `cache`. A check that runs with no files selected has nothing to key on and is not cached.

The key also covers the command's environment, including [`HK_FROM_REF` and `HK_TO_REF`](/hooks#reference-range). A run with a ref range, such as `pre-push`, therefore does not reuse a pass from `hk check --all`. If the check does not use the range, blank both in the step's `env` to share the pass:

```pkl
env {
  ["HK_FROM_REF"] = ""
  ["HK_TO_REF"] = ""
}
```

A command or `stdin` that uses `{{from_ref}}` or `{{to_ref}}` is still keyed on the range.

#### Share passes between worktrees {#cache-scope}

By default the key includes the absolute working directory, so each checkout keeps its own passes. Set `cache_scope = "repository"` to share a step's passes between the linked worktrees (`git worktree add`) of one repository, for example when several coding agents each work in their own:

```pkl
["test"] {
    check = "cargo test"
    cache = true
    cache_inputs = List("**/*.rs", "**/Cargo.toml", "Cargo.lock", "mise.toml")
    cache_scope = "repository"
}
```

The key then holds the repository and the working directory relative to the worktree. The rest of the key is unchanged, and the command still runs in its own worktree. The repository is identified by the path of its Git directory, so clones at different paths do not share passes. Worktrees that use different `HK_CACHE_DIR` values do not either.

Use it only for a check whose result is the same in every worktree with the same keyed files. hk does not notice other differences:

- Files Git ignores, such as `node_modules`, `.env`, or `mise.local.toml`. List what decides them, such as the lockfile, in `cache_inputs`, and keep each worktree's installed dependencies up to date with it.
- Installed tool versions and environment variables set outside the step's `env`.
- Git state, such as the branch, the index, or the commit history.
- A file edited and changed back while the check runs. hk compares contents before and after the check, so it records a pass for contents the check may not have read.

A command, `stdin`, or `env` value that contains the worktree's absolute path makes a different key in each worktree, so its passes are not shared. A pass is recorded when the check finishes: two worktrees that start the same check at the same time both run it.

#### Where passes are kept {#cache-entries}

Entries are small files in `HK_CACHE_DIR/results`. They expire after 14 days, at most 2000 are kept, and concurrent hk processes can share them. `HK_CACHE=0` turns the cache off. A skipped step reads "passed before, unchanged" in its progress line.

### Dependencies and groups

Use `depends` when the result of one step is needed by another:

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  depends = "eslint"
}
```

This waits for the `eslint` step. File locking already prevents simultaneous writes to selected files; a dependency additionally establishes their order.

Prefer the step’s `stage` setting over running `git add` inside a command; hk serializes its own index writes. Serialize commands that write the index themselves with `exclusive`, `depends`, or a group.

A `Group` is a scheduling boundary. Its child steps can run together, but the group waits for prior work and blocks later work until it finishes. Prefer individual dependencies when only a few steps need an order.

#### Group defaults {#group}

```pkl
local frontend = new Group {
  dir = "frontend"
  prefix = List("mise", "x", "--")
  steps {
    ["oxfmt"] = Builtins.oxfmt
    ["eslint"] = Builtins.eslint
  }
}
```

Groups can provide `dir`, `prefix`, `workspace_indicator`, `shell`, `stage`, and `exclude`. A child inherits a value only when it does not define its own. Child values replace group values; lists are not merged. A builtin may already define a property, so inspect its definition before relying on inheritance.

### Profiles

Profiles select optional steps:

```pkl
["typecheck"] = (Builtins.tsc) {
  profiles = List("slow")
}
```

```sh
hk check --slow
hk check --profile slow
HK_PROFILE=slow hk check
```

A step requires **all** of its positive profile names to be enabled by default. `profiles = List("ci", "slow")` requires both `ci` and `slow`. A negative profile such as `"!slow"` prevents that step from running when `slow` is enabled. Quote `!slow` when passing it through a shell.

For other combinations, such as "any of", use `profile_condition`. It is an [expression](#conditions-and-git-status) where `profile('name')` is true when that profile is enabled and not explicitly disabled. It applies in addition to `profiles`.

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  profile_condition = "profile('ci') or profile('slow')"
}
```

Set active profiles at the top level, via CLI flags, Git config, or `HK_PROFILE`. A hook’s `env` block configures child commands; it is not the place to select hk’s profiles.

### Workspaces

Use `workspace_indicator` for a tool that works on a project identified by a file:

```pkl
["cargo-clippy"] = (Builtins.cargo_clippy) {
  workspace_indicator = "Cargo.toml"
  check = "cargo clippy --manifest-path {{workspace_indicator}}"
}
```

hk partitions selected files by the matching workspace. `{{workspace}}` is its directory, `{{workspace_indicator}}` is the marker’s path, and `{{workspace_files}}` contains paths relative to that directory.

See the [monorepo example](/reference/examples/monorepo) for component groups and working directories.

### Subprojects

In a monorepo, the root config can load an `hk.pkl` owned by each component:

```pkl
subprojects = List("frontend", "backend", "packages/*")
```

Subproject paths are relative to the root config and may be literal directories or
glob patterns. hk merges a subproject's steps into the root hook with the same name,
then scopes their working directories and file matching to that subproject. A step
named `eslint` in `frontend/hk.pkl` is exposed as `frontend:eslint` for `--step` and
`skip_steps`.

Keep these composition rules in mind:

- Hooks are not copied between events. A subproject step under `check` does not also
  run in `pre-commit` or `fix`; add it to every event where it should run.
- Hook-wide behavior such as `fix`, `stash`, `stage`, and `report` should be set in
  the root config. Subprojects contribute steps and their local environment.
- A subproject's `skip_steps` name its own steps, and skip only those. A group, or a step
  inside a group, cannot be skipped from a subproject; hk warns when an entry names one. Other
  top-level settings in a subproject config, such as `exclude`, `fail_fast`, `jobs`, or `profiles`,
  have no effect; hk warns that they are ignored. Set them in the root config.
- Subprojects are loaded one level deep. A `subprojects` declaration inside a
  subproject config is ignored with a warning.
- A subproject's literal `dir` is relative to that subproject. Templated workspace
  directories have an additional caveat described under
  [Step working directory](#step-working-directory).

See the complete [monorepo example](/reference/examples/monorepo#nested-configs-with-subprojects),
including per-directory mise environments and locally installed Node tools.

### Conditions and Git status

`condition` is an expression evaluated per step job. `step_condition` is evaluated once per step. To run a step only when a shell command succeeds, wrap it in `exec_ok(...)`:

```pkl
condition = "exec_ok('test -f .lint-enabled')"
```

`exec_ok(command)` is true when the command exits with status 0 and false otherwise. `exec(command)` returns the command’s standard output as a string, for comparisons such as `exec('git branch --show-current') == 'main\n'`. Use `exec` for its output, not to test success: a command that exits non-zero, or prints output that is not valid UTF-8, makes `exec` fail the hook, and a string result never skips a step.

The `git` object makes common status checks available without invoking Git:

```pkl
condition = "git.staged_files != []"
```

To require a staged Cargo manifest:

```pkl
condition = #"any(git.staged_files, {hasSuffix(#, "Cargo.toml")})"#
```

Available lists include `staged_files`, `unstaged_files`, `untracked_files`, and `modified_files`. Staged classifications include `staged_added_files`, `staged_modified_files`, `staged_deleted_files`, `staged_renamed_files`, and `staged_copied_files`. Unstaged classifications include `unstaged_modified_files`, `unstaged_deleted_files`, and `unstaged_renamed_files`.

These paths are repository-relative. Git status lists are also available to command templates, for example `{{ git.staged_files }}`.

Git hook arguments such as `hook_args`, `commit_msg_file`, and `is_branch_checkout` are also available as condition variables. See [Other Git events](/hooks#other-git-events) for the variables each hook provides.

Conditions are expr-lang expressions, not Tera templates. Reference variables directly, as in `is_branch_checkout`, rather than `{{ is_branch_checkout }}`.

## Share configuration across repositories {#share-configuration}

Because `hk.pkl` is a Pkl module, each repository amends a shared module and adds what is specific to it. Each repository still evaluates its own configuration and runs its own steps; a change to the shared module reaches a repository when that repository adopts it.

| Pattern                                                  | Version pinned by           | Works offline                            | Needs                                       |
| -------------------------------------------------------- | --------------------------- | ---------------------------------------- | ------------------------------------------- |
| [Git repository](#share-git)                             | Tag or commit SHA in the URI; a branch if you opt in | After the first fetch, from the cache    | `git`, and read access to the repository    |
| [Self-hosted package](#share-package)                    | Package version in URL      | After the first download, from the cache | Any HTTPS file host                         |
| [Relative `amends` or a Git submodule](#share-submodule) | Commit                      | Yes                                      | Checkout of the shared files                |
| Plain HTTPS module (`amends "https://…/hk.pkl"`)         | Nothing                     | No: refetched whenever hk re-evaluates   | Any HTTPS file host; not recommended        |

Use a Git repository when the shared configuration is private: hk fetches it with your own Git credentials, which Pkl's `https:` and `package://` imports cannot send. Use a package when you want versioned releases from a plain file host.

### Amend a module from a Git repository {#share-git}

Keep the shared configuration in a Git repository and tag a release. Here the repository `github.com/acme/hk-config` has, at the tag `v1.2.0`:

```pkl [hk.pkl]
amends "hk:/Config.pkl"
import "hk:/Builtins.pkl"
import "lib/node.pkl"

steps {
  ["trailing_whitespace"] = Builtins.trailing_whitespace
  ["prettier"] = node.prettier
}
```

```pkl [lib/node.pkl]
import "hk:/Builtins.pkl"

prettier = (Builtins.prettier) {
  exclude = "dist/**"
}
```

A repository adopts it by tag and adds its own steps:

```pkl
amends "hk:/git/github.com/acme/hk-config@v1.2.0/hk.pkl"

steps {
  ["typecheck"] { check = "tsc --noEmit" }
}
```

To share just one step, keep your own hooks and import `lib/steps.pkl` from the tagged repository into `hk.pkl`. You don't need to publish a Pkl package.

```pkl [lib/steps.pkl]
import "hk:/Config.pkl"
import "hk:/Builtins.pkl"

verify: Config.Step = (Builtins.check_conventional_commit) {
  allowed_scopes = List("api", "web")
}
```

```pkl [hk.pkl]
amends "hk:/Config.pkl"
import "hk:/git/github.com/acme/hk-config@v1.2.0/lib/steps.pkl" as shared

hooks {
  ["commit-msg"] {
    steps {
      ["verify"] = shared.verify
    }
  }
}
```

Both files use `hk:/Config.pkl`, so the running hk supplies the same `Config.Step` type to both. If you use pinned `package://` imports instead, pin `Config.pkl` and `Builtins.pkl` to the same hk package version across both files. Different versions define distinct types and can cause a `Module version conflict` when you assign `shared.verify`.

The URI is `hk:/git/<host>/<repository path>@<ref>/<path in the repository>`. hk fetches `https://<host>/<repository path>` with the system `git`, keeps the repository's `.pkl` files, and serves the one at the path. Modules in the repository import each other with relative paths, which stay inside the same repository and ref.

- **The ref is a tag or a full commit SHA** (40 hexadecimal characters, or 64 in a SHA-256 repository). An abbreviated SHA counts as a tag name, and a tag whose name contains `/` cannot be written in the URI, so name such a commit by its full SHA. A plain `@main` is always a tag named `main`; to follow a branch, [write it with a `~`](#share-git-branch).

- **Only `.pkl` files are served,** and only regular files: a symlink, a submodule, or any other file in the repository is left out. A shared module can import other `.pkl` files but cannot `read()` other files from the repository. On a filesystem that ignores letter case, as macOS and Windows usually do, a repository with two `.pkl` paths that differ only in case fails to fetch.
- The host is a name, without a port or user. To reach a port, a user, or a different URL, use an `insteadOf` rule as shown below.

The shared module amends hk's schema with `hk:/Config.pkl`, as above, or with a pinned `package://` URL when every repository must get the same schema whatever hk it has installed (see [`hk:` modules and pinned packages](#hk-scheme)).

#### Follow a branch {#share-git-branch}

To track the latest shared configuration instead of bumping a tag in every repository, write the branch with a leading `~`:

```pkl
amends "hk:/git/github.com/acme/hk-config@~main/hk.pkl"
```

Git does not allow `~` in a ref name, so `@~main` can only be a branch, and `@main` stays a tag. A branch name that contains `/` cannot be written in the URI.

A branch moves, so hk does not keep its copy forever the way it keeps a tag:

- hk uses the cached copy for an hour, then fetches the branch again on the next run. Set [`HK_PKL_GIT_BRANCH_TTL`](/environment_variables#hk-pkl-git-branch-ttl) to a number of seconds to change that; `0` fetches the branch in every hk process.
- One run reads one commit of the branch, however many of its files import each other.
- If the refresh fails (the host is down, the credentials expired), hk warns and keeps using the copy it has. With no copy, the run fails.
- With `HK_PKL_OFFLINE=1` or `--safe`, hk never fetches: a cached branch loads however old it is, and an uncached one fails.

A tag or commit SHA is still the way to make every repository use exactly the same configuration, and the only way to make a change reach repositories one at a time. A branch means whoever can push to it changes what runs in every repository that follows it, at the next refresh; see [security](/security#pkl-evaluation).

#### Authentication {#share-git-auth}

hk sends no credentials of its own. It runs `git fetch`, so whatever lets you `git clone` the repository lets hk fetch it: a credential helper for HTTPS (such as Git Credential Manager or `gh auth setup-git`), or SSH keys and an SSH agent. To fetch over SSH, add a `url.<base>.insteadOf` rule to your Git configuration; it can cover one organization or a whole host:

```sh
git config --global url."git@github.com:acme/".insteadOf "https://github.com/acme/"
```

The same rule sends the fetch to a mirror, an internal host, or a path on disk. On CI, configure Git with a token before hk runs, for example on GitHub Actions with a token that can read the repository:

```sh
git config --global url."https://x-access-token:${HK_CONFIG_TOKEN}@github.com/acme/".insteadOf "https://github.com/acme/"
```

When hk is not attached to a terminal (on CI, under an agent, or in the MCP server), it sets `GIT_TERMINAL_PROMPT=0` and, unless you configured your own SSH command (`core.sshCommand`, `GIT_SSH_COMMAND` or `GIT_SSH`), runs SSH with `BatchMode=yes`, so a missing credential, a key that needs a passphrase the agent lacks, or an unknown host key fails rather than waiting for an answer. A failed fetch names the repository and ref and says what to check; run `git ls-remote https://<host>/<repository path>` to see what Git itself reports.

#### Caching and offline use {#share-git-cache}

hk fetches each repository and ref once, into `git/` under [`HK_CACHE_DIR`](/environment_variables#hk-cache-dir). After that, evaluation reads the cached files directly: no network and no `git` process, including with [`HK_PKL_OFFLINE=1`](/environment_variables#hk-pkl-offline), when the host is down, and when the remote is deleted. Several hk processes can fetch the same ref at once; each finishes with one complete copy.

- To adopt a new version, tag it and change the ref in each repository's `amends` line. A tag moved after hk cached it is not noticed. A [branch](#share-git-branch) is the exception: it is fetched again once its copy is older than `HK_PKL_GIT_BRANCH_TTL`. [`hk cache clear`](/cli/cache/clear) deletes the fetched copies along with the rest of hk's cache, so the next run fetches again.
- With `HK_PKL_OFFLINE=1`, a ref that has not been fetched fails and names the repository, the ref, and the cache directory.
- `--safe` does not fetch. A ref already in the cache loads; one that is not fails, and running hk once without `--safe` (`hk validate`, say) fetches it. The MCP server's `start_safe_check` and `start_safe_fix` tools pass `--safe`, so they behave the same; `start_check` fetches. See [security](/security#safe).
- On CI, persist `HK_CACHE_DIR` between runs to skip the fetch, or let hk fetch with the token above.

The fetch never acts on the repository hk is running in. Inside a Git hook, Git sets `GIT_DIR`, `GIT_WORK_TREE`, and `GIT_INDEX_FILE`; hk removes them, and the other variables `git rev-parse --local-env-vars` lists, before it starts `git`. Nothing is checked out from the fetched repository: hk reads the files from Git's object database, so the repository's hooks, filters, Git LFS, and submodules never run.

#### With the `pkl` CLI and editors {#share-git-pkl}

[`hk read`](/cli/read) serves `hk:/git/` modules as well as hk's own, so the `PklProject` registration and the `--external-module-reader 'hk=hk read'` flag shown in [`hk:` modules and pinned packages](#hk-scheme) cover them, with the same fetching and cache. pkl-lsp (0.9.0 and earlier) does not resolve `hk:` imports, so an editor using it cannot complete or type-check names from a Git module.

### Publish a versioned package {#share-package}

A package is a ZIP of Pkl files served from an HTTPS URL. This one shares two builtins that need no external tools. Create a project directory with a `PklProject` and the shared module:

```pkl [PklProject]
amends "pkl:Project"

package {
  name = "acme-hk"
  version = "1.0.0"
  baseUri = "package://hk-config.example.com/acme-hk"
  packageZipUrl = "https://hk-config.example.com/acme-hk@\(version).zip"
}
```

```pkl [hk.pkl]
amends "package://github.com/jdx/hk/releases/download/v2.20.0/hk@2.20.0#/Config.pkl"
import "package://github.com/jdx/hk/releases/download/v2.20.0/hk@2.20.0#/Builtins.pkl"

steps {
  ["trailing_whitespace"] = Builtins.trailing_whitespace
  ["newlines"] = Builtins.newlines
}
```

In a shared package, import hk’s schema by its full `package://` URL, as above, so every repository that adopts the package gets the same schema whatever hk it has installed. hk’s evaluator does not resolve Pkl project dependencies, so the `@name/…` import form that a `dependencies` block provides fails with `Import not found`.

Build the package with the Pkl CLI and upload both files it writes, `acme-hk@1.0.0` and `acme-hk@1.0.0.zip`, to the paths in `baseUri` and `packageZipUrl`:

```sh
pkl project package --output-path out .
```

A repository then adopts the shared configuration and adds its own steps:

```pkl
amends "package://hk-config.example.com/acme-hk@1.0.0#/hk.pkl"

steps {
  ["typecheck"] { check = "tsc --noEmit" }
}
```

For a package URL on any host, hk downloads `https://<host>/<path>/<name>@<version>.zip`. It does not fetch the metadata file, so the ZIP is the part hk needs, and the metadata is for the Pkl CLI. The download is kept in [`HK_PKL_CACHE_DIR`](/environment_variables#hk-pkl-cache-dir) under a name derived from that URL, so:

- A package that has been used once evaluates with no network, including with [`HK_PKL_OFFLINE=1`](/environment_variables#hk-pkl-offline) and when the host is down. On CI, persist the cache directory between runs to get the same result.
- A cached version never changes. To change the shared configuration, publish a new version and update the version in each repository’s `amends` line. Replacing a file at an existing URL does not reach machines that cached it.
- With `HK_PKL_OFFLINE=1`, a first run on a machine with no cached copy fails and names the package URL and the cache location.

The shared module above pins hk’s schema. An hk executable of the pinned version has that package built in, so it needs no download. Pinning a different hk version downloads that version’s package once, from `github.com`, unless you [mirror it](#share-rewrite).

A host with a certificate from a private certificate authority needs [`HK_PKL_CA_CERTIFICATES`](/environment_variables#hk-pkl-ca-certificates). Without it, the download fails with `error sending request`.

hk sends no credentials by itself. For a host that needs Basic authentication, see [credentials in a rewrite](#share-rewrite).

### Use relative amends or a Git submodule {#share-submodule}

Keep the shared files in a Git repository and amend them by path. As a submodule:

```sh
git submodule add https://example.com/acme/hk-shared .hk-shared
```

```pkl
amends ".hk-shared/hk.pkl"

steps {
  ["local-check"] { check = "make local-check" }
}
```

The shared files can import each other with relative paths, and each can amend or import hk’s schema by its package URL. Updating the submodule commit is the upgrade, and clones need `git submodule update --init` (or `git clone --recurse-submodules`, or `submodules: true` for `actions/checkout`) before hk can read the configuration. A path outside the repository, such as `amends "../shared-config/hk.pkl"`, works the same way, though other clones need the same layout. hk re-evaluates the configuration when any file it imports changes.

### Mirror or redirect downloads {#share-rewrite}

[`HK_PKL_HTTP_REWRITE`](/environment_variables#hk-pkl-http-rewrite) replaces the start of a URL hk would download, and it takes several rules separated by commas. Set it in the environment of the hk process, such as your shell profile or CI configuration. Use it to serve packages from an internal mirror:

```sh
export HK_PKL_HTTP_REWRITE="https://github.com/jdx/hk/releases/download/=https://mirror.example.com/hk/,https://hk-config.example.com/=https://files.internal.example/hk-config/"
```

With these rules, `package://hk-config.example.com/acme-hk@1.0.0` downloads from `https://files.internal.example/hk-config/acme-hk@1.0.0.zip`. The rewrite is applied to the ZIP URL and to plain HTTPS modules, and the longest matching prefix wins.

The target can carry Basic authentication credentials, which `pkl` itself does not support for packages: `https://user:token@files.internal.example/hk-config/`. A failed download prints the rewritten URL, credentials included, so keep that output out of shared logs and use a token with narrow, read-only access. A rule without an `=` is ignored with a warning, and a comma cannot appear inside a rule.

### Behind a proxy {#share-proxy}

Downloads follow the standard proxy variables. hk uses the first of `http_proxy`, `HTTP_PROXY`, `https_proxy`, and `HTTPS_PROXY` that is set and nonempty for every download, whatever its scheme, and honors `no_proxy` or `NO_PROXY` to skip it for some hosts:

```sh
HTTPS_PROXY=http://proxy.example.com:3128 NO_PROXY=files.internal.example hk check
```

A proxy that intercepts TLS needs its CA in [`HK_PKL_CA_CERTIFICATES`](/environment_variables#hk-pkl-ca-certificates).

## Configuration precedence

Runtime settings resolve from lowest to highest precedence:

| Precedence | Source                                                               |
| ---------- | -------------------------------------------------------------------- |
| 1          | Built-in defaults                                                    |
| 2          | User configuration, typically `~/.config/hk/config.pkl`              |
| 3          | Selected project configuration                                       |
| 4          | Git configuration, with local values overriding global/system values |
| 5          | `HK_*` environment variables                                         |
| 6          | CLI flags                                                            |

Higher layers override lower ones for scalar settings. List settings such as `exclude`, `skip_steps`, `skip_hooks`, and `hide_warnings` combine values across sources.

### User configuration {#hkrc}

Use `~/.config/hk/config.pkl` for defaults and additional steps across projects. The location follows `XDG_CONFIG_HOME` or `HK_CONFIG_DIR` when set.

```pkl
amends "hk:/Config.pkl"

jobs = 4
fail_fast = false
skip_steps = List("optional-check")
```

For user files amending `Config.pkl`, hooks and steps merge additively with the project: user configuration adds names the project does not define, and project definitions win on collisions. Use `hk.local.pkl` to replace project behavior locally.

For removed `UserConfig.pkl` fields and legacy paths, see the
[hk v2 migration guide](/migration-v2).

Global configuration is separate from [global hook installation](/getting_started#install-hooks). An installed hook in a repository without a project configuration exits silently.

### Git configuration

Use Git settings for persistent preferences without modifying `hk.pkl`:

```sh
git config --local hk.jobs 4
git config --local hk.skipSteps "slow-test,noisy-formatter"
git config --local hk.skipHook pre-push
git config --global hk.failFast false
```

List settings accept comma-separated values or multiple Git entries:

```sh
git config --local hk.exclude node_modules
git config --local --add hk.exclude "**/*.min.js"
```

### Inspect effective settings

```sh
hk config dump
hk config get exclude
hk config explain jobs
```

These commands inspect runtime settings. To inspect hook execution, use `hk check --plan`; to evaluate the Pkl file, use `hk validate` or the optional Pkl CLI.

## Schema reference

The following reference is generated from the schema’s documentation. It covers top-level configuration, hooks, steps, and groups.

<!--@include: ./gen/pkl-config.md-->

## Settings reference

Each setting below lists its type, default, and supported sources. Pkl property names use underscores; CLI flags generally use hyphens.

<!--@include: ./gen/settings-config.md-->
