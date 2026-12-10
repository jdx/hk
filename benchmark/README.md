# Competitor benchmark

Compares hk with lefthook, pre-commit, and prek on wall time and on whether each
tool produces the right files. `docs/benchmarks.md` renders the results and
explains the method for readers; this file is for maintainers.

```sh
mise run benchmark                                  # everything
mise run benchmark -- --bench fix-staged --runs 5   # diagnose one scenario (flags go to `tak run`)
HK_BIN=~/Downloads/hk mise run benchmark            # measure a specific binary
```

## Pieces

| File                    | Role                                                                                                     |
| ----------------------- | -------------------------------------------------------------------------------------------------------- |
| `mise.toml`             | Pins every hook manager, linter, and runtime the benchmark runs.                                         |
| `env.sh`                | Puts the pinned tools, then the hk under test, first on `PATH`.                                          |
| `generate-project.sh`   | Generates the fixture: `clean` and `dirty` tags, where fixing `dirty` must give `clean` byte for byte and both pass mypy and tsc. |
| `lib/reference-fix.sh`  | The ten fixers, run one after another. It defines what `clean` is.                                       |
| `lib/inject-defects.sh` | Breaks a quarter of the files so that two or three fixers must write each one.                           |
| `lib/check-disjoint.py` | Fails setup if two prek or lefthook fixers that run at the same time match one of the fixture's files.   |
| `subjects/`             | Each tool's configuration. prek's is pre-commit's plus `priority` keys, and `setup.sh` checks that.     |
| `setup.sh`              | One clone of the fixture per subject in `~/.cache/hk-bench` (`.work` links to it).                       |
| `tak.toml`              | Scenarios, commands and the per-sample `check`, timed by [tak](https://github.com/jdx/tak) 0.0.13.       |
| `report.py`             | Writes `results.json` from tak's export, publishable only if every subject always passed.                |

This `tak.toml` is separate from the repository root's. The root one records
hk's instruction counts on every push to main, while this one compares wall
time against other programs. `run.sh` passes it to tak with `--config`.

## Adding a tool or scenario

1. Add the configuration under `subjects/<name>/` and map the subject to it in
   `CONFIG` in `setup.sh`. Use the tool's fastest settings in which two fixers can never
   write the same file at once: concurrency for hooks that write nothing
   (checks, type checkers) and for fixers that share no file, and fixers of
   the same files one at a time unless the tool coordinates writes to the
   same file. If the tool runs fixers concurrently without coordinating
   writes, teach `lib/check-disjoint.py` to read its configuration.
2. In `tak.toml`, add a shared `[subject.<name>]` with its `version_cmd`, list
   it in each benchmark's `subjects`, and give each benchmark a
   `[bench.<scenario>.subject.<name>]` with the command for that scenario.
3. Add display metadata to `SUBJECTS` in `report.py`, with `modes` for any
   scenario the configuration runs differently. Only add configurations that
   are safe by design: one whose fixers can race produces files nobody can
   rely on, however fast it is.
4. Pin the tool in `mise.toml`.

The workload's yq fixer also formats each tool's own YAML configuration, so
`setup.sh` normalizes those files with `yq -P` before committing them into the
fixture.

## Publishing

`.github/workflows/benchmark-refresh.yml` runs the benchmark against the
released hk on the pinned `jdx-perf-v1` runner. It then opens a pull request
that changes only `benchmark/results.json`, from a new `benchmark-refresh-…`
branch, and closes the pull request of any earlier refresh. Review the numbers
before merging, because the docs page is rebuilt from that file.

`refresh_report.py` writes that pull request's description. It compares hk's
refreshed rows with the published ones and lists what needs a look first: a
tool that newly beat hk in every timed run, and a row that slowed. A row counts
as slowed only when all three hold: hk's median rose by more than 10%, no timed
run of one refresh landed inside the other's range, and hk also rose by more
than 10% against the median change of the other tools. Those tools share the
runner, the fixture and the linters with hk, so a change they all made is not
reported as hk's. A row that slowed with no other tool measured in both
refreshes is listed too, marked as having nothing to compare with. When nothing
is published, the published file is from another schema or cannot be read, or
it has none of the run's scenarios, the description says nothing was compared.
Run its tests with `python3 -B -m unittest discover -s benchmark -p 'test_*.py'`.
