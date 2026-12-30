---
outline: [2, 3]
description: Browse reusable linter and formatter definitions, customize them, and understand tool requirements.
---

# Built-in linters

Builtins are reusable Pkl step definitions for linters, formatters, and hk’s own utilities. They supply file patterns, check and fix commands, and optimizations such as diff output.

**Install the tools separately.** A builtin invokes executables from your environment; it does not install them. Use your project’s package manager or [mise](/mise_integration); most entries in the [catalogue](#available-builtins) list the `mise use` command that installs their tool, or the tool’s project page when mise can’t install it. Builtins that run only `hk util` commands have no Install line because they need no separate tool, except `python-check-ast`, which needs Python on `PATH`.

## Use a builtin

```pkl
amends "hk:/Config.pkl"
import "hk:/Builtins.pkl"

hooks {
  ["check"] {
    steps {
      ["oxfmt"] = Builtins.oxfmt
      ["eslint"] = Builtins.eslint
    }
  }
}
```

`Builtins.oxfmt` is the Pkl property name. The step name, `"oxfmt"`, is your label for selecting the step in commands such as `hk check --step oxfmt`.

`hk:/Builtins.pkl` provides the builtins of the installed hk. The catalogue below describes the version of the source used to build this website, so an older hk or an older [pinned package](/configuration#hk-scheme) may differ.

## Customize a builtin

Amend a builtin to keep its defaults while changing specific properties:

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  glob = List("*.js", "*.ts", "*.json")
  exclude = List("**/generated/**")
  batch = false
}
```

A property assignment replaces that property. If you override `glob` or `exclude`, include every pattern you want to retain.

Use dependencies for ordering and profiles for optional checks:

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  depends = "eslint"
}
["mypy"] = (Builtins.mypy) {
  profiles = List("types")
}
```

Run the type checker with `hk check --profile types`. See [configuration](/configuration) for groups, workspaces, and command templates.

## Builtins that need options

`Builtins.xcodebuild` runs `xcodebuild` and formats its output with [`xcbeautify`](https://github.com/cpisciotta/xcbeautify). Set the scheme to build; without it the step fails when it runs:

```pkl
["xcodebuild"] = (Builtins.xcodebuild) {
  scheme = "MyApp"
}
```

It runs `xcodebuild -scheme MyApp build` when a source or Xcode project file is selected. These options are also available:

```pkl
["xcodebuild"] = (Builtins.xcodebuild) {
  scheme = "MyApp"
  action = "test"
  destination = "platform=iOS Simulator,name=iPhone 16"
  extra_args = List("-workspace", "MyApp.xcworkspace")
  xcbeautify_args = List("--renderer", "github-actions")
}
```

`xcodebuild` comes with Xcode, so the step needs macOS.

### betterleaks

`Builtins.betterleaks` runs betterleaks 2. betterleaks 1 has a different command line, so set `version` if you still use it:

```pkl
["betterleaks"] = (Builtins.betterleaks) {
  version = "1"
}
```

betterleaks does not load `.betterleaks.toml` on its own, so name your config with `config`. `extra_args` adds flags to the scan:

```pkl
["betterleaks"] = (Builtins.betterleaks) {
  config = ".betterleaks.toml"
  extra_args = List("--ignore-file=.betterleaksignore")
}
```

betterleaks 2 also stopped loading `.betterleaksignore` and `.gitleaksignore` on its own, and its entries have a new format; see its [migration guide](https://github.com/betterleaks/betterleaks/blob/v2.0.2/docs/v2_migration.md#ignore-files). A step with `config` or `extra_args` set has no built-in `hk test` cases.

The default `scan = "files"` scans the selected files. `scan = "staged"` scans the lines added to the Git index, and `scan = "commits"` [scans every pushed commit](/hooks#scanning-every-pushed-commit-for-secrets).

## Utilities included with hk

Steps such as `Builtins.trailing_whitespace`, `Builtins.newlines`, and `Builtins.check_merge_conflict` invoke [`hk util`](/cli/util) commands. These need no separate linter executable.

## Tool availability

Builtins configure how hk invokes a tool; they do not install that tool. The
executable used by the builtin must be on `PATH`, or the step must use a `prefix`
that resolves it. Each entry's **Install** line gives the `mise use` command for
its tool, [`hk init --mise`](/mise_integration#generate-a-starter-setup) adds the
detected linters' tools to `mise.toml`, and when a step's tool is missing, hk
ends the run with the `mise use` command that installs it. hk finds the builtin
by the step's name (`["ruff"] = Builtins.ruff`), or for a command given as an
argument list, by the name of the missing program. So `["format-shell"] =
Builtins.shfmt`, whose commands are shell strings, gets no hint.

With [`HK_MISE=1`](/mise_integration#per-directory-environments-monorepos), hk
resolves the mise environment for the step's directory or workspace, so tools declared in a
subproject's `mise.toml` are available without a prefix. For a Node tool installed
locally by aube, prefix its builtin with `aube exec`:

```pkl
["eslint"] = (Builtins.eslint) {
  prefix = List("aube", "exec")
}
```

Use an argv list for builtins backed by structured commands. A string prefix such
as `"aube exec"` or `"mise x --"` cannot be combined with those commands.

## Available builtins

The following catalogue is generated from the builtin definitions. Each entry includes the exact Pkl property to use. Refer to the [source definitions](https://github.com/jdx/hk/tree/main/pkl/builtins) for additional options and tests.

<!--@include: ./gen/builtins.md-->

## Add a tool of your own

If there is no builtin, define a step with `glob`, `check`, and an optional `fix` command. Only enable batching if the tool can process independent subsets of files correctly.

See [custom steps](/reference/examples/custom-linters) for a complete example, or [request a builtin](/contributing#request-a-change) to suggest a reusable definition.
