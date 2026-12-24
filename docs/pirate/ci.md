---
description: Run hk's checks for the harbour-master (CI), pick only the cargo that changed, call up extra watches, and haul in diagnostics worth reading.
sourceHash: 58136ad4f637
---

# Continuous integration: the harbour-master

Use `hk check --all` to run the ship's checks against a checkout. The harbour-master (CI) must bring aboard hk and every tool the configured steps call on, just as a sailor's own machine does.

## One crew at the helm and for the harbour-master {#share-local-and-ci-checks}

As the song has it, the hook, the helm and the harbour-master all muster the self-same crew. Define a `check` hook that reuses yer linter mapping, the same lookouts ye post at the helm:

```pkl
hooks {
  ["check"] { steps = linters }
}
```

Then run:

```sh
hk validate
hk check --all
```

No `hk install` step is needed to call hk directly in CI. Keep check commands read-only, so a failing check, a squall, reports what needs to change. Mend the canvas with `hk fix` locally, review the changes, and commit them.

## Provision the ship {#set-up-the-environment}

With a committed `mise.toml`, these are the essential commands for the quartermaster in CI:

```sh
mise install
mise exec -- hk check --all
```

If yer linters are project dependencies, also run the package manager's install command and expose its executable directory to hk. The [mise integration guide](/mise_integration) shows a Node.js example.

Pin tool versions in the project, hk included, so local and CI runs sail by the same rules. `hk:` imports follow the hk aboard.

## Inspect only a branch's changes {#check-a-branch-s-changes}

A full check is the simplest baseline. For large ships, pick the files that differ between two references:

```sh
hk check --from-ref origin/main --to-ref HEAD
```

Replace `origin/main` with yer target branch, and make sure the checkout holds both references and enough history to compare them. Shallow clones may need an extra fetch.

Locally, `hk check --pr` picks the changes against the detected default branch. For the harbour-master, explicit references make the comparison easier to inspect.

::: tip Changed cargo is only a filter
Picking by reference chooses file paths; the commands still run against the cargo in the current checkout. It does not check out historical versions. A changed-file check also cannot work out every downstream effect of a change to shared configuration or a dependency.
:::

## Call up extra watches {#enable-additional-checks}

Use profiles, the watches, for checks too costly to run on every commit:

```pkl
["typecheck"] = (Builtins.tsc) {
  profiles = List("slow")
}
```

Call them up explicitly:

```sh
hk check --all --slow
hk check --all --profile ci --profile slow
```

A step with more than one positive profile needs all of them. A profile named `ci` is a label ye enable yerself; do not rely on its name to call up that watch automatically.

## Haul in useful diagnostics {#collect-useful-diagnostics}

```sh
hk check --all --no-fail-fast
hk check --all --plan --json
HK_TIMING_JSON=hk-timing.json hk check --all
```

`--no-fail-fast` collects the failures from the remaining steps too. A plan, the passage plan, shows the selected steps without executing them. The timing file records total and per-step wall time; when all hands haul at once their times overlap, so don't add parallel step durations together as a total.

