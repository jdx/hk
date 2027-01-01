---
description: Learn where to report bugs and ask for changes, since hk takes no external pull requests aboard, and how to build, test, and document hk.
sourceHash: dd4ba502c908
---

# Signing aboard to contribute

hk does not accept external pull requests, matey, and GitHub does not let anyone outside the maintainer team create one. Report bugs in [Issues](https://github.com/jdx/hk/issues), and bring yer questions, ideas, and requests for features or builtins to [Discussions](https://github.com/jdx/hk/discussions).

Using AI to help write a Discussion, Issue, or reply is fine. Review it before posting, and
disclose that AI contributed.

Everything from [Fitting out for development](#development-setup) on is the maintainer's reference for building, testing, and documenting hk. 'Tis also useful if ye want to build from source.

## Reportin' a bug {#report-a-bug}

Bug reports, in Issues or Discussions, be only for troubles ye ran into while sailin' with hk. Tell us what ye were tryin' to do, what ye ran, the relevant config, and what came to pass. Reports dredged up by readin' the source, or by settin' an agent to search the code, will be thrown overboard and closed.

Hail another sailor's report only if ye hit the same trouble and have somethin' new to tell. Otherwise, 👍 it.

## Ask for a change {#request-a-change}

Open a [discussion](https://github.com/jdx/hk/discussions) or ask in [Discord](https://discord.gg/UBa7pJUN7Z). Describe what ye are trying to do and what hk does today. If a change to the charts in yer own `hk.pkl` works around it, include that too.

hk has a deliberate scope and holds its course; the maintainer may decline features that add complexity or long-term maintenance without a clear fit. The maintainer handles a high volume of requests across projects. Feedback or a rejection may be brief, and an uncertain fit can be reason enough to decline a change.

## Fitting out for development {#development-setup}

Install [mise](https://mise.jdx.dev/) (the quartermaster) and a Rust toolchain compatible with the ship's `Cargo.toml`, then:

```sh
git clone https://github.com/jdx/hk.git
cd hk
mise install
mise run build
```

The build task generates the builtin registry, the crew roster, before compiling hk. Development tasks put the local debug binary on `PATH`, ready to hand.

## Run focused inspections {#run-focused-checks}

| The task                          | The call                             |
| --------------------------------- | ------------------------------------ |
| Build                             | `mise run build`                     |
| Rust tests                        | `mise run test:cargo`                |
| One Rust test                     | `cargo test test_name`               |
| Bats integration tests            | `mise run test:bats`                 |
| One Bats file                     | `mise run test:bats test/check.bats` |
| The full test suite               | `mise run test`                      |
| Lint: send up the lookouts        | `hk check --all`                     |
| Lint, Clippy included             | `hk check --all --slow`              |
| Mend the formatting (apply fixes) | `hk fix --all`                       |

Ye can hand `mise run test:bats` several files or directories (`mise run test:bats test/check.bats test/depends.bats`). It needs `bats`, ripgrep (`rg`) and `rush` on `PATH` (`mise install` hauls both aboard), and it runs aground (fails) when a path does not exist, matches no `test/*.bats` file, or when no test runs.

Run the checks that suit yer change. Integration tests sail in isolated temporary repositories, little ships of their own, and put the Git backends through their paces. See the [test-suite guide](https://github.com/jdx/hk/blob/main/test/README.md) for fixtures and cache behavior.

## Add a builtin to the standing crew {#add-a-builtin}

1. Add `pkl/builtins/<name>.pkl` with the new hand's metadata, file patterns, and commands. In the `@Builtins.meta` annotation, set `mise_tools` to the mise tools that install the executables it runs (a registry name such as `shfmt`, or a backend spec such as `npm:eslint`), or `homepage` when mise can't install the tool. The catalogue prints either as the entry's **Install** line.
2. Define Pkl-level tests in the step's `tests` field. Use `TestMaker` from `pkl/builtins/test/helpers.pkl` for the standard check/fix patterns.
3. Add a `mise tool-stub` script in `test/builtin_tool_stubs/` if the tool isn't already aboard.
4. Regenerate and build the ship with `mise run build`.
5. Run `mise run test:bats test/builtins_tests.bats`, or use `hk test --step <name>` with a configuration that brings the builtin aboard.

Tests should prove meaningful behavior: a clean check, a failing check, and the expected result of a fix when the hand supports one. A builtin with `check_diff` also needs a diff test (`TestMaker.diffPass` or `diffFail`), which applies the patch `check_diff` prints the way `hk fix` does and fails if hk cannot apply it. Fix tests can't catch that, because they run `fix` directly, and `test/builtins_tests.bats` fails for a tested builtin without a diff test. Avoid enabling batching or slipping the lashings (bypassing locks) until ye've confirmed how the tool behaves.

Files in `test/builtin_tool_stubs/` be mise tool stubs, not mock executables: each needs a `tool` and `version` declaration so the test harness can validate and provision it. The Bats setup task tries to install every declared stub before the tests run; if installation fails, it warns and sails on, so tests may run without those stubs. Putting a fake executable earlier on `PATH` changes what the test runs, but does not dodge the installation attempt. When a builtin test needs deterministic tool output, put a fake executable in a separate test-only directory and prepend that directory to `PATH` before `test/builtin_tool_stubs/`. Keep the mise stub in place so the builtin still declares its real tool requirement.

## Keep the documentation shipshape {#edit-documentation}

The website sails on VitePress. Run these from the repository root:

```sh
mise run docs        # Generate reference content and start the dev server
mise run docs:build  # Generate and build the production site
```

Each kind of page has one true source. Edit it there:

| The page                                | Edit it here                                                                  |
| --------------------------------------- | ----------------------------------------------------------------------------- |
| README and guides                       | `README.md`, `docs/*.md`                                                      |
| Landing page and theme                  | `docs/.vitepress/theme/`                                                      |
| Navigation                              | `docs/.vitepress/config.mts`                                                  |
| Schema reference                        | Documentation comments in `pkl/Config.pkl`                                    |
| Settings reference                      | `docs` strings in `settings.toml`                                             |
| Builtin catalogue, the crew roster      | Metadata and definitions in `pkl/builtins/`                                   |
| CLI reference, the bosun's calls        | Rust CLI help and usage definitions; examples in `scripts/enrich-cli-docs.py` |
| Downloadable examples, ships in bottles | `docs/public/*.pkl`, included directly by their guide pages                   |

`mise run docs:gen` generates `docs/gen/`. To regenerate the CLI reference, use `mise run render:usage`; mind that task also stages its generated outputs, loading them aboard for yer next voyage. Run `scripts/generate-examples.sh` to validate the downloadable examples and the documentation includes that pull them in.

Keep an example complete when it's meant to be copied. Label fragments, list the outside tools an example needs, and use one package version for both schema and builtin imports. Verify internal links so none runs aground, and inspect affected layouts at narrow and wide widths.

## Christening commits and pull requests {#commit-messages-and-pull-requests}

Christen each commit in the Conventional Commits style, with a lowercase, imperative description:

- `fix(step): handle missing files`
- `feat(builtins): add a formatter`
- `docs: clarify hook installation`
- `chore: update CI tooling`

Use `fix` for changes to CLI behavior; use `chore` for CI (the harbour-master) and infrastructure. Add a command or subsystem scope when it applies.

For the maintainer's PRs, and the clockwork hands (coding agents) that open them: open a PR ready for review, with focused changes. Explain the problem, the resulting behavior, and how ye validated it, make sure CI passes so the harbour-master waves ye through, and address the automated review comments. When clockwork hands help ye, follow the repository's [agent guidelines](https://github.com/jdx/hk/blob/main/AGENTS.md).

## Launching a release {#releases}

hk puts out a release about once a week, if there's a feature or a fix to carry. Each release is cut from a tested voyage on the main (`main`) onto a branch `release/<version>`. The maintainer confirms that exact commit before anything is signed or published, and the branch is then merged back into the main. See [Releases in the agent guidelines](https://github.com/jdx/hk/blob/main/AGENTS.md#releases) for how to start, change or repair one, matey.
