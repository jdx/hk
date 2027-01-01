---
description: Find where to report bugs and request changes, since hk accepts no external pull requests, and how to build, test, and document hk.
---

# Contributing

hk does not accept external pull requests, and GitHub does not let anyone outside the maintainer team create one. Report bugs in [Issues](https://github.com/jdx/hk/issues), and bring questions, ideas, and requests for features or builtins to [Discussions](https://github.com/jdx/hk/discussions).

Using AI to help write a Discussion, Issue, or reply is fine. Review it before posting, and
disclose that AI contributed.

Everything from [Development setup](#development-setup) on is the maintainer's reference for building, testing, and documenting hk. It is also useful if you want to build from source.

## Report a bug

Bug reports, in Issues or Discussions, are only for problems you ran into while using hk. Say what you were trying to do, what you ran, the relevant config, and what happened. Reports found by reading the source or by having an agent search the code will be closed.

Comment on someone else's report only if you hit it too and have something new. Otherwise, 👍 it.

## Request a change

Open a [discussion](https://github.com/jdx/hk/discussions) or ask in [Discord](https://discord.gg/UBa7pJUN7Z). Describe what you are trying to do and what hk does today. If a configuration change in your own `hk.pkl` works around it, include that too.

hk has a deliberate scope; the maintainer may decline features that add complexity or long-term maintenance without a clear fit. The maintainer handles a high volume of requests across projects. Feedback or rejection may be brief, and uncertain fit can be enough to decline a change.

## Development setup

Install [mise](https://mise.jdx.dev/) and a Rust toolchain compatible with the repository’s `Cargo.toml`, then:

```sh
git clone https://github.com/jdx/hk.git
cd hk
mise install
mise run build
```

The build task generates the builtin registry before compiling hk. Development tasks put the local debug binary on `PATH`.

## Run focused checks

| Task                   | Command                              |
| ---------------------- | ------------------------------------ |
| Build                  | `mise run build`                     |
| Rust tests             | `mise run test:cargo`                |
| One Rust test          | `cargo test test_name`               |
| Bats integration tests | `mise run test:bats`                 |
| One Bats file          | `mise run test:bats test/check.bats` |
| Full test suite        | `mise run test`                      |
| Lint                   | `hk check --all`                     |
| Lint including Clippy  | `hk check --all --slow`              |
| Apply formatting fixes | `hk fix --all`                       |

`mise run test:bats` accepts several files or directories (`mise run test:bats test/check.bats test/depends.bats`). It needs `bats`, ripgrep (`rg`) and `rush` on `PATH`, both of which `mise install` provides, and it fails when a path does not exist, matches no `test/*.bats` file, or when no test runs.

Run checks appropriate to the change. Integration tests use isolated temporary repositories and exercise Git backends. See the [test-suite guide](https://github.com/jdx/hk/blob/main/test/README.md) for fixtures and cache behavior.

## Add a builtin

1. Add `pkl/builtins/<name>.pkl` with metadata, file patterns, and commands. In the `@Builtins.meta` annotation, set `mise_tools` to the mise tools that install the executables it runs (a registry name such as `shfmt`, or a backend spec such as `npm:eslint`), or `homepage` when mise can’t install the tool. The catalogue prints either as the entry’s **Install** line.
2. Define Pkl-level tests in the step’s `tests` field. Use `TestMaker` from `pkl/builtins/test/helpers.pkl` for standard check/fix patterns.
3. Add a `mise tool-stub` script in `test/builtin_tool_stubs/` if the tool is not already available.
4. Regenerate and build with `mise run build`.
5. Run `mise run test:bats test/builtins_tests.bats`, or use `hk test --step <name>` with a configuration that loads the builtin.

Tests should verify meaningful behavior: a clean check, a failing check, and the expected result of a fix when supported. A builtin with `check_diff` also needs a diff test (`TestMaker.diffPass` or `diffFail`), which applies the patch `check_diff` prints the way `hk fix` does and fails if hk cannot apply it. Fix tests can't catch that, because they run `fix` directly, and `test/builtins_tests.bats` fails for a tested builtin without one. Avoid enabling batching or bypassing locks without confirming the tool’s behavior.

Files in `test/builtin_tool_stubs/` are mise tool stubs, not mock executables:
each needs a `tool` and `version` declaration so the test harness can validate
and provision it. The Bats setup task attempts to install every declared stub
before tests run; if installation fails, it warns and continues, so tests may run
without those stubs. Putting a fake executable earlier on `PATH` changes what the
test executes, but does not avoid the installation attempt. When a builtin test
needs deterministic tool output, put a fake executable in a separate test-only directory and prepend
that directory to `PATH` before `test/builtin_tool_stubs/`. Keep the mise stub in
place so the builtin still declares its real tool requirement.

## Edit documentation

The website uses VitePress. Run these from the repository root:

```sh
mise run docs        # Generate reference content and start the dev server
mise run docs:build  # Generate and build the production site
```

Use the source of truth for each type of page:

| Content                | Edit here                                                                     |
| ---------------------- | ----------------------------------------------------------------------------- |
| README and guides      | `README.md`, `docs/*.md`                                                      |
| Landing page and theme | `docs/.vitepress/theme/`                                                      |
| Navigation             | `docs/.vitepress/config.mts`                                                  |
| Schema reference       | Documentation comments in `pkl/Config.pkl`                                    |
| Settings reference     | `docs` strings in `settings.toml`                                             |
| Builtin catalogue      | Metadata and definitions in `pkl/builtins/`                                   |
| CLI reference          | Rust CLI help and usage definitions; examples in `scripts/enrich-cli-docs.py` |
| Downloadable examples  | `docs/public/*.pkl`, included directly by their guide pages                   |

`mise run docs:gen` generates `docs/gen/`. To regenerate the CLI reference, use `mise run render:usage`; that task also stages its generated outputs. Run `scripts/generate-examples.sh` to validate the downloadable examples and their documentation includes.

Keep examples complete when they are intended to be copied. Label fragments, list external tool requirements, and use one package version for both schema and builtin imports. Verify internal links and inspect affected layouts at narrow and wide widths.

## Commit messages and pull requests

Use Conventional Commits with a lowercase, imperative description:

- `fix(step): handle missing files`
- `feat(builtins): add a formatter`
- `docs: clarify hook installation`
- `chore: update CI tooling`

Use `fix` for changes to CLI behavior; use `chore` for CI and infrastructure. Add a command or subsystem scope when applicable.

For the maintainer's PRs, and agents that open them: open a PR ready for review with focused changes. Explain the problem, resulting behavior, and validation, make sure CI passes, and address automated review comments. Follow the repository’s [agent guidelines](https://github.com/jdx/hk/blob/main/AGENTS.md) when using coding agents.

## Releases

hk is released about once a week, if there is a feature or a fix. Each release is cut from a tested commit on `main` onto a branch `release/<version>`. The maintainer confirms that exact commit before anything is signed or published, and the branch is then merged back into `main`. See [Releases in the agent guidelines](https://github.com/jdx/hk/blob/main/AGENTS.md#releases) for how to start, change or repair one.