Use `hk check --all --format jsonl` for structured execution events, `--sarif hk.sarif` for normalized diagnostics (only hands that set `diagnostic_format` produce them; see [diagnostics](/configuration#diagnostics)), or `--junit-xml hk.junit.xml` to report each step as a JUnit test case for CI test-result viewers. See [clockwork hands (coding agents)](/agents) for command effects and exact file lists.

To call up a strict lookout without first fixing every finding it already sings out, run `hk check --all --update-baseline` and set sail with the [baseline](/configuration#baselines) it writes. The harbour-master then fails only on findings that are not in it, and warns when the file holds findings that no longer occur.

See [troubleshooting](/logging) for the ship's log levels and traces, and for inspecting the configuration.

## Hire the hk GitHub Action {#use-the-hk-github-action}

[jdx/hk-action](https://github.com/jdx/hk-action) brings aboard a pinned hk release and runs `hk check --all`. It checks the cargo against the release's SHA-256 digest and build attestation before letting it sail.

```yaml
steps:
  - uses: actions/checkout@v7
  - uses: jdx/hk-action@v0
    with:
      version: 2.14.0
      mise: true
```

`version` is required, so a new hk release reaches the harbour-master only in a commit that changes it. Use the version yer ship pins locally. With `mise: true`, the action first runs [mise-action](https://github.com/jdx/mise-action), which brings aboard the tools in `mise.toml` so the linters yer hands call are on the `PATH`. If mise already brings aboard hk, pass `install: false` instead of a `version`.

The action passes `--github-annotations` when the hk aboard has it (see [below](#report-findings-in-github-actions)); with an older hk, it warns and runs without annotations. Other inputs inspect only a pull request's changed cargo (`files: changed`), pass extra arguments (`args: --slow`), or write `--sarif` and `--junit-xml` reports; its README lists them all. hk-action has not yet reached 1.0, and its inputs may change between releases, even under the floating `v0` tag. Pin an exact tag such as `v0.1.0` or a commit SHA if that would sink yer workflow.

## Sing out findings in GitHub Actions {#report-findings-in-github-actions}

In GitHub Actions, hk turns what the lookouts sang out into inline annotations on the pull request's changed files, and writes a job summary. A plain check be enough:

```yaml
- run: hk check --all
```

hk does this of its own accord when `GITHUB_ACTIONS` is `true`, for `hk check`, `hk fix` and `hk run`, except in git hooks installed by `hk install` and with `--format json` or `jsonl`. To hush it, pass `--no-github-annotations`, set `HK_GITHUB_ANNOTATIONS=0`, or put it in `hk.pkl`:

```pkl
github_annotations = false
```

When `hk.pkl` itself founders on loading, hk cannot read the setting there and sings out the failure; the flag, the variable and `git config hk.githubAnnotations false` still apply.

`--github-annotations` turns it on in any waters, including for the cases hk leaves out. hk 2.15 to 2.18 needs the flag in GitHub Actions too.

GitHub only reads a workflow command at the start of a line. If a mise task runs hk at the same time as other tasks, mise paints the task's name before each line and the annotations are lost at sea. Run hk's task on its own, or set `output = "interleave"` on it.

hk prints one [workflow command](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands) per finding (`::error`, `::warning` or `::notice`, with the file and, when the finding has them, its line and column; columns are left out for findings that span several lines), and one `::error` with the hand's output for each failed step that produced no findings. A hand whose failure is allowed gets no annotations. A run that founders before any step starts, such as with a broken `hk.pkl`, gets one `::error` with the reason.

When `GITHUB_STEP_SUMMARY` holds a nonempty path, as it does in every Actions step, hk also appends a Markdown job summary. Otherwise hk prints only the annotations, and the log alone tells the tale. The summary has:

- the status and duration of each hand that ran, and how many sat this one out
- a table of findings, up to 500
- the output of each failed hand that produced no findings, up to 16 KiB each

The summary file stays under 768 KiB, below GitHub's 1 MiB limit for a step's summary. When it would grow past that, hk throws overboard whatever does not fit and says so. If earlier commands in the step have left too little room in the hold, hk writes no summary at all.

Findings come from hands that set `diagnostic_format` (see [diagnostics](/configuration#diagnostics)). Unlike SARIF upload to code scanning, annotations need no GitHub Advanced Security, so they work on private ships too. GitHub shows at most 10 error and 10 warning annotations per step. hk sings out the findings of failed hands first. The job summary lists more of the findings, within the limits above; for every last one, also pass `--sarif` or use `--format json`.

With `--github-annotations` and `--format json` or `jsonl`, the annotations go to stderr so stdout stays valid JSON. The runner reads workflow commands from both streams, aye.

## Sing out findings in GitLab merge requests {#report-findings-in-gitlab-merge-requests}

`--gitlab-code-quality PATH` writes a [Code Quality](https://docs.gitlab.com/ci/testing/code_quality/) report, which GitLab shows in the merge request widget and diff:

```yaml
hk:
  script:
    - hk check --all --gitlab-code-quality gl-code-quality.json
  artifacts:
    when: always
    reports:
      codequality: gl-code-quality.json
```

Errors map to `major`, warnings to `minor` and notes to `info`. GitLab needs a path relative to the ship, so hk converts absolute paths inside the checkout and leaves out findings without a path. Fingerprints leave out the line number, so moving code doesn't make a finding look new. Set `when: always` so GitLab collects the report from a failed job.
