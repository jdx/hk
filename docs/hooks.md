---
description: Configure Git hooks, understand staged-file selection, and control fixes, stashing, and execution order.
---

# Git hooks and stashing

A hook is a named collection of steps. Git invokes installed hooks at specific events; `hk run <hook>` invokes them directly. The `check` and `fix` hooks are also available through `hk check` and `hk fix`.

For installation, see [getting started](/getting_started#install-hooks).

## Check and fix commands

A step’s `check` command should report problems without editing files. Its `fix` command may edit them. A hook with `fix = true` uses the fix workflow; steps with only a check command can still validate files.

hk uses read locks for checks and write locks for fixes. These locks coordinate steps that select the same files. hk does not sandbox commands or detect every undeclared write by default, so a check that edits files can interfere with other steps. With the experimental [`--sandbox`](/security#sandbox), the operating system refuses a check declared `effect = "read"` any write outside its temp directory, its `sandbox_writable` paths, and (on Linux) `/dev/shm`, so the files it checks stay unchanged unless they are under a `sandbox_writable` path. The check fails if its tool reports the refused write; one that ignores it still passes.

Use [structured output and command effects](/agents) when integrating checks with coding agents or automation.

## File selection

With the generated configuration:

| Invocation                               | Default selection                                       |
| ---------------------------------------- | ------------------------------------------------------- |
| `hk run pre-commit`                      | Staged files                                            |
| `hk check` / `hk fix`                    | Modified files: staged, unstaged, and untracked         |
| `hk check --all`                         | Tracked files and eligible untracked files              |
| `hk check --staged`                      | Staged paths, using their current working-tree contents |
| `hk check --from-ref main --to-ref HEAD` | Paths changed between those references                  |

Step patterns, exclusions, ignore rules, and settings further filter this selection. Enabling stashing also changes default selection to staged files.

For both `hk run pre-commit --all` and `hk check --all`, the resolved stash method controls untracked-file selection: `git` and `patch-file` select tracked files only; `none` also selects discovered untracked files. When `--stash` is omitted, `HK_STASH`, then `git config hk.stash`, override the hook setting.

`HK_STASH_UNTRACKED=0`, or `git config hk.stashUntracked false`, disables discovery and stashing of untracked files. Setting the variable to `1` allows discovery and stashing, but does not include untracked files in `--all` when stashing is enabled.

::: warning Staged paths are not staged contents
`--staged` does not stash unstaged changes. If a file contains both staged and unstaged edits, the command sees its working-tree contents. Use a hook configured with stashing when the staged version must be isolated. The one exception is the Git hook that `hk install --global` writes, which passes `--staged --from-hook`: it follows the hook's own `stash` setting and ignores `HK_STASH` and `hk.stash`, so a partial commit stays partial.
:::

Use `hk run pre-commit --plan` to inspect selected steps and files before executing them.

### Reference range

Steps can see the references that picked their files, for tools that need a base commit rather than a file list. The `{{from_ref}}` and `{{to_ref}}` template variables (also usable in `condition` expressions) and the `HK_FROM_REF` and `HK_TO_REF` environment variables hold the values from `--from-ref`, `--to-ref`, `--pr`, or the `pre-push` hook. They are empty when the run has no range, such as a plain `pre-commit`. A push that updates several refs, such as `git push origin feat-a feat-b`, selects the files changed on every one of them, and `from_ref` and `to_ref` hold the first range. Deleted refs add no files. A step's own `env` can override the variables. Like the other hook variables, `{{from_ref}}` and `{{to_ref}}` are inserted as raw text, and Git allows characters such as `;` and `$` in branch names. In a shell command, read `"$HK_FROM_REF"` instead of writing `{{from_ref}}`.

```pkl
["eslint"] {
    glob = "*.js"
    check = "eslint {{files}}"
    env { ["ESLINT_PLUGIN_DIFF_COMMIT"] = "{{from_ref}}" }
}
```

This assumes [eslint-plugin-diff](https://github.com/paleite/eslint-plugin-diff#readme) is installed and enabled in diff mode in your ESLint config. With `hk check --from-ref origin/main`, ESLint then reports only problems on lines changed since `origin/main`. hk passes the reference as given; it does not resolve it to a commit or to the merge base it diffs against.

When `to_ref` is empty and only `--from-ref` is given, the range ends at `HEAD`, so `{{to_ref}}` and `HK_TO_REF` are `HEAD`.

### Scanning every pushed commit for secrets

A scan of the files or the tip misses a secret that one commit adds and a later commit removes, because the push still sends the first commit. The secret scanners `gitleaks`, `betterleaks`, `trufflehog`, and `kingfisher` take `scan = "commits"` to scan every commit in the run's range:

```pkl
hooks {
    ["pre-push"] {
        steps {
            ["gitleaks"] = (Builtins.gitleaks) { scan = "commits" }
        }
    }
}
```

A push that adds a credential in one commit and removes it in the next now fails, and so does `hk check --from-ref origin/main`. These steps set `requires_ref_range = true`, so a run with no range, such as `hk check` or a `pre-commit` hook, fails the step with `gitleaks: needs a ref range (pre-push, --from-ref, or --pr)` instead of passing without scanning. Use `requires_ref_range` on your own step when its command needs `{{from_ref}}` and `{{to_ref}}`. In this mode the scanners read commits rather than files, so they ignore `types` and run even when the range changes no files. The default `scan` of each builtin is unchanged. gitleaks and kingfisher can exit successfully without having scanned anything, so their builtins run them through `hk util gitleaks-commits` and `hk util kingfisher-commits`. These resolve the range with git and fail the step when the scanner reports that it could not read the commits. betterleaks 2 fails on a ref that names no commit, so its builtin resolves the range with `hk util betterleaks-commits`. If the start of the range names no commit, as on a first push, all three scan all history of the end of the range. gitleaks reports any unexpected output from git on stderr as an error, so such a warning fails the step too. The kingfisher mode is tested with kingfisher 2.18.1. It scans reftable repositories, and fails on SHA-256 repositories, which kingfisher 2.18.1 cannot read. betterleaks 2.0.2 fails on reftable repositories. It also refuses a repository whose Git objects are stored elsewhere, as in a submodule or a `git clone --shared`, unless the step sets `extra_args = List("--allow-external-objects")`.

### Rejecting leftover fixup commits

`git commit --fixup` and `--squash` create commits to fold into earlier ones with `git rebase --autosquash` before merging. `Builtins.no_fixup_commits` fails, and lists the commits, if any title in the run's range still starts with `fixup! `, `squash! `, or `amend! `:

```pkl
hooks {
    ["check"] {
        steps {
            ["no-fixup-commits"] = (Builtins.no_fixup_commits) {
                step_condition = "from_ref != ''"
            }
        }
    }
}
```

Run it on a pull request in CI with `hk check --from-ref "$BASE_SHA" --to-ref "$HEAD_SHA"`, or locally with `hk check --pr`. The builtin sets `requires_ref_range = true`, so without the `step_condition` above, a run with no range, such as a plain `hk check`, fails. Remove the condition if every run of the hook has a range.

The step needs the branch's full history. In a shallow clone that lacks some of its commits it fails instead of passing without checking them, so with `actions/checkout`, set `fetch-depth: 0`. If the start of the range names no commit, it checks all history of the end of the range. In a `pre-push` hook the step also stops you from pushing fixup commits for review.

## Stashing and partial commits

For a pre-commit hook that applies fixes, set both `fix` and `stash`:

```pkl
hooks {
  ["pre-commit"] {
    fix = true
    stash = "git"
    steps = linters
  }
}
```

hk saves unstaged work, runs the hook against the staged content, stages applicable fixes, and restores the saved work. This lets you use `git add -p` without intentionally including the rest of your edits.

Linters still operate on whole files. Staging one hunk does not restrict a formatter to that hunk.

The configuration is the exception. hk loads `hk.pkl` and its imports before stashing, because `hk.pkl` chooses the stash strategy, so unstaged edits to those files still apply to the run. hk warns when it stashes changes to a tracked one. Stage or discard them to run the configuration you are committing. Scripts that your steps call are read after stashing, so they run as staged.

### Choose a stash strategy

| Value               | Behavior                                            |
| ------------------- | --------------------------------------------------- |
| `"git"` or `true`   | Save unstaged changes with Git stashing             |
| `"patch-file"`      | Currently an alias for the Git stash implementation |
| `"none"` or `false` | Leave unstaged work in place                        |

A hook defaults to `"none"`, with one exception: when the configuration has top-level `steps` (the setup `hk init` creates), hk fills in `"git"` for `pre-commit`, including a `pre-commit` hook you define explicitly without a `stash` setting. Set `stash = "none"` on the hook to leave unstaged work in place. Override a run with `--stash` or [`HK_STASH`](/environment_variables#hk-stash), or your own clone with `git config hk.stash`.

Untracked files are included in stashing by default. `HK_STASH_UNTRACKED=0` or `git config hk.stashUntracked false` also disables their discovery, which can help very large worktrees but changes file selection. It also means hk does not stage new files that a fixer creates, even ones matching an explicit [`stage`](/configuration) glob; add those with `git add`. When `HK_STASH_UNTRACKED` is set, it overrides `hk.stashUntracked`, so `HK_STASH_UNTRACKED=1` keeps discovery on.

Files marked with `git add -N` (intent to add) have no staged content, so hk sets them aside as well, even with `HK_STASH_UNTRACKED=0`. Steps do not receive them, and afterward hk restores them and marks them intent-to-add again.

### If restoration fails

Read hk’s error before changing the working tree. Inspect `git status`, `git diff`, `git diff --cached`, and `git for-each-ref refs/hk/stash` (hk's stash entries; `git stash list` shows entries older hk versions pushed) to understand which changes are present.

hk keeps backup patches under `<common-git-dir>/hk/patches/` (or `$HK_STATE_DIR/patches/` when set) when Git stashing is used; the `stash_backup_count` setting controls retention. Preserve the reported stash and backup until you have recovered and reviewed your work. Avoid blindly applying a stash again to files that already contain its changes.

hk keeps the stash entry it makes under its own ref, `refs/hk/stash/<commit-id>`, instead of on the `git stash` stack. Linked worktrees share that stack, so a `git stash pop`, `drop` or `push` in another worktree while a hook runs cannot reach hk's entry, and hooks in different worktrees run in parallel. To inspect or recover an entry, use its commit id: `git stash show -p <commit-id>` or `git stash apply <commit-id>`, then `git update-ref -d refs/hk/stash/<commit-id>` once you have recovered it. `git stash list` does not show these entries.

While hk has your unstaged changes set aside, it holds a lock file, `hk-stash.lock`, in the worktree's own git directory (`git rev-parse --git-dir`). Two hk processes in the same worktree, such as two agents committing there, therefore take turns stashing and restoring instead of restoring each other's changes. The one that waits prints a message and fails after [`HK_STASH_LOCK_TIMEOUT`](/environment_variables#hk-stash-lock-timeout) seconds, naming the lock file. The operating system releases the lock if hk is killed.

Intent-to-add files are kept in a separate entry whose message ends with `(intent-to-add files)`, such as `hk: 4242-1a2b-3 (intent-to-add files)`; hk versions before this one named it `hk: intent-to-add files`. To recover them, run `git stash apply <commit-id>` on that entry, then `git add -N` the files again.

### If hk is stopped mid-run {#if-hk-is-stopped-mid-run}

While hk has your unstaged changes stashed, it keeps a small journal named `hk-pending-stash` in the repository's git directory (`git rev-parse --git-dir`, so each linked worktree has its own). hk writes it before it touches the working tree and deletes it once your changes are back. It records the stash commit ids, the process id, the hook, the time, and the host name and (on Linux) PID namespace it ran in. Every change to it, and every recovery, happens while hk holds a lock on a second file next to it, `hk-pending-stash.lock`, so two hk runs never act on it at once; the operating system releases that lock if hk dies, and hk never deletes the file, which holds no data, so leave it in place (removing it while a run is recovering would let a second run lock a fresh copy and recover the same journal at the same time). In a repository with `core.sharedRepository` set (`group`, `all` or an octal mode), hk gives the journal, its lock file and the temporary file it writes it through the same permissions git gives its own files, whatever the umask, so another account of the group can read a journal a killed run left and recover it; without it the umask applies. A journal hk cannot read (for example without permission) is never taken for absent: hk warns, naming the file, and says to look in `git stash list`.

These are two different locks: `hk-stash.lock` (above, in the worktree's git directory) keeps hk processes from stashing at the same time and is held from before the stash is made until it is restored, while `hk-pending-stash.lock` only guards the journal file. hk takes the stash lock first, then writes the journal, restores your changes, removes the journal and releases the stash lock. Recovery takes the locks in the same order: the stash lock, then the journal lock, and only then does it look at the working tree, so no other hk can stash, restore or recover in between. If the stash lock is not free within `HK_STASH_LOCK_TIMEOUT`, hk prints a warning, leaves the journal untouched and carries on; the next run tries again. A signal while hk is still waiting for the stash lock stops the wait; nothing was stashed, so no journal is written and nothing is restored.

- **SIGINT, SIGTERM, SIGHUP** (and Ctrl+C or Ctrl+Break on Windows): hk stops the running steps, puts your changes back, removes the journal and exits. SIGTERM and SIGHUP exit with `128` plus the signal number (`143` and `129`); Ctrl+C exits with the status the run ended with, `1` for a cancelled run. It gives itself 10 seconds; sending the same signal twice exits at once. Restoring never depends on the terminal: when the terminal is gone (SIGHUP), hk sends its output to the null device, so restoring still works.
- **Closing the console, logging off or shutting down Windows**: hk handles these like SIGHUP (exit status `129`, output sent to `NUL`) and starts restoring at once. Windows ends the process a few seconds after these events, which can be before the restore finishes. When it is, the journal stays and the next hk run recovers it, as after a crash.
- **SIGKILL, a crash or a power cut**: nothing can run, so your changes stay in the stash and the journal stays. The next hk run in that repository (any hook, `check`, `fix` or `run`) reads it before it stashes anything. If the process that wrote it is gone, hk puts the changes back when the working tree has no unstaged changes and no untracked files. Otherwise, or when it cannot tell which stash entries are its own, it changes nothing and prints the exact `git stash apply <commit-id>` command to run. A journal whose process is still running is never touched, and hk says so when it names stashed changes. A process id that is in use but whose start time hk cannot read (a process it may not inspect) is not taken for the owner either: it is handled as a journal whose owner cannot be told, below.

A process id only means something where it was written. A repository's git directory can be shared by several hosts (on a network file system) or PID namespaces (a repository mounted into a container), which cannot see each other's processes. hk therefore treats the process as gone only when the journal's recorded host name and PID namespace are the current ones and the process is not running. When they differ, when hk cannot read them, or when the journal was written by an older hk that did not record them and its process id is not running here, hk cannot know whether the run is still going. It then restores and drops nothing, prints the `git stash apply <commit-id>` command for each entry the journal names and for each entry named `hk: <pid>-...` after its process id that the journal never recorded (hk stopped between stashing and recording), and says the journal was written elsewhere; if it cannot read the stash list it says to look for those entries with `git stash list`; if that run is still going it finishes and removes its own journal. A journal like this that names no entry still in `git stash list` protects nothing, so hk removes it with a notice and later runs write journals of their own. On macOS and Windows only the host name is compared.

hk reminds you on every run until the stash entry is gone: once you have applied it and dropped it, hk removes the journal itself, or you can delete the file. If another hk's journal is already in place, a run does not write its own and warns that it keeps none; if it is killed, its stash entry stays under `refs/hk/stash/` with the message `hk: <pid>-...`. Because a run holds the stash lock from before it stashes until it restores, no other run can recover the older journal in between, so an old stash is never put back over a fixer that is still running.

## Review fixes before committing

The generated pre-commit hook stages applicable fixes automatically. To apply fixes but stop the commit for review:

```pkl
hooks {
  ["pre-commit"] {
    fix = true
    stash = "git"
    stage = false
    fail_on_fix = true
    steps = linters
  }
}
```

When a fixer changes a file, hk fails the hook and leaves the fixes for you to review and stage. Retry the commit afterward. `stage = false` alone disables staging without requiring the hook to fail.

For a single run, use `--no-stage` to disable automatic staging.

## Limit how long a hook runs

Fast feedback is the point of a pre-commit hook. To enforce it, give the hook a `timeout`:

```pkl
hooks {
  ["pre-commit"] {
    fix = true
    timeout = "10s"
    steps = linters
  }
}
```

The limit covers the whole hook, across all of its steps, including time spent waiting for the stash lock. When it passes, hk stops the running steps, puts any stashed changes back, and fails the hook with `pre-commit: timed out after 10s`, so the commit or push is blocked. Without `timeout`, a hook runs until its steps finish.

Write the value as a number with a unit (`ms`, `s`, `m` or `h`); units can be combined, as in `"1m30s"`.

<span id="hook-behavior"></span>

## Order steps deliberately

Steps run concurrently, up to the job limit, unless coordination requires them to wait:

- `depends = "eslint"` waits for the named step.
- `exclusive = true` waits for earlier steps and blocks later ones until it finishes.
- A `Group` creates a boundary: its children run together, and later groups wait.
- Read/write locks coordinate steps that select overlapping files.

Locks prevent simultaneous writes; they do not choose the final style when tools disagree. Configure compatible rules or declare an explicit dependency.

In a fix run, a step that only checks runs after the fixers of its files. Each of its jobs starts once every step in the same group that can fix one of the job's files has finished with them, so the check reads the files the run leaves behind, and a tool that caches results by file contents, such as mypy, is not run on contents about to change. A check of files no fixer selects starts straight away. This needs no `depends`.

A check can still pass before a fix changes its files when a fixer `depends` on the check or is in a later group. To catch those, set `recheck_after_fix = true` in `hk.pkl` (or `HK_RECHECK_AFTER_FIX=1`). It is off by default because it reads every file a fixer writes before and after the fix. With it on, when a fix changes the contents of a file that a check already passed, hk runs that check again on the same files after every step has finished, keeping the order of the first run (groups, `exclusive` and `depends`), and the run fails if the fixed file no longer passes. The progress line shows the second run as `(again, fmt changed its files)`.

Two cases are outside both the ordering and the recheck: a `fix` command that changes a file its step's `glob` does not select, and a check with `stomp = true`, which takes no locks and can read a file while a fixer is writing it.

## Allowing a step to fail

Set `allow_failure = true` on a step to run it and report a non-zero command
exit without failing the hook. This is narrower than bypassing the hook or
skipping the step: all other steps retain their normal blocking behavior, and
errors from hk itself are still fatal.

The setting can be an expression using `env(name)` when the policy should be
conditional on an environment variable:

```pkl
["cargo-check"] {
    check = "cargo check"
    allow_failure = "env('KNOWN_BROKEN') == 'true'"
}
```

`KNOWN_BROKEN=true git commit` will therefore show a failed `cargo-check` but
allow the commit, while an ordinary `git commit` remains blocked by the same
failure.

`allow_failure` decides the hook's result, not what a report may leave out. With
`--sarif`, a `sarif` or `eslint-json` step whose check fails without printing
its report still makes hk exit non-zero and write no SARIF file; see
[diagnostics](/configuration#diagnostics).

## Commit-message hooks

`commit-msg` runs after the message is prepared and before the commit is created. Use the built-in Conventional Commits check:

```pkl
amends "hk:/Config.pkl"
import "hk:/Builtins.pkl"

hooks {
  ["commit-msg"] {
    steps {
      ["conventional-commit"] = Builtins.check_conventional_commit
    }
  }
}
```

The `commit_msg_file` template variable contains the message path. `prepare-commit-msg` also receives `source` and `sha` when Git supplies them. Use that hook to prepare or edit a message before the user’s editor opens.

To check every commit of a pull request, for example in CI, pass a range instead of a message file. hk runs the hook once per commit in `--from-ref..--to-ref` (`--to-ref` defaults to `HEAD`), oldest first, and stops with a failure at the first commit the hook rejects. `--pr` uses the default branch as the start. Reports (`--sarif`, `--junit-xml`, `--gitlab-code-quality`) and `--format` are not supported in this mode:

```sh
hk run commit-msg --from-ref "$BASE_SHA" --to-ref "$HEAD_SHA"
```

To restrict scopes, configure the builtin with a `List<String>`:

```pkl
["conventional-commit"] = (Builtins.check_conventional_commit) {
  allowed_scopes = List("web", "api")
}
```

This accepts `fix(api): fix auth`, `feat(web): add dashboard`, and unscoped messages such as `fix: fix auth`. Other scopes are rejected with a list of allowed values.
Omit `allowed_scopes` to accept any scope, or set `allowed_scopes = List()` to allow only unscoped commits. Each list entry must be a single scope without commas.

The check also requires a blank line between the description and the body, as the specification does: `fix: title` followed directly by `context` is rejected. Git-generated titles such as `Merge ...`, `Revert "..."` and `Reapply "..."` are not validated.

To limit the header length, set `max_header_length`. The limit counts the whole first line, including the type and scope:

```pkl
["conventional-commit"] = (Builtins.check_conventional_commit) {
  max_header_length = 50
}
```

## Other Git events

hk has dedicated handlers for these events:

| Event                | Useful template variables                                 |
| -------------------- | --------------------------------------------------------- |
| `pre-commit`         | Staged file selection                                     |
| `pre-push`           | `hook_args` (remote and URL), `hook_stdin` (updated refs) |
| `commit-msg`         | `commit_msg_file`                                         |
| `prepare-commit-msg` | `commit_msg_file`, `source`, `sha`                        |
| `post-checkout`      | `prev_head`, `new_head`, `is_branch_checkout`             |
| `post-merge`         | `hook_args` (squash flag)                                 |
| `post-rewrite`       | `hook_args` (command), `hook_stdin` (rewritten refs)      |
| `pre-rebase`         | `hook_args` (upstream and optional branch)                |
| `post-commit`        | No event-specific arguments                               |

Dedicated handlers also expose their raw arguments as `hook_args`. See the [run reference](/cli/run) for argument details. Custom hooks can be invoked by name; hooks without a dedicated handler receive an empty `hook_args` value.

`hk run pre-push` reads git's ref lines from stdin only when stdin is not a terminal and `--from-ref` or `--to-ref` is missing. With both flags, it does not read stdin, so `hook_stdin` is empty and an open but idle stdin does not delay the run.

These variables are also available in `condition` and `step_condition` expressions. For example, to run a `post-checkout` step only on branch checkouts and report it as skipped on file checkouts:

```pkl
hooks {
  ["post-checkout"] {
    steps {
      ["install-deps"] {
        step_condition = "is_branch_checkout"
        check = "mise install"
      }
    }
  }
}
```

## Skip a hook or step

```sh
HK_SKIP_STEPS=eslint git commit
HK_SKIP_HOOK=pre-push git push
HK=0 git commit
```

`HK=0` bypasses hk’s installed hook launcher. To persist a preference, use [Git configuration](/configuration#git-configuration), such as `git config --local hk.skipSteps eslint`.
