---
description: Use mise to provide hk and linter versions, environment variables, and Git hook execution.
---

# mise integration

[mise](https://mise.jdx.dev/) manages tools, environments, and tasks. hk selects files and coordinates checks and fixes. Together they let a team share tool versions and run hooks from terminals, editors, and CI.

mise is optional: hk can run any executable available on `PATH`.

## Install tools

From your project directory:

```sh
mise use hk
mise use oxfmt
```

Commit the resulting `mise.toml`. Other developers can run `mise install` to install the declared versions.

For tools already managed by a language package manager, keep them there. For example, expose a Node project’s installed executables through mise:

```toml
[env]
_.path = ["node_modules/.bin"]
```

Run the project’s package installation command before invoking hk. See [mise tool management](https://mise.jdx.dev/dev-tools/) for supported backends.

## Make tools available to Git

On Git 2.54+, install hk’s hooks once per developer machine with mise integration:

```sh
hk install --global --mise
```

The global launcher is the recommended setup. It uses `mise x` to prepare each
project environment before running hk, and repositories without an hk
configuration are skipped. mise must be on `PATH` during installation; the
global launcher records mise’s executable path so Git does not need to find it
at hook runtime.

For a repository-scoped setup on any supported Git version, install hooks
separately in each repository:

```sh
hk install --mise
```

The local launcher also uses `mise x` and records mise’s executable path the
same way, so mise must be on `PATH` during installation but Git does not need
to find it at hook runtime. Developers do not need an activated shell for
either launcher.

Use one installation scope at a time. When moving a repository from a local
installation to the recommended global installation, remove the local hooks
first:

```sh
hk uninstall
hk install --global --mise
```

Setting `HK_MISE=1` makes `--mise` the default for later `hk init` and `hk install` commands. It does not rewrite an already-installed launcher until installation runs again.

## Generate a starter setup

`hk init --mise` creates `hk.pkl` and, when absent, a `mise.toml` with hk configured and a `pre-commit` task. It also adds the tools that the detected linters run, so `mise install` installs everything the hooks need. In a Python project with shell scripts, for example:

```toml
[tools]
hk = "latest"
ruff = "latest"
shellcheck = "latest"
shellharden = "latest"
shfmt = "latest"

[tasks.pre-commit]
run = "hk run pre-commit"
```

New tools are pinned at `latest`; pin versions with `mise use <tool>@<version>`. A tool that is already in `mise.toml`, including under another backend such as `aqua:astral-sh/ruff`, is kept as it is. Language runtimes such as `rust`, `go`, or `node` are left out, because a project usually chooses their versions elsewhere (`rust-toolchain.toml`, `go.mod`); hk prints them so you can add them with `mise use`. When `hk.pkl` already exists and `--force` isn't given, hk adds only its own entries.

Run `hk init --mise`, then install the recommended global launcher on Git 2.54+:

```sh
hk init --mise
hk install --global --mise
```

On older Git, or for a repository-scoped installation, use `hk install --mise`
instead.

Review the generated tools and tasks. Existing `mise.toml` files are preserved.

When a builtin step fails because its tool isn't installed, hk ends the run with the `mise use` command that installs it. hk recognizes the builtin by the step's name, or for a command given as an argument list, by the missing program's name:

```text
hint: ruff could not run because a tool it needs is not installed. Install with mise:
      mise use ruff
```

## Call a mise task from a step

Use a task when a check is also useful outside Git hooks:

```pkl
amends "hk:/Config.pkl"

hooks {
  ["check"] {
    steps {
      ["test"] {
        check = "mise run test"
      }
    }
  }
}
```

A step without a `glob` runs regardless of file matches. Add a pattern if the task should only run for selected file types.

If a task writes files outside the step’s selected paths, declare suitable dependencies or use `exclusive = true` to keep it from interfering with other steps.

## Share environment variables

Use mise’s `[env]` section for variables that should apply to project commands:

```toml
[env]
NODE_ENV = "development"
```

Use hk’s global, hook, or step `env` blocks for variables specific to linter commands. See [mise environments](https://mise.jdx.dev/environments/) and [hk configuration](/configuration).

## Run in CI

Once mise is available:

```sh
mise install
mise exec -- hk check --all
```

Install language package dependencies too, if the steps use them. See [continuous integration](/ci) for branch comparisons, profiles, and diagnostics.

## Per-directory environments (monorepos)

When `HK_MISE=1` is set, hk resolves the mise environment for each step's `dir` by
running `mise env` in that directory (cached, once per directory per run). Tools and
env vars defined by a subdirectory's mise config — such as a
[mise monorepo](https://mise.jdx.dev/tasks/monorepo.html) config root's `mise.toml` —
are available to steps running in that directory, even when hk is started from the
repo root:

```pkl
hooks {
    ["check"] {
        steps {
            ["oxlint"] = (Builtins.ox_lint) {
                // with HK_MISE=1, tools from subproject/mise.toml are on PATH
                dir = "subproject"
            }
        }
    }
}
```

A step with [`workspace_indicator`](/configuration#workspaces) does
not need `dir`. Each job gets the mise environment of its workspace, so
`Builtins.cargo_fmt` and `Builtins.cargo_clippy` run each crate with the Rust that
crate's mise config pins. The command still runs from the same directory. A step
that also sets `dir` uses the workspace's environment when the workspace is inside
`dir`, and the environment of `dir` otherwise.

Explicit step `env` values always win over the mise-provided environment.

## Share progress with a task runner

On Unix, a [clx 4](https://clx.jdx.dev/) host can display each hook and its steps under the task that started hk. For example, with a mise version that supports shared progress and a task named `lint` that runs `hk check --all`, run `mise run lint`.

The host receives names, counts and outcomes over a separate pipe. Commands and their output stay out of those progress events. You can still redirect hk's structured output to a file. Without a host, hk uses its usual terminal or text display.

When a step waits at least 150 ms for a dependency, hk can report the wait
under the waiting step’s public ID and link it to the dependency. The waiting
step resumes when the dependency ends. A CLX host can use these events to
explain the run. Steps without a public activity and short waits keep their usual output.
