---
outline: deep
description: Chart yer ship. Configure hooks, steps (the hands), file selection (the cargo), profiles (the watches), local overrides, and runtime settings.
sourceHash: b49152a6341c
---

# Configuration, the ship's charts

hk reads `hk.pkl` to decide which hands (steps) to call and how to work them. Start with a shared set of lookouts (linters), then add file filters, dependencies, and profiles as yer ship needs them. As the song has it, hook, helm and harbour-master "steer by the one set of charts, in hk.pkl, typed and true."

Getting under way for the first time? Follow [getting started](/getting_started). For whole configurations, fully rigged, see the [examples](/reference/examples/).

## `hk.pkl`, the charts ye sail by {#hk-pkl}

A configuration amends hk's [Pkl schema](/pkl_introduction). For one set of lookouts that every hook shares, prefer top-level `steps`:

```pkl
amends "hk:/Config.pkl"
import "hk:/Builtins.pkl"

steps {
  ["eslint"] = Builtins.eslint
  ["oxfmt"] = Builtins.oxfmt
}
```

`pre-commit` mends the staged files while yer unstaged work is stowed safe in the hold. The `check` and `fix` hooks give ye the local commands. Mind: they be hooks, not individual steps.

### hk's own charts, or charts pinned to a voyage {#hk-scheme}

`hk:/Config.pkl` and `hk:/Builtins.pkl` be the charts of the very hk that reads yer configuration. hk carries them in its own hold (the binary), so there be no version to bump and nothing to fetch from shore, and when ye upgrade hk, the schema comes along. Each builtin can be had on its own too, for example `hk:/builtins/prettier.pkl`. A configuration that uses `hk:` needs an hk newer than 2.14.0.

Import a release by its `package://` URL instead when the schema must not shift with the installed hk, when yer editor uses pkl-lsp, or when plain `pkl` reads the file without hk aboard. pkl-lsp (0.9.0 and earlier) can't find `hk:` imports, so completion and type checking in the editor need a `package://` URL:

```pkl
amends "package://github.com/jdx/hk/releases/download/v2.20.0/hk@2.20.0#/Config.pkl"
import "package://github.com/jdx/hk/releases/download/v2.20.0/hk@2.20.0#/Builtins.pkl"
```

Keep both package URLs on the same version. Changing the hk executable does not rewrite pinned imports; they stay where ye pinned them.

The `pkl` CLI can read `hk:` modules too, by calling [`hk read`](/cli/read) aboard as an external module reader. Register it in a `PklProject` beside `hk.pkl`:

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

or hail it on the command line: `pkl eval --external-module-reader 'hk=hk read' hk.pkl`. hk itself needs neither, matey.

The [`pkl` builtin](/builtins) hoists that flag for ye, using the `hk` on `PATH`. The flag replaces the readers a `PklProject` registers, so the builtin leaves it ashore when the `PklProject` that rules the step's directory (there or in a parent) sets `evaluatorSettings.externalModuleReaders`. Sign `hk` on there beside yer other readers.

### Hooks that come rigged by default {#hook-defaults}

Top-level `steps` is optional. When it isn't empty, it rigs the `check`, `fix`, and `pre-commit` hooks. `check`
inspects the cargo: it runs checks, with no fixing and no staging. `fix` mends the canvas, with no staging.
`pre-commit` mends, stages the resulting changes, and stows with Git
stashing by default, so yer unstaged work comes back up from the hold after the hook runs.

If ye configure a hook by one of those names yerself, it keeps its own
hook-level settings, and its steps replace inherited steps of the same name;
top-level steps still supply the rest of the step names. Any other hook name is
a custom hook, and ye must declare it explicitly under `hooks` with its own
steps. Set `fix` or `stage` only when ye need them; custom hooks are unstaged
by default.

Ye can leave out top-level `steps` and muster steps only inside hooks. That's fully supported in v2, and handy when each hook needs a different crew:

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

Without top-level steps, hk does not rig the three default hooks. The example above declares only `check` and `pre-commit`; declare a `fix` hook too if ye want `hk fix`. Typed mappings already in yer charts, such as `local linters = new Mapping<String, Step> { ... }` and `steps = linters`, are still supported.

### Loading generated cargo aboard: staging generated files {#staging-generated-files}

Hook-level `stage` calls up loading cargo aboard for a hook; step-level `stage` filters which
paths hk adds after a fix. They solve different problems. Loading aboard is called up by
default for `pre-commit`, but not for manual `hk fix` or custom hooks. A hand's
`stage` list does not call it up by itself. When set, it is the allowlist:
include both the changed inputs ye want on the voyage and any generated outputs that
lie outside the hand's input file list.

For example, a dependency checker can read a changed manifest but regenerate a
repository-wide snapshot that lies outside its input file list:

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

