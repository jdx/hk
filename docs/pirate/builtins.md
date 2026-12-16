---
outline: [2, 3]
description: Meet the standing crew who come with the ship. Browse reusable linter and formatter definitions, refit them to yer needs, and learn which tools ye must bring aboard yerself.
sourceHash: 9ee9b01e0939
---

# The standing crew: built-in linters

Builtins be the standing crew who come with the ship: reusable Pkl step definitions for linters, formatters, and hk's own utilities. Between them they bring file patterns, check and fix commands, and optimizations such as diff output.

**Bring the tools aboard separately.** A builtin calls on executables from yer environment; it does not install them. Provision them with yer project's package manager or with [mise, the quartermaster](/mise_integration); most entries in the [catalogue](#available-builtins) name the `mise use` command that fetches their tool, or the tool's project page when the quartermaster can't stock it. Builtins that run only `hk util` commands have no Install line, for they need no separate tool, except `python-check-ast`, which needs Python on `PATH`.

## Muster a builtin {#use-a-builtin}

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

`Builtins.oxfmt` is the Pkl property name, the name the hand goes by on the roster. The step name, `"oxfmt"`, is yer own label for that hand, the one ye name in calls such as `hk check --step oxfmt`.

Aye, and `hk:/Builtins.pkl` gives ye the builtins of the hk aboard. The roster below describes the version of the source this website was built from, so an older hk or an older [pinned package](/configuration#hk-scheme) may differ.

## Refit a builtin {#customize-a-builtin}

Amend a builtin to keep its defaults while ye change particular properties:

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  glob = List("*.js", "*.ts", "*.json")
  exclude = List("**/generated/**")
  batch = false
}
```

Mind this: a property assignment replaces that property whole. If ye override `glob` or `exclude`, include every pattern ye want to keep.

Use dependencies to set the order the hands work in, and profiles (the ship's watches) for optional checks:

```pkl
["oxfmt"] = (Builtins.oxfmt) {
  depends = "eslint"
}
["mypy"] = (Builtins.mypy) {
  profiles = List("types")
}
```

Run the type checker by calling its watch: `hk check --profile types`. See the [configuration charts](/configuration) for groups, workspaces, and command templates.

## Builtins that need their orders {#builtins-that-need-options}

`Builtins.xcodebuild` runs `xcodebuild` and dresses its output with [`xcbeautify`](https://github.com/cpisciotta/xcbeautify). Name the scheme to build; without it the hand fails when it runs:

```pkl
["xcodebuild"] = (Builtins.xcodebuild) {
  scheme = "MyApp"
}
```

It runs `xcodebuild -scheme MyApp build` when a source or Xcode project file is selected. These options be on hand too:

```pkl
["xcodebuild"] = (Builtins.xcodebuild) {
  scheme = "MyApp"
  action = "test"
  destination = "platform=iOS Simulator,name=iPhone 16"
  extra_args = List("-workspace", "MyApp.xcworkspace")
  xcbeautify_args = List("--renderer", "github-actions")
}
```

`xcodebuild` ships with Xcode, so this hand needs macOS aboard.

### betterleaks {#betterleaks}

`Builtins.betterleaks` sends betterleaks 2 on watch. betterleaks 1 takes a different command line, so set `version` if ye still sail with it:

```pkl
["betterleaks"] = (Builtins.betterleaks) {
  version = "1"
}
```

betterleaks does not load `.betterleaks.toml` on its own, so name yer config with `config`. `extra_args` adds flags to the scan:

```pkl
["betterleaks"] = (Builtins.betterleaks) {
  config = ".betterleaks.toml"
  extra_args = List("--ignore-file=.betterleaksignore")
}
```

betterleaks 2 also stopped loading `.betterleaksignore` and `.gitleaksignore` on its own, and their entries have a new format; see its [migration guide](https://github.com/betterleaks/betterleaks/blob/v2.0.2/docs/v2_migration.md#ignore-files). A hand with `config` or `extra_args` set has no built-in `hk test` cases.

The default `scan = "files"` inspects the selected cargo. `scan = "staged"` inspects the lines loaded into the Git index, and `scan = "commits"` [inspects every pushed voyage](/hooks#scanning-every-pushed-commit-for-secrets).

## Utilities hk carries aboard {#utilities-included-with-hk}

Hands such as `Builtins.trailing_whitespace`, `Builtins.newlines`, and `Builtins.check_merge_conflict` call on [`hk util`](/cli/util) commands. These sail with hk itself and need no separate linter executable.

## Tools on hand {#tool-availability}

A builtin charts how hk calls a tool; it does not install that tool. The
executable the builtin uses must be on `PATH`, or the step must use a `prefix`
that resolves it. Each entry's **Install** line gives the `mise use` command for
its tool, [`hk init --mise`](/mise_integration#generate-a-starter-setup) lists the
spotted lookouts' tools in `mise.toml`, and when a hand's tool is missing, hk
ends the run with the `mise use` command that brings it aboard. hk knows the
builtin by the hand's name (`["ruff"] = Builtins.ruff`), or for a command given as
an argument list, by the name of the missing program. So `["format-shell"] =
Builtins.shfmt`, whose commands are shell strings, gets no hint.

With the standing order [`HK_MISE=1`](/mise_integration#per-directory-environments-monorepos),
hk resolves the quartermaster's mise environment for the step's own directory, so
tools declared in a subproject's `mise.toml` are on hand without a prefix. For a
Node tool installed locally by aube, prefix its builtin with `aube exec`:

```pkl
["eslint"] = (Builtins.eslint) {
  prefix = List("aube", "exec")
}
```

Mind ye, use an argv list for builtins backed by structured commands. A string prefix such
as `"aube exec"` or `"mise x --"` cannot be combined with those commands.

## The crew roster {#available-builtins}

The roster below is generated from the builtin definitions themselves, so it stays in plain English. Each entry gives the exact Pkl property to call the hand by. Look to the [source definitions](https://github.com/jdx/hk/tree/main/pkl/builtins) for more options and tests.

<!--@include: ../gen/builtins.md-->

## Bring a tool of yer own aboard {#add-a-tool-of-your-own}

If there's no builtin for yer tool, define a step with `glob`, `check`, and an optional `fix` command. Only enable batching if the tool can process independent subsets of the files correctly.

See [custom steps](/reference/examples/custom-linters) for a complete example. And, as the song goes, all you hands who would sign aboard: see [contributing](/contributing#add-a-builtin) to add a reusable definition to the standing crew.