The `pre-commit` hook calls up loading aboard, and the hand's allowlist includes
both the manifest edit and the generated snapshot. When `fail_on_fix` is not
`true`, call up loading aboard for a custom hook with `stage = true` or for a manual
run with `hk fix --stage`. When `fail_on_fix = true`, hk does not load fix
output aboard. Better to declare generated outputs on the hand than to run
`git add` inside the command. Newly created outputs also depend on untracked-file
discovery: setting [`HK_STASH_UNTRACKED`](/environment_variables#hk-stash-untracked)
to `false` stands that discovery down, so the generated file may not get loaded aboard.

### Where hk looks for the charts {#config-file-paths}

hk starts in the current directory and climbs upward, like a hand going up the rigging. At each directory it checks these paths in order and takes the first one it finds:

| Order | Path                   | What it's for                           |
| ----- | ---------------------- | --------------------------------------- |
| 1     | `hk.local.pkl`         | Yer own local override for the ship     |
| 2     | `.config/hk.local.pkl` | Yer own local override under `.config/` |
| 3     | `hk.pkl`               | The charts all yer shipmates share      |
| 4     | `.config/hk.pkl`       | The shared charts under `.config/`      |

[`HK_FILE`](/environment_variables#hk-file) points hk at a specific configuration instead. hk sails by one project file; it does not merge every file it finds.

### `hk.local.pkl`, yer own marks on the charts {#hk-local-pkl}

Use Pkl's `amends` to extend the shared project configuration locally:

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

hk picks `hk.local.pkl` instead of `hk.pkl` rather than merging the two, so a local file without `amends "./hk.pkl"` drops the shared charts entirely. hk hollers a warning when that happens; hush it with `HK_HIDE_WARNINGS=local-config-replaces-shared`.

Add `hk.local.pkl` to `.git/info/exclude` or the project's `.gitignore`. This example keeps the inherited steps and signs on one more hand. Assign a new mapping when ye want to replace the hook's explicitly declared step list:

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

Even after a hook's step mapping is replaced, top-level steps still supply any names it's missing. To replace every shared hand in a local configuration, ye must replace the top-level `steps` mapping too.

## Sign on a hand: define a step {#define-a-step}

A step picks its cargo (files) and declares its commands:

```pkl
local eslint = new Step {
  glob = List("*.js", "*.ts")
  exclude = List("**/generated/**")
  check = "eslint {{files}}"
  fix = "eslint --fix {{files}}"
}
```

- `glob` filters the cargo selected for the run. If nothing matches, the step is skipped.
- `check` should return a nonzero status when it spots trouble, and leave the files unchanged. A lookout only looks.
- `fix` should mend what it can and report any problems that remain.
- `{{files}}` expands to the selected files, as arguments.

A step without file patterns can run even when no cargo is selected. Use that for commands that work the whole ship, and declare their ordering when they read or write beyond a known set of files.

### A hand's duties: step commands {#step-commands}

A hand's commands, such as `check`, `check_list_files`, `check_diff`, and `fix`, take either a shell command string or a structured `Command`.

String commands run through a shell. Use one when yer command needs shell features such as pipes, redirects, `&&`, variable expansion, or glob expansion:

```pkl
check = "eslint {{files}} | tee eslint.log"
```

Use a structured command to run a program directly, with no shell in between:

```pkl
check = new Command {
    argv = List("wc", "-c", "{{files}}")
}
```

The first `argv` entry is the executable, and hk seeks it out on the `PATH`. Every other entry is handed to the program as one argument, after template rendering. Entries that are exactly `{{files}}` or `{{workspace_files}}`, standing alone, are special: hk expands them into one argument per file. When `workspace_indicator` is configured, `{{workspace_files}}` holds paths relative to the matched workspace.

Structured commands keep the boundaries between arguments, so filenames with spaces or shell metacharacters are passed exactly as they are. No shell meddles with them: entries such as `"*"`, `"$HOME"`, `"|"`, and `">"` stay literal arguments. If ye need the shell to interpret something, use a string command.

Structured commands can't sail together with the step's `shell` option or a
string `prefix`. When a structured command should run through a launcher, use an
argv-list prefix such as `List("mise", "x", "--")`. The rest of a step's
behaviour still applies, including `dir`, `env`, and automatic batching for
large file lists.

### Shell commands on Windows {#shell-commands-on-windows}

On Windows, a string command runs through `cmd.exe` unless the hand sets `shell`. A command that is a plain program with arguments behaves the same there, but POSIX shell syntax such as `$(...)`, `for` loops, `[ ... ]`, `trap`, or `/dev/null` does not. A few of the standing crew (builtins) are written as POSIX scripts and need a POSIX shell on Windows: `go_fmt`, `go_imports`, `jq`, `pkl`, `terraform_docs`, `terraform_validate`, `terragrunt_hcl_fmt`, `terragrunt_hcl_validate`, `tf_lint`, `tofu_validate`, `typos`, and `yq`. `just_format` also needs a POSIX shell, with `xargs`, and `nix_fmt` has no Windows commands. Other builtins sail as they are.

To run one of them, set its `shell` to a POSIX shell, such as the `sh` that comes aboard with Git for Windows. A value that contains quotes groups the quoted words, so a path with spaces can be quoted (on Windows backslashes stay literal, except before a double quote, as in `CommandLineToArgvW`):

```pkl
["jq"] = (Builtins.jq) {
    shell = "\"C:/Program Files/Git/usr/bin/sh.exe\" -o errexit -c"
}
```

If `sh` is already on the `PATH`, `shell = "sh -o errexit -c"` is enough. Keep `-o errexit -c`: it is what hk uses on other platforms, and the scripts rely on it.

`go_imports` also carries a structured `fix`, which can't sail with `shell`. Swap it for a string command too, keeping its write effect:

```pkl
["go_imports"] = (Builtins.go_imports) {
    shell = "sh -o errexit -c"
    fix = new CommandSpec {
        command = "goimports -w {{files}}"
        effect = "write"
    }
}
```

Set `shell` on the hand itself, not on a gang that also holds hands with structured commands: a hand can't sail with both `shell` and a structured `Command`, and a gang passes its `shell` to every hand that has none.

### Literal braces that must sail through {#literal-braces-in-commands}

Commands are rendered as [Tera](https://keats.github.io/tera/) templates, so `{{` starts an expression. A tool whose own syntax uses `{{`, such as a Go template, runs aground here, because the command fails to render:

```pkl
// error: "{{.ResourceKind}}" is parsed as a hk expression
check = "kubeconform -schema-location 'https://example.com/{{.ResourceKind}}.json' {{files}}"
```

Wrap the literal part in `{% raw %}` and it passes through unchanged:

```pkl
check = "kubeconform -schema-location 'https://example.com/{% raw %}{{.ResourceKind}}{% endraw %}.json' {{files}}"
```

### Where a hand stands: step working directory {#step-working-directory}

`dir` sets the directory a step's commands run in. It's rendered as a template, so a step with `workspace_indicator` can follow each job to its own workspace, instead of opening every command with a `cd`:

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

hk creates one job per matched workspace, so this runs `go vet ./...` in `packages/api`, then in `packages/worker`, and so on. With the `cd` gone overboard, the command no longer needs a shell and can be written as a structured `Command`.

`{{files}}` takes its bearings from the rendered directory: its paths are relative to it, just as they already are for a literal `dir`.

hk picks the cargo before it knows which workspace a job will run in. So `glob` matching, `exclude`, and `stage` pathspecs use only the literal part of `dir` that comes before the first template expression: `sub/{{workspace}}` scopes them to `sub`, and `{{workspace}}` scopes them to nothing at all. For a step with a fully templated `dir`, use `glob` and `workspace_indicator` to select its files.

For commands run with a literal `dir`, `{{workspace}}` and
`{{workspace_indicator}}` are relative to that directory, same as `{{files}}`.
A hand's command running in `packages/api`, for example, sees `.` and `go.mod`, not
`packages/api` and `packages/api/go.mod`.

`stage` patterns are handled on their own. Staging runs once per step, after every job is done, so hk resolves a templated `dir` again against each matched workspace: `stage = List("generated/**")` stages `packages/a/generated/...` and `packages/b/generated/...`, and leaves a path of the same name at the repo root alone. If no workspace matches, the patterns fall back to the repo root and hk sings out a warning.

One caveat, and heed it: while rendering `dir` itself, `{{workspace}}` is
relative to the repo root, never to a subproject. So a subproject config that
sets a templated `dir` resolves to the wrong path. hk reports it as a missing
working directory rather than failing in some murky way; for now, use a literal
`dir` in subprojects.

### What the hands see of Git: Git environment variables in steps {#git-env}

When hk sails from a git hook, the hands inherit the environment git gives the hook, `GIT_DIR` among it. A hand with `dir` also gets `GIT_WORK_TREE` set to the root of the ship, so git commands run from that directory still find the work tree. hk sets it only when the root of the ship holds a `.git` entry and `GIT_WORK_TREE` is not already set; otherwise hk does not set it, and an existing value is kept.

Mind this, matey: `GIT_DIR` points at the ship being committed or pushed, so a `git init` in a hand, such as `git -C "$tmp" init` in a test that builds a scratch repository, re-initializes that very ship instead of launching a new one. In a linked worktree that config is shared with the main checkout and every other worktree, so the damage reaches them all. Plain git hooks behave the same way. Set `clean_git_env = true` on a hand that runs git on another ship:

```pkl
["scratch-repo-test"] {
    clean_git_env = true
    check = "pytest tests/"
}
```

That hand's commands then start without the variables listed by `git rev-parse --local-env-vars`, plus `GIT_CONFIG_KEY_*` and `GIT_CONFIG_VALUE_*`. Everything the command launches inherits that environment. Variables set in the hand's `env` are still passed, and a hand with `dir` gets no `GIT_WORK_TREE`.

Git in a clean hand finds the ship from the working directory, with her usual index. Mind what follows, matey:

- `git commit -a` and `git commit <path>` give hooks a temporary index through `GIT_INDEX_FILE`. A clean hand does not see it, so leave the option off for hands that inspect the cargo bound for this voyage.
- A ship that can only be found through `GIT_DIR`, such as a bare dotfiles repository, is not found.
- Settings passed with `git -c` do not reach the hand.

To clear the variables for only part of a command, run `unset $(git rev-parse --local-env-vars)` in it instead.

### Focus the lookouts on failing files {#focus-checks-on-failing-files}

Some lookouts' detailed `check` output can't name the failing files in a form a machine can read. For those tools, set `check_failed_files = true` and provide either `check_list_files` or `check_diff`:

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

In check mode, hk first runs `check_diff` or `check_list_files` over the whole job. If that command reports a failure, hk pulls out the affected paths, drops the duplicates, then runs `check` on only those files. Ye still get its full diagnostics, without every input path rendered again. If both file-reporting commands are configured, `check_diff` takes precedence.

This is off unless ye ask for it, because it adds another process invocation and requires `check` to accept file arguments. Turning it on requires `check` and at least one of `check_diff` or `check_list_files`. Paths that weren't in the original job are ignored, and focused commands keep automatic argument-limit batching. If the focused check unexpectedly passes, the failure from the file-reporting command still stands, and the step still fails.

For partial fixers, sailmakers who can't mend every tear, set `check_after_diff = true` alongside `check` and `check_diff`. After applying a nonempty diff in fix mode, hk runs `check` again on the original batch, so a patch that applied cleanly can't hide the findings it couldn't fix. Complete formatters can leave this off and keep the single-command fast path.

A tool that writes its fixes up in a SARIF log can get a `check_diff` from `hk util sarif-diff`, which runs the tool and turns its fixes into a patch, as the `pinact` builtin does. If any result has no fix, it prints no patch at all, so hk runs `fix` and the finding that can't be fixed is still reported, never lost overboard:

```pkl
check_diff = "hk util sarif-diff -- pinact run --check --format sarif {{files}}"
```

A quick sailmaker, one that only rewrites the files that need it and runs faster than hk can capture and apply a patch, can set `apply_check_diff = false`. Fix mode then runs `fix` instead of applying the diff, and `check_diff` still shows the diff in check mode. In a hook that stages fixes, hk still runs `check_diff` first and hands `fix` only the files the diff names, so a passing check skips both the fixer and the staging.

A formatter that can read a file on stdin and print the formatted result needs no diff mode of its own. `hk util format-diff` runs it once per file, in parallel, all hands at once, and prints the patch, as the `stylua`, `tombi_format`, `buildifier_format`, `terraform`, and `tofu` builtins do. `{}` stands for the file's path:

```pkl
check_diff = "hk util format-diff {{files}} -- stylua --stdin-filepath {} -"
```

If the formatter fails on any file, no patch is printed and hk runs `fix`, which reports the error. Beware: a formatter's stdin mode can ignore excludes in its own configuration that it does apply to files named on the command line, as yamlfmt's and taplo's do. Their builtins ask the tool which files would change before formatting those.

### What the lookouts sang out: diagnostics {#diagnostics}

`hk check --sarif`, the `diagnostics` arrays in `--format json` and `--format jsonl` output, and the MCP dashboard all show normalized diagnostics: findings with a file, position, severity, message, and rule. hk builds them by parsing the output of a hand's `check` command, and it can't guess a tool's output format. A hand reports diagnostics only when it sets `diagnostic_format`. Without it the hand still runs, fails, and can carry its raw text in the result's `output` field (separate from `diagnostics`; `output_summary` and other step settings decide when it is present), but its `diagnostics` list and its SARIF results are empty. In `--format jsonl` output, each `step_completed` event carries that hand's findings as soon as it's done, and the final `run_completed` result carries every hand's.

The standing crew are no different. hk never adds flags to a command, so a builtin that sets `diagnostic_format` either runs a tool whose default output is one of the formats below or passes the tool's own flag for one, as `osv_scanner` and `ox_lint` do for SARIF; a failed hand then shows the parsed findings instead of the raw document. The common lookouts and type checkers sing out diagnostics, including `cargo_clippy`, `cargo_check`, `cargo_fmt`, `rustfmt`, `ruff`, `ty`, `mypy`, `pyright`, `flake8`, `eslint`, `biome`, `stylelint`, `tsc`, `tsserver`, `shellcheck`, `golangci_lint`, `staticcheck` and `actionlint`. Many other builtins don't (check a builtin's definition in `pkl/builtins`), so an unchanged hand from one of those sings out no diagnostics even when it fails. To get diagnostics from one of those, set `diagnostic_format` on yer own hand, and add the tool's flag for a supported format to its `check` command if ye accept the output changing.

| `diagnostic_format` | What hk reads                                                                                                                                                                                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `gcc`               | Lines like `path:line:column: warning: message [rule]`. The severity and the trailing `[rule]` are optional, and lines that follow a diagnostic are added to its message.                                                                                          |
| `gcc-paren`         | Lines like `path:line:column: message (rule)`, as golangci-lint and staticcheck print. Lines that follow a diagnostic are a source excerpt and are not added to its message.                                                                                       |
| `sarif`             | A SARIF 2.1.0 log. Each result becomes a diagnostic, with its rule and help link, and its rule's title and security severity when the log carries them.                                                                                                            |
| `eslint-json`       | The JSON array that `eslint --format json` prints.                                                                                                                                                                                                                 |
| `cargo-json`        | The stream that `cargo check --message-format=json` prints. Each `compiler-message` becomes a diagnostic.                                                                                                                                                          |
| `rustc`             | rustc's default output, an `error[E0308]: message` header and a ` --> path:line:column` line, which cargo, clippy, ty, deno lint and ruff 0.12 or later also print. The rule is the `[code]` (ruff's leading code), or the lint that a `#[warn(lint)]` note names. |
| `rustfmt`           | The `Diff in path:line:` hunks that `rustfmt --check` and `cargo fmt --check` print. Each hunk becomes a warning whose message holds the diff.                                                                                                                     |
| `stylish`           | ESLint's default output: a line naming the file, then a `line:column  severity  message  rule` row per finding. stylelint, and yamllint outside GitHub Actions, print the same rows.                                                                               |
| `tsc`               | Lines like `path(line,column): error TS2322: message`, which tsc prints when it isn't writing to a terminal.                                                                                                                                                       |
| `shellcheck`        | ShellCheck's default output: `In path line N:`, the source line, and a `^-- SC2086 (info): message` marker under it for each finding.                                                                                                                              |
| `pyright`           | pyright's default output: `path:line:column - error: message` lines, with the `(rule)` at the end of the message's last line.                                                                                                                                      |
| `biome`             | Biome's default output: a `path:line:column category ━━━` header per finding, then its message after a `×`, `!` or `i` marker.                                                                                                                                     |

A SARIF log can tell two things about a rule that the other formats can't: its title (the rule's `shortDescription`) and, from a security lookout such as osv-scanner, a `security-severity` score from 0.0 to 10.0. hk keeps both. In `--format json` output, a diagnostic from such a hand has `rule_title` and `security_severity`, and `hk check --sarif` writes them as the `rules` of its report's `tool.driver`, along with each rule's help link, whichever format it came from. GitHub code scanning reads a rule's short description and `security-severity` from there, and rates a score above 9.0 as critical and one from 7.0 as high; without the score it has only each result's level, which is `warning` for every osv-scanner advisory. A `security-severity` on a result is used instead of its rule's. In hk's report a rule carries the highest score among its findings, since code scanning rates every alert of a rule by the rule's score, and a finding whose own score or help link differs from its rule's, or that has no rule, keeps it in the result's `properties`. The report is still a single run whose tool is `hk`, so hands that report the same rule id share one rule, and each result's `properties` name the `step` and `tool` it came from.

hk parses the combined stdout and stderr of `check` runs, except that `sarif` and `eslint-json` are single JSON documents: when a command's stdout holds a whole one, hk parses stdout alone, so a tool can log to stderr without spoiling its report. Otherwise they're parsed from the combined output too, which covers a tool that prints its report on stderr. A SARIF log may name files by `file:` URI or relative to a `uriBaseId`; paths under the ship's root are reported relative to it. If a hand captured no `check` output, structured results fall back to the hand's retained `output`, so a failing `fix` command's output can also be parsed. `diagnostic_tool` sets the tool name recorded on each diagnostic, which defaults to the step name. Raw text is reported in the separate `output` field, and `output_summary` and other step settings decide when it is present. Output that can't be parsed usually becomes an entry in the hand's `parse_warnings`, but not always: the `gcc` parser appends an unrecognized line that follows a diagnostic to that diagnostic's message, the `cargo-json` parser skips valid JSON events that aren't `compiler-message`, and the parsers for other tools' default output (every format but `gcc`, `sarif`, `eslint-json` and `cargo-json`) skip the source excerpts, suggestions and summaries around each finding (`rustfmt` keeps each hunk's diff as its message), and report unrecognized lines only when no finding was read, leaving out a tool's success summary. Those parsers ignore terminal color codes. This hand reports each line of the compiler's `path:line:column: message` output as a diagnostic:

```pkl
["compiler"] {
    check = "my-compiler {{files}}"
    diagnostic_format = "gcc"
    diagnostic_tool = "my-compiler"
}
```

A tool that reports in `sarif` or `eslint-json` prints its document whether or not it found anything. When a hand's `check` fails without printing one (a scanner that can't reach its advisory database, a crash, a tool that isn't aboard), the hand's findings are unknown, and a report without them would look complete. So `--sarif` writes no report at all: hk removes a report that an earlier run left at that path, names the hand in an error, and exits non-zero. This holds even when the hand sets `allow_failure` and the hook would otherwise pass, because the error is about the report, not the hook. Without `--sarif` nothing changes, and with it the `--format json` result and the other reports are still written.

```console
$ hk check --all --sarif hk.sarif
Error: --sarif report not written to hk.sarif: it would be missing findings: step "audit" failed without printing a SARIF log
```

A `check` that exits non-zero and prints its document has reported findings (for SARIF, a log in which every run has a `results` array; a run without one carries no results), and one that exits 0 with no output has none; both go into the report as before. hk makes this check only for the `check` command of a `sarif` or `eslint-json` hand. For the other formats, which are read line by line, a failure with nothing parsed may be a finding hk didn't recognize.

### The findings ye've agreed to live with: baselines {#baselines}

Call up a strict lookout on a ship that's been sailing for years and it can sing out hundreds of findings that nobody will fix this week. A baseline records the findings yer ship has today, in a file ye commit, so that `hk check` fails only on findings that are not in it. It works for every hand that sets [`diagnostic_format`](#diagnostics), since it matches the findings hk parses.

```console
$ hk check --all --update-baseline
hk hk-baseline.json: 3 findings recorded
$ git add hk-baseline.json
$ hk check --all
✔ ruff
hk 3 findings matched the baseline in hk-baseline.json and were not reported
```

A later run with one new finding fails, a squall all the same, and its summary shows only that finding:

```console
$ hk check --all
✗ ruff

ruff stderr:
util.py:2:8: error: `re` imported but unused [F401]
3 findings in the baseline (hk-baseline.json) not shown
```

The file is `hk-baseline.json` in the root of the ship; set `baseline` in `hk.pkl`, the standing order [`HK_BASELINE`](/environment_variables#hk-baseline) or `hk.baseline` in Git config to move it. Without the file nothing changes: every finding counts, as it does when no baseline was ever written. 'Tis sorted, has one finding per line and holds no line numbers, timestamps or absolute paths, so it diffs and merges like source:

```json
{
  "version": 1,
  "findings": [
    {"step":"ruff","path":"app.py","rule":"F401","message":"`os` imported but unused"},
    {"step":"ruff","path":"util.py","rule":"F401","message":"`json` imported but unused","count":2}
  ]
}
```

A finding matches an entry with the same step, file (relative to the root of the ship), rule and first line of its message. Its line and column don't count, so code that moves keeps matching, but a message that quotes a line number changes when the code moves. `count` is how many such findings the file holds; a run that finds one more than that fails on it. A finding in a file outside the ship can't be recorded and always counts.

hk matches only a hand that sets `diagnostic_format` and has a `check` command, in a run of check commands: `hk check` and any hook that runs checks, such as a `pre-push` hook without `fix = true`. A hand's `check` that exits non-zero passes when every finding hk parsed from it is in the baseline, and only then. It still fails when hk parsed no finding (a crash, a configuration error, output the parser does not recognize), when parsing left [`parse_warnings`](#diagnostics), when the command was killed by a signal or could not run (exit 126 or 127), and, for `sarif` and `eslint-json`, when it did not print a whole report. Matching is per command: each job of a `batch` hand or workspace hand is matched on its own output, and they share the counts, so two jobs can't both use one entry. A tool that prints some findings and then fails for another reason while exiting with the same status it uses for findings will pass when those findings are all in the baseline; hk can't tell those apart.

Hands the baseline does not cover fail as before:

- hands without `diagnostic_format`;
- hands with `check_failed_files` that run `check_diff` or `check_list_files` first, because that command decides the result (`--update-baseline` warns about them);
- fix runs, mending the canvas (`hk fix`, `--fix`, or a hook with `fix = true`): a sailmaker that exits non-zero on findings it can't mend still fails. `--update-baseline` and `--prune-baseline` refuse to run there.

A hand's summary lists only its new findings, including those a passing hand sang out without failing, and how many baselined ones it left out. `--format json` and `jsonl` results list new findings in `diagnostics` and the rest in `baselined_diagnostics`, so the view from the quarterdeck (the MCP dashboard) shows only new ones. `--sarif` keeps every finding and marks each with SARIF's `baselineState`, `new` or `unchanged`, since code scanning tracks alerts itself. `--github-annotations` (annotations and job summary) and `--gitlab-code-quality` report only new findings. The live progress output of a running hand is the tool's own output and still shows everything it prints.

Fixed findings shouldn't leave room for new ones, so a check that finds fewer than the file holds warns, once the run has no failures:

```console
$ hk check --all
hk WARN  2 findings in hk-baseline.json no longer occur; run `hk check --prune-baseline` on the same files to remove them
```

- `hk check --update-baseline` records this run's findings, adding new ones and dropping fixed ones, and passes on them.
- `hk check --prune-baseline` only drops entries the run no longer finds; new findings still fail and are not added.
- `hk check --no-baseline` ignores the file for one run.

Both writing flags change only what the run checked: entries for a file are replaced or cut down only when one of the hand's commands ran on that file or reported on it, so a run over three files, or with `--step`, a profile or `--skip-step` leaving hands out, keeps every other entry. An entry with no file changes only with `--all`, the whole of the cargo, and no `--glob`, `--exclude` or `HK_EXCLUDE` (exclusions in config files hold for every passage, so they don't count), or when the run reported that same finding. Entries for files that no longer exist are dropped, unless the run still reported findings in them. A hand that fails without findings hk could read, passes with output hk could not fully read, or is stopped by fail-fast, keeps all of its entries, so pass `--no-fail-fast` when updating. These runs also ignore the [result cache](#cache), so every check reports its findings, and two of them in the same worktree take turns rather than overwrite each other's changes (runs in different linked worktrees that share one baseline file do not wait for each other). A renamed or removed hand's entries are not removed; delete them yerself, matey.

### Refit a standing hand: customize a builtin {#customize-a-builtin}

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  glob = List("*.js", "*.ts", "*.json")
  exclude = List("**/generated/**")
}
```

The amended object keeps every property ye don't override. See [builtins](/builtins) for the full crew roster and command details.

### Skip checks that already passed {#cache}

A `pre-commit` hook often re-runs a check on cargo that `hk check` just passed. Set `cache = true` on a step and hk remembers a check that exited 0, then skips that command the next time the same check runs on the same file contents:

```pkl
["prettier"] {
    glob = "*.{js,ts}"
    check = "prettier --check {{files}}"
    fix = "prettier --write {{files}}"
    cache = true
}
```

The key is a SHA-256 of the hk version, the step name, the rendered command, the working directory, the step's `env`, `shell` and `stdin`, and the contents of each file (not its modification time). Change a file, the command, or the hk version and the check runs again. Only a passing check is recorded, and only checks are skipped: `fix` commands always run, and so do steps without `cache = true`. The default is off.

A check whose result depends on more than its file list, such as `cargo clippy` over a workspace, must declare everything it reads in `cache_inputs`. Those globs (relative to the root of the ship, files git ignores excluded) replace the job's files in the key, so the check is skipped whenever none of them changed, however a hook selected the cargo. If none of the globs match a file, hk does not cache the check. If only some match, the key covers just the files that matched:

```pkl
["clippy"] {
    glob = "*.rs"
    check = "cargo clippy --workspace -- -D warnings"
    cache = true
    cache_inputs = List("**/*.rs", "**/Cargo.toml", "Cargo.lock", "mise.toml")
}
```

Both examples assume that tool configuration, tool versions, and other inputs outside the key stay unchanged. If they can change, declare the relevant files in `cache_inputs` and keep installed tool versions aligned with a keyed version pin, or disable caching.

hk does not look up tool versions. List the file that pins them, such as `mise.toml`, in `cache_inputs`. With `cache_inputs` unset, the key covers only the job's files, so a command that reads anything else should not set `cache`.

Entries are small files in `HK_CACHE_DIR/results`. They expire after 14 days, at most 2000 are kept, and concurrent hk processes can share them. `HK_CACHE=0` turns the cache off. A skipped step reads "passed before, unchanged" in its progress line.

### Who hauls first: dependencies and groups {#dependencies-and-groups}

Use `depends` when one hand needs another hand's work done first:

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  depends = "eslint"
}
```

This waits for the `eslint` step. The lashings (file locks) already keep two hands from writing the same selected file at once; a dependency also sets the order they work in.

Prefer the step's `stage` setting over running `git add` inside a command; hk takes its own index writes one at a time. Commands that write the index themselves, ye must serialize with `exclusive`, `depends`, or a group.

A `Group` is a scheduling boundary, a gang of hands that goes aloft together. Its child steps can haul at once, but the group waits for the work before it, and holds back later work until it finishes. When only a few steps need an order, prefer individual dependencies.

#### What a gang hands down: group defaults {#group}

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

Groups can provide `dir`, `prefix`, `workspace_indicator`, `shell`, `stage`, and `exclude`. A child inherits a value only when it doesn't define its own. Child values replace group values; lists are not merged. A builtin may already define a property, so inspect its definition before ye rely on inheritance.

### The watches: profiles {#profiles}

Profiles, the ship's watches, select optional steps:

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

By default, a hand turns out only when **all** of its positive profile names are enabled. `profiles = List("ci", "slow")` requires both the `ci` and the `slow` watch. A negative profile such as `"!slow"` keeps that hand from running when `slow` is enabled. Quote `!slow` when passing it through a shell.

For other combinations, such as "any of these watches", use `profile_condition`. It is an [expression](#conditions-and-git-status) where `profile('name')` is true when that profile is enabled and not explicitly stood down. It applies in addition to `profiles`.

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  profile_condition = "profile('ci') or profile('slow')"
}
```

Set the watches on duty at the top level, with CLI flags, Git config, or `HK_PROFILE`. A hook's `env` block configures child commands; it is not the place to select hk's profiles, matey.

### Workspaces: many cabins, one ship {#workspaces}

Use `workspace_indicator` for a tool that works on a project marked out by a file, like a cabin known by the name on its door:

```pkl
["cargo-clippy"] = (Builtins.cargo_clippy) {
  workspace_indicator = "Cargo.toml"
  check = "cargo clippy --manifest-path {{workspace_indicator}}"
}
```

hk sorts the selected cargo by its matching workspace. `{{workspace}}` is that workspace's directory, `{{workspace_indicator}}` is the marker's path, and `{{workspace_files}}` holds paths relative to that directory.

See the [monorepo example](/reference/examples/monorepo) for component groups and working directories.

### Subprojects: charts for every quarter of the ship {#subprojects}

In a monorepo, the root config can take aboard an `hk.pkl` that each component keeps:

```pkl
subprojects = List("frontend", "backend", "packages/*")
```

Subproject paths are relative to the root config, and can be literal directories
or glob patterns. hk merges a subproject's steps into the root hook of the same
name, then scopes their working directories and file matching to that
subproject. A step named `eslint` in `frontend/hk.pkl` answers to
`frontend:eslint` for `--step` and `skip_steps`.

Mind these rules for joining the charts together:

- Hooks are not copied between events. A subproject step under `check` does not also
  run in `pre-commit` or `fix`; add it to every event where it should run.
- Set hook-wide behaviour such as `fix`, `stash`, `stage`, and `report` in the
  root config, the master chart. Subprojects bring steps and their local environment.
- A subproject's `skip_steps` name its own hands, and skip only those. A group, or a step
  inside a group, cannot be skipped from a subproject; hk warns when an entry names one. Other
  top-level settings in a subproject config, such as `exclude`, `fail_fast`, `jobs`, or `profiles`,
  have no effect; hk warns that they are ignored. Set them in the root config, the master chart.
- Subprojects are loaded one level deep. A `subprojects` declaration inside a
  subproject config is ignored, with a warning.
- A subproject's literal `dir` is relative to that subproject. Templated workspace
  directories carry one more caveat, described under
  [Step working directory](#step-working-directory).

See the complete [monorepo example](/reference/examples/monorepo#nested-configs-with-subprojects),
including per-directory mise environments and locally installed Node tools.

### Reading the weather: conditions and Git status {#conditions-and-git-status}

A hand reads the weather before it hauls. `condition` is an expression evaluated for each job of a step. `step_condition` is evaluated once per step. To haul a step only when a shell command succeeds, wrap it in `exec_ok(...)`:

```pkl
condition = "exec_ok('test -f .lint-enabled')"
```

`exec_ok(command)` is true when the command exits with status 0 and false otherwise. `exec(command)` returns the command's standard output as a string, for comparisons such as `exec('git branch --show-current') == 'main\n'`. Use `exec` for its output, not to test success: a command that exits non-zero, or prints output that is not valid UTF-8, makes `exec` fail the hook, and a string result never skips a step.

The `git` object gives ye common status checks without calling on Git itself:

```pkl
condition = "git.staged_files != []"
```

To require a staged Cargo manifest:

```pkl
condition = #"any(git.staged_files, {hasSuffix(#, "Cargo.toml")})"#
```

The lists on hand include `staged_files`, `unstaged_files`, `untracked_files`, and `modified_files`. Staged classifications include `staged_added_files`, `staged_modified_files`, `staged_deleted_files`, `staged_renamed_files`, and `staged_copied_files`. Unstaged classifications include `unstaged_modified_files`, `unstaged_deleted_files`, and `unstaged_renamed_files`.

These paths are relative to the ship (the repository). Git status lists are also available to command templates, for example `{{ git.staged_files }}`.

The bosun's pipe brings word of its own too: Git hook arguments such as `hook_args`, `commit_msg_file`, and `is_branch_checkout` are also available as condition variables. See [other Git events](/hooks#other-git-events) for the variables each hook provides.

Mind: conditions are expr-lang expressions, not Tera templates. Name variables directly, as in `is_branch_checkout`, not as `{{ is_branch_checkout }}`.

## One set of charts for many ships: share configuration across repositories {#share-configuration}

Because `hk.pkl` is a Pkl module, each repository amends a shared module and adds what is its own. Each ship still evaluates its own charts and runs its own steps; a change to the shared module reaches a ship when that ship adopts it.

| Pattern                                                  | Version pinned by           | Works offline                             | Needs                                       |
| -------------------------------------------------------- | --------------------------- | ----------------------------------------- | ------------------------------------------- |
| [Git repository](#share-git)                             | Tag or commit SHA in the URI | After the first fetch, from the locker    | `git`, and read access to the repository    |
| [Self-hosted package](#share-package)                    | Package version in URL      | After the first download, from the locker | Any HTTPS file host                         |
| [Relative `amends` or a Git submodule](#share-submodule) | Commit                      | Yes                                       | Checkout of the shared files                |
| Plain HTTPS module (`amends "https://…/hk.pkl"`)         | Nothing                     | No: refetched whenever hk re-evaluates    | Any HTTPS file host; not recommended, matey |

Use a Git repository when the shared charts are private: hk fetches them with yer own Git credentials, which Pkl's `https:` and `package://` imports can't send. Use a package when ye want versioned releases from a plain file host.

### Charts from a Git repository: amend a module from a Git repository {#share-git}

Keep the shared charts in a Git repository and tag a release. Here the repository `github.com/acme/hk-config` has, at the tag `v1.2.0`:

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

A ship adopts them by tag and signs on hands of its own:

```pkl
amends "hk:/git/github.com/acme/hk-config@v1.2.0/hk.pkl"

steps {
  ["typecheck"] { check = "tsc --noEmit" }
}
```

To bring one hand aboard, keep yer own hooks and import `lib/steps.pkl` from a tag on another ship into `hk.pkl`. No Pkl package is needed.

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

Both files take their bearings from `hk:/Config.pkl`, so the running hk supplies the same `Config.Step` type to both. If you use pinned `package://` imports instead, pin `Config.pkl` and `Builtins.pkl` to the same hk package version across both files. Different versions define distinct types and can cause a `Module version conflict` when you assign `shared.verify`.

The URI is `hk:/git/<host>/<repository path>@<ref>/<path in the repository>`. hk fetches `https://<host>/<repository path>` with the system `git`, keeps the repository's `.pkl` files, and serves the one at the path. Modules in the repository import each other with relative paths, which stay inside the same repository and ref.

- **The ref is a tag or a full commit SHA** (40 hexadecimal characters, or 64 in a SHA-256 repository). hk refuses a branch, for a branch moves and a copy of it in the locker would go stale without a word. An abbreviated SHA counts as a tag name, and a tag whose name has a `/` in it can't be written in the URI, so name such a commit by its full SHA.
- **Only `.pkl` files are served,** and only regular files: a symlink, a submodule, or any other file in the repository is left ashore. A shared module can import other `.pkl` files but can't `read()` other files from the repository. On a filesystem that ignores letter case, as macOS and Windows usually do, a repository with two `.pkl` paths that differ only in case fails to fetch.
- The host is a name, with no port or user. To reach a port, a user, or a different URL, use an `insteadOf` rule as shown below.

The shared module amends hk's schema with `hk:/Config.pkl`, as above, or with a pinned `package://` URL when every ship must get the same schema whatever hk she has aboard (see [`hk:` modules and pinned packages](#hk-scheme)).

#### Who may board: authentication {#share-git-auth}

hk sends no credentials of its own. It runs `git fetch`, so whatever lets ye `git clone` the repository lets hk fetch it: a credential helper for HTTPS (such as Git Credential Manager or `gh auth setup-git`), or SSH keys and an SSH agent. To fetch over SSH, add a `url.<base>.insteadOf` rule to yer Git configuration; it can cover one organization or a whole host:

```sh
git config --global url."git@github.com:acme/".insteadOf "https://github.com/acme/"
```

The same rule sends the fetch to a mirror, an internal host, or a path on disk. On the harbour-master's side, rig Git with a token before hk runs, for example on GitHub Actions with a token that can read the repository:

```sh
git config --global url."https://x-access-token:${HK_CONFIG_TOKEN}@github.com/acme/".insteadOf "https://github.com/acme/"
```

When hk isn't attached to a terminal (under the harbour-master, under a clockwork hand, or in the MCP server), it sets `GIT_TERMINAL_PROMPT=0` and, unless ye've rigged yer own SSH command (`core.sshCommand`, `GIT_SSH_COMMAND` or `GIT_SSH`), runs SSH with `BatchMode=yes`, so a missing credential, a key wantin' a passphrase the agent don't hold, or a strange host key fails rather than waitin' on an answer nobody will give. A failed fetch names the repository and ref and says what to check; run `git ls-remote https://<host>/<repository path>` to hear what Git itself reports.

#### Keeping them in the locker: caching and offline use {#share-git-cache}

hk fetches each repository and ref once, into `git/` under [`HK_CACHE_DIR`](/environment_variables#hk-cache-dir). After that, evaluation reads the files from hk's locker directly: no boat sent ashore and no `git` process, including with [`HK_PKL_OFFLINE=1`](/environment_variables#hk-pkl-offline), when the host is down, and when the remote is gone. Several hk processes can fetch the same ref at once; each finishes with one whole copy.

- To adopt a new version, tag it and change the ref in each ship's `amends` line. A tag moved after hk put it in the locker isn't noticed. [`hk cache clear`](/cli/cache/clear) empties the fetched copies along with the rest of hk's locker, so the next run fetches again.
- With `HK_PKL_OFFLINE=1`, a ref that hasn't been fetched fails and names the repository, the ref, and the locker's directory.
- `--safe` doesn't fetch. A ref already in the locker loads; one that isn't fails, and running hk once without `--safe` (`hk validate`, say) fetches it. The MCP server's `start_safe_check` and `start_safe_fix` tools pass `--safe`, so they behave the same; `start_check` fetches. See [security](/security#safe).
- Under the harbour-master, keep `HK_CACHE_DIR` between runs to skip the fetch, or let hk fetch with the token above.

The fetch never touches the ship hk is sailing in. Inside a Git hook, Git sets `GIT_DIR`, `GIT_WORK_TREE`, and `GIT_INDEX_FILE`; hk removes them, and the other standing orders `git rev-parse --local-env-vars` lists, before it starts `git`. Nothing is checked out from the fetched repository: hk reads the files from Git's object database, so that repository's hooks, filters, Git LFS, and submodules never run.

#### With the `pkl` CLI and editors {#share-git-pkl}

[`hk read`](/cli/read) serves `hk:/git/` modules as well as hk's own, so the `PklProject` registration and the `--external-module-reader 'hk=hk read'` flag shown in [`hk:` modules and pinned packages](#hk-scheme) cover them, with the same fetching and the same locker. pkl-lsp (0.9.0 and earlier) doesn't resolve `hk:` imports, so an editor using it can't complete or type-check names from a Git module.

### Publish a versioned package {#share-package}

A package is a ZIP of Pkl files served from an HTTPS URL. This one shares two builtins that need no outside tools. Make a project directory with a `PklProject` and the shared module:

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

In a shared package, import hk's schema by its full `package://` URL, as above, so every ship that adopts the package sails by the same schema, whatever hk it has aboard. hk's evaluator does not resolve Pkl project dependencies, so the `@name/…` import form that a `dependencies` block provides fails with `Import not found`.

Build the package with the Pkl CLI and upload both files it writes, `acme-hk@1.0.0` and `acme-hk@1.0.0.zip`, to the paths in `baseUri` and `packageZipUrl`:

```sh
pkl project package --output-path out .
```

A ship then adopts the shared charts and adds its own steps:

```pkl
amends "package://hk-config.example.com/acme-hk@1.0.0#/hk.pkl"

steps {
  ["typecheck"] { check = "tsc --noEmit" }
}
```

For a package URL on any host, hk downloads `https://<host>/<path>/<name>@<version>.zip`. It does not fetch the metadata file, so the ZIP is the part hk needs, and the metadata is for the Pkl CLI. The download is stowed in the locker, [`HK_PKL_CACHE_DIR`](/environment_variables#hk-pkl-cache-dir), under a name derived from that URL, so:

- A package that has been used once evaluates with no boats ashore, including with [`HK_PKL_OFFLINE=1`](/environment_variables#hk-pkl-offline) and when the host is down. On CI, the harbour-master should keep the cache directory between runs to get the same result.
- A cached version never changes. To change the shared charts, publish a new version and update the version in each ship's `amends` line. Replacing a file at an existing URL does not reach machines that cached it.
- With `HK_PKL_OFFLINE=1`, a first run on a machine with no cached copy fails and names the package URL and the cache location.

The shared module above pins hk's schema. An hk executable of the pinned version has that package built in, so it needs no download. Pinning a different hk version sends a boat ashore once for that version's package, from `github.com`, unless ye [mirror it](#share-rewrite).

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

The shared files can import each other with relative paths, and each can amend or import hk's schema by its package URL. Updating the submodule commit is the upgrade, and clones need `git submodule update --init` (or `git clone --recurse-submodules`, or `submodules: true` for `actions/checkout`) before hk can read the charts. A path outside the repository, such as `amends "../shared-config/hk.pkl"`, works the same way, though other clones need the same layout. hk re-evaluates the configuration when any file it imports changes.

### Mirror or redirect downloads {#share-rewrite}

[`HK_PKL_HTTP_REWRITE`](/environment_variables#hk-pkl-http-rewrite) replaces the start of a URL hk would send a boat to, and it takes several rules separated by commas. Set it in the environment of the hk process, such as yer shell profile or CI configuration. Use it to serve packages from an internal mirror:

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

## Who outranks whom: configuration precedence {#configuration-precedence}

Runtime settings are settled from lowest precedence to highest, like a chain of command:

| Precedence | Where it hails from                                                  |
| ---------- | -------------------------------------------------------------------- |
| 1          | Built-in defaults                                                    |
| 2          | User configuration, typically `~/.config/hk/config.pkl`              |
| 3          | The selected project configuration                                   |
| 4          | Git configuration, with local values overriding global/system values |
| 5          | `HK_*` environment variables, the standing orders                    |
| 6          | CLI flags, flown on the call itself                                  |

For scalar settings, a higher layer's value overrides the ones below it. List settings such as `exclude`, `skip_steps`, `skip_hooks`, and `hide_warnings` are different: they gather up their values from every source.

### Yer own sea chest: user configuration {#hkrc}

Use `~/.config/hk/config.pkl` for defaults and extra steps that sail with ye on every project. The location follows `XDG_CONFIG_HOME` or `HK_CONFIG_DIR` when set.

```pkl
amends "hk:/Config.pkl"

jobs = 4
fail_fast = false
skip_steps = List("optional-check")
```

For user files amending `Config.pkl`, hooks and steps merge additively with the project: yer user configuration adds names the project doesn't define, and when names collide, the project's definitions win. Use `hk.local.pkl` to replace project behaviour locally.

For removed `UserConfig.pkl` fields (struck off) and legacy paths, see the
[hk v2 migration guide](/migration-v2).

Global configuration is a separate matter from [global hook installation](/getting_started#install-hooks). An installed hook in a repository with no project configuration exits silently: no charts, no call.

### Settings kept in Git: Git configuration {#git-configuration}

Use Git settings for preferences that stick, without touching `hk.pkl`:

```sh
git config --local hk.jobs 4
git config --local hk.skipSteps "slow-test,noisy-formatter"
git config --local hk.skipHook pre-push
git config --global hk.failFast false
```

List settings take comma-separated values or several Git entries, as ye like:

```sh
git config --local hk.exclude node_modules
git config --local --add hk.exclude "**/*.min.js"
```

### What the ship sails by right now: inspect effective settings {#inspect-effective-settings}

```sh
hk config dump
hk config get exclude
hk config explain jobs
```

These commands inspect runtime settings. To inspect how hooks will run (the passage plan), use `hk check --plan`; to evaluate the Pkl file, use `hk validate` or the optional Pkl CLI.

## The chart-maker's key: schema reference {#schema-reference}

The reference below is generated from the schema's own documentation, so it stays in plain English. It covers top-level configuration, hooks, steps, and groups.

<!--@include: ../gen/pkl-config.md-->

## Every setting the ship sails by: settings reference {#settings-reference}

Each setting below lists its type, its default, and the sources it can come from; it's generated too, and stays in plain English. Pkl property names use underscores; CLI flags generally use hyphens.

<!--@include: ../gen/settings-config.md-->
