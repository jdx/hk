---
description: What hk sets running when ye call on it, what the chart-maker's language can read and fetch, how a whole-fleet hook reaches every ship, what --safe does and does not promise, and what the experimental --sandbox enforces on each platform.
sourceHash: 9f081b4430f5
---

# Security model: the ship's defences

hk runs the commands the ship's charts declare. Treat `hk.pkl` like a Makefile or a harbour-master's workflow: 'tis code, and running hk in a ship runs that ship's charts with yer own privileges, matey.

hk has no trust prompt, and by default it sandboxes nothing. An experimental [`--sandbox`](#sandbox) mode confines the commands yer charts declare read-only. This page tells plainly what hk does, so ye can decide what to review and where to sail it.

## What counts as code {#what-counts-as-code}

hk executes or evaluates all of these when it loads the charts:

- **The project charts.** hk looks in the current directory, then in each parent directory, for the first directory that has `hk.local.pkl`, `.config/hk.local.pkl`, `hk.pkl`, or `.config/hk.pkl`. `HK_FILE` replaces that search with one path.
- **Everything the charts import or amend.** That includes local files, `https://` modules, `package://` packages, such as the one that provides `Builtins` and `Config`, and `hk:/git/` modules from another ship's Git charts. Whoever can push a tag to that ship decides what charts pinned to the tag will run.
- **Yer sea chest**, `~/.config/hk/config.pkl` (or `$HK_CONFIG_DIR/config.pkl`). Its hands and hooks are added to every ship's charts. When a ship defines the same hand, the ship's definition wins.

A hand's `check`, `check_list_files`, `check_diff`, and `fix` commands, its `shell` and `prefix`, and a hook's `report` command then run on yer own machine as ye, with yer own standing orders. A hand's `env` and a master chart's `env` are added to those orders. hk exports the master chart's `env` to its own process, so every hand and `report` command inherits it.

A ship ye clone does not carry the hooks rigged with `hk install`, because Git does not clone `.git/hooks` or a ship's local config. It does carry its `hk.pkl`, which runs as soon as anything runs hk there.

## What Pkl evaluation can do {#pkl-evaluation}

hk evaluates Pkl with its built-in evaluator, not the `pkl` binary. On a cache miss, evaluation happens before any hand runs; a fresh resolved-charts locker can be loaded without evaluating Pkl again. Calls that load the project charts include `hk validate`, `hk install`, `hk check`, and the hooks Git runs. Evaluation can:

- **Read standing orders** (environment variables) with `read("env:NAME")`. hk records the variables the charts read and includes their values in its locker's cache key.
- **Read local files** with `read("file:///path")` or a relative path. Nothing restricts the path to the ship's own directory.
- **Send a boat ashore.** The charts can `import` or `amends` an `https://` module, `read` an `https://` URL, or import a `package://` package. Packages are downloaded to `HK_PKL_CACHE_DIR`.
- **Fetch from another ship with yer own credentials.** An `hk:/git/<host>/<repository>@<ref>/<path>` import makes hk run the system `git fetch` for `https://<host>/<repository>`, once per ship and ref; the files are kept in `HK_CACHE_DIR`. See [Git repository](/configuration#share-git).

Apart from that `git`, the evaluator has no facility for running a process. Commands run later, when the hands run.

A Git fetch uses yer Git configuration: credential helpers, SSH keys and agent, `core.sshCommand`, and `url.<base>.insteadOf` rules, so the charts can make hk fetch from any ship ye can read. hk sends the fetched files nowhere; they only become charts. hk runs `git` without the standing orders that tie it to the current ship (`GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and the rest of `git rev-parse --local-env-vars`), in a new, empty vessel in hk's locker, with no hooks. It checks nothing out and reads only regular `.pkl` files from Git's object database, so the fetched ship's hooks, filters, Git LFS, symlinks and submodules never run or resolve, and a module path can't leave the fetched tree.

hk does not pin or verify a checksum for a downloaded module or package. The version in the URL, as in `https://github.com/jdx/hk/releases/download/vX.Y.Z/hk@X.Y.Z.zip`, is the only pin. The only check is that a downloaded package is a readable archive.

For a Git module, the ref is the pin. A full commit SHA names exact contents; a tag is whatever the tag pointed to when hk first fetched it, and hk never checks it again. hk refuses branches. It does not verify tag or commit signatures.

Three settings change where evaluation gets its input:

| Setting               | Effect                                                                                                                                                                                                                                                                                                                                           |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `HK_PKL_EMBEDDED`     | On by default. When the charts import the package for the running hk's own version, hk uses the copy embedded in the binary and sends no boat ashore. See [environment variables](/environment_variables#hk-pkl-embedded).                                                                                                                       |
| `HK_PKL_OFFLINE`      | Disables network access, Git fetches included. Packages and Git refs already in the locker, and the embedded package, still load; anything else fails. See [environment variables](/environment_variables#hk-pkl-offline).                                                                                                                                                         |
| `HK_PKL_HTTP_REWRITE` | Rewrites URL prefixes before the evaluator fetches them, in the form `https://source.example/=https://mirror.example/`. It applies to modules and packages alike, so whoever sets it controls what those URLs return. It is part of the charts' cache key. See [environment variables](/environment_variables#hk-pkl-http-rewrite). |

`HK_PKL_HTTP_REWRITE` is read from the standing orders of the hk process. The charts cannot set it, but anything that can set the process environment can use it to point imports at another server.

## Global hooks {#global-hooks}

`hk install --global` (Git 2.54 or newer) writes `hook.hk-<event>.command` and `hook.hk-<event>.event` entries to your global git config: `~/.gitconfig`, or `~/.config/git/config` when that be the one git uses. Run inside a ship with charts, it rigs that ship's enabled hooks other than `check` and `fix`; run anywhere else, it rigs `commit-msg`, `pre-commit`, `pre-push`, and `prepare-commit-msg`. Each hook runs `hk run <event> --from-hook` using the absolute path of the hk that rigged it; the `pre-commit` hook also passes `--staged`. With `--mise` (or `HK_MISE=1`), Git instead runs hk through mise, as `<mise path> x hk -- hk run <event> --from-hook`, using the absolute path of the mise found on `PATH`.

Git then runs hk for those events in every ship on the machine, the whole fleet:

- With no project charts in the ship or any parent directory, hk exits silently. It does not load yer sea chest.
- With project charts, hk evaluates them and runs their hands. This includes a ship ye have just cloned, before ye have read its `hk.pkl`, and a ship where ye never ran `hk install`.

A global install changes who decides that a ship's `hk.pkl` runs on a voyage: without it, ye do, by running `hk install` in the ship; with it, the ship does.

To opt out, set `HK=0` for one command (`HK=0 git commit`), or stand down a global entry in one ship with `git config --local hook.hk-pre-commit.enabled false`. Use the entry's event name for the other hooks.

## What `--safe` does {#safe}

`--safe` is a gate on declared effects. Before any hand starts, hk looks at every command the run could execute: the `check`, `check_list_files`, `check_diff`, or `fix` command for the run, plus the fallback and recheck commands of a check-first hand. Hands whose jobs are all skipped are not examined. hk refuses the whole run if any of those commands has an effect that is unknown or `destructive`:

```text
Error: --safe refused to run:
  probe.check: effect is unknown
```

A command has a known effect only when `hk.pkl` wraps it in `Config.CommandSpec` with `effect = "read"`, `"write"`, or `"destructive"`. A plain string, `Script`, or `Command` has an unknown effect. Most builtins declare effects. See [coding agents](/agents) for how `--safe` fits the clockwork hands' workflow; the MCP server's `start_safe_check` and `start_safe_fix` tools pass it, and `start_check` does not.

`--safe` is not a sandbox:

- The effect is a declaration written in the same `hk.pkl` that defines the command. hk does not observe what a command does. A command declared `read` can still write files, and one declared `write` can still reach the network.
- It does not limit the filesystem, network, or environment a command sees.
- It does not examine a hook's `report` command, which runs after the hands.
- It does not restrict Pkl evaluation, except that it does not fetch `hk:/git/` modules: a ref that isn't already in the locker fails the run. The other reads and downloads described above happen before the gate runs.

So `--safe` helps keep a clockwork hand or automation from running commands yer charts do not vouch for. It does not make untrusted charts safe to run.

## The read-only sandbox (experimental) {#sandbox}

`--sandbox` makes the operating system enforce `effect = "read"`. Every command declared `read` runs in a sandbox that refuses writes outside its own temp directory and the step's [`sandbox_writable`](#sandbox-writable) paths, and refuses network access unless the step sets `sandbox_network`. A hand inspecting the cargo that tries to edit the files it inspects leaves them untouched, unless they lie under one of its `sandbox_writable` paths, and fails if its tool owns up to the refused write:

```sh
hk check --all --sandbox
HK_SANDBOX=1 hk run pre-commit
git config hk.sandbox true
```

The sandbox is experimental, matey: what it enforces and how it is configured may change.

### Which commands sail inside it {#sandbox-commands}

It covers every hand's command declared `read` (usually `check`, `check_list_files`, and `check_diff`, the ones inspecting the cargo) and a hook's `report` command declared `read`. It also covers the drills of `hk test` when `HK_SANDBOX=1` is set. It does not cover:

- Commands declared `write` or `destructive`, such as the sailmakers mending the canvas. Several of the standing crew's checks that write a cache, such as `ruff`, `mypy`, and `cargo_clippy`, are declared `write` and run unsandboxed.
- Commands with no declared effect. hk warns about them under `--sandbox`; add `--safe` to refuse to run them.
- hk itself, its git operations, and Pkl evaluation.
- A lookout with `cache = true` that already passed on the same inputs. hk lets it stand down without running anything, even when that pass was logged without `--sandbox` or with other `sandbox_writable` or `sandbox_network` settings. Set `HK_CACHE=0` to run it under the current settings.

The effect is declared by the same `hk.pkl` that defines the command, so the charts can opt a command out by declaring it `write`. The sandbox guards ye from a declared-read command that misbehaves, such as a lookout, plugin, or tool that edits files, phones home, or has been compromised. It does not make an untrusted `hk.pkl` safe to run.

### Where a sandboxed hand can still write {#sandbox-writable}

- Its own temp directory. hk makes a fresh one for each command inside `TMPDIR`, points `TMPDIR`, `TMP`, and `TEMP` at it, and deletes it afterward. With `TMPDIR` unset, that is the system default (`/tmp` on Linux). If the directory does not exist, is not writable, or is inside the work tree, hk refuses to run before any hand starts. A hand's `env` that sets `TMPDIR`, `TMP`, or `TEMP` replaces these, and a tool that writes there then fails unless the path is writable.
- The hand's `sandbox_writable` paths, such as a lookout's cache directory:

  ```pkl
  ["ruff_format"] = (Builtins.ruff_format) {
      sandbox_writable = List(".ruff_cache")
  }
  ```

  A relative path is relative to the root of the ship (the repository root), or under `hk test` to the drill's directory, which with `tmpdir` is a fixture directory outside the repository. A path that does not exist is created as a directory before the command runs. hk refuses a path that is the ship's root or one of its parents, or a parent of the git directory, which may lie outside the work tree (a linked worktree, `--separate-git-dir`, or `GIT_DIR`). Naming a git directory itself (including a linked worktree's common git directory), or a path inside one, is allowed.
- Terminal and null devices such as `/dev/null` and `/dev/tty`, and on Linux `/dev/shm`. hk refuses to sail with the work tree or git directory stowed under `/dev/shm`.

Everything else is read-only to the command: the working tree, `.git` (including its hooks and config), yer home directory, hk's own locker, and `/tmp`. hk sets `GIT_OPTIONAL_LOCKS=0` so `git status` does not try to refresh the index. Listing `.git` in `sandbox_writable` lets a command change hooks and config that later run outside the sandbox.

A writable path stays writable after the command ends. If an unsandboxed command later trusts what is there, such as a build cache, a sandboxed command can influence it through that path.

`sandbox_network = true` gives a hand's read commands network access, including UNIX domain sockets, which some tools use to talk to their plugins. That also lets them reach services on yer own machine that may act outside the sandbox for them, so allow it only for hands that need it.

### Linux {#sandbox-linux}

hk restricts itself with [Landlock](https://docs.kernel.org/userspace-api/landlock.html) and a seccomp filter, then executes the command. Both are inherited by every process the command starts, including processes that call `setsid` or keep running after the hand finishes, and neither can be removed.

It needs Linux 6.2 or newer (Landlock ABI 3) with Landlock enabled (it is listed in `/sys/kernel/security/lsm`), on x86_64, aarch64, or riscv64. A container's seccomp policy can also forbid hoisting the sandbox, so hk first hoists it in a test process and checks that a write outside its allowed paths is refused. If any of this fails, hk refuses to run before any hand starts:

```text
Error: --sandbox: cannot enforce read-only commands on this system: the kernel's Landlock ABI is 2; hk needs ABI 3 (Linux 6.2) or newer
hk refused to run any step. To run them unsandboxed, drop --sandbox, unset HK_SANDBOX, and unset hk.sandbox (git config --unset hk.sandbox, with --global or --system where it is set).
```

Enforced on every supported kernel:

- **Files.** The command cannot create, write, truncate, rename, link, or delete files, or create directories, symlinks, FIFOs, or device nodes, outside its writable paths. hk resolves each writable path, its temp directory too, afore the command sets sail; if part o' one has since been swapped for a symlink (by a process left runnin' by a command that could write there), the command fails rather than bein' let write where the symlink points.
- **Network and other processes.** Without `sandbox_network`, the command cannot create sockets other than netlink and `socketpair`: no TCP, UDP, ICMP, vsock, or UNIX domain sockets. That includes DNS lookups and connections to `localhost`, and it stops the command from asking a process outside the sandbox to write for it (the systemd user manager over D-Bus, a tmux server, or the Docker daemon). On Linux 6.7 and newer, Landlock also refuses TCP connect and bind.
- **Terminal.** It cannot type into the terminal hk runs in (`TIOCSTI`).
- **Processes.** It cannot trace or write into the memory of processes outside the sandbox. `io_uring` is unavailable to it, and a 32-bit x86 program is killed.

Not enforced, so keep a weather eye on these:

- **File metadata.** Landlock does not restrict `chmod`, `chown`, timestamps, or extended attributes, so a command can still change the mode of a file it can read. Git reports a changed executable bit as a modification.
- **Reads.** A command can read anything yer user can, secrets included.
- **Signals.** Before Linux 6.12 (Landlock ABI 6), a command can signal yer other processes.
- **With `sandbox_network`,** the network is open, including services on `localhost` that may act on yer behalf.

### macOS {#sandbox-macos}

hk runs the command with `/usr/bin/sandbox-exec` and a Seatbelt profile. The profile is inherited by every process the command starts, including processes that call `setsid`. Apple marks `sandbox-exec` deprecated, but it works on current macOS; hk was tested on macOS 27.2.1. If it stops working, hk refuses to run before any hand starts.

Enforced:

- **Files.** The command cannot create, write, truncate, rename, link, or delete files, or change their mode, flags, timestamps, or extended attributes, outside its writable paths.
- **Other processes.** It cannot send Apple events, look up Mach services other than a short list of system services (user lookups, logging, preferences, and certificate checks), or signal processes outside the sandbox. This stops `launchctl submit`, `open`, and scripting Terminal from starting a process outside the sandbox.
- **Network.** Without `sandbox_network`, it has no network and no UNIX domain sockets.

Not enforced:

- **Reads.** A command can read anything yer user can.
- **The per-user temp directory.** Bare `mktemp` on macOS ignores `TMPDIR` and writes to the per-user temp directory, which the sandbox refuses. Use `mktemp "$TMPDIR/name.XXXXXX"`.

macOS logs each refusal. To see what a failing command was refused:

```sh
log show --last 5m --style compact --predicate 'sender == "Sandbox"'
```

### Other platforms {#sandbox-other}

Windows and other platforms have no sandbox. `--sandbox` fails before any hand starts.

### When a sandboxed hand fails {#sandbox-failures}

A refused write fails with the tool's own error, usually `Permission denied` or `Operation not permitted`. When a sandboxed command fails with output like that, hk adds a hint at the end of the run naming the hand, `sandbox_writable`, and `sandbox_network`. hk cannot see the refusal itself, so the hint says the failure _may_ come from the sandbox.

Most of the standing crew with read commands pass their own drills under the sandbox on Linux. These need an allowance on the hand:

| Standing crew (builtin) | Allowance | Why |
| --- | --- | --- |
| `ansible_lint` | `sandbox_writable = List("~/.ansible/tmp")` | Ansible's local temp directory |
| `clj_kondo` | `sandbox_writable = List(".clj-kondo/.cache")` | Its analysis cache |
| `osv_scanner` | `sandbox_network = true` | Asks the OSV database |
| `phpstan` | `sandbox_writable = List("/tmp")` | PHP's opcache lock file; refused when the ship lies under `/tmp` |
| `pinact` | `sandbox_network = true` | Looks up action versions on GitHub |
| `ruff_format` | `sandbox_writable = List(".ruff_cache")` | Its cache |
| `ryl`, `ryl_format`, `ryl_markdown`, `ryl_markdown_format` | `sandbox_writable = List(".ryl_cache")` | Its cache |
| `snakemake` | `sandbox_writable = List(".snakemake", "~/.cache/snakemake")` | Its working and source cache directories |
| `tf_lint` | `sandbox_network = true` | Hails its plugins over UNIX sockets |
| `uv_export`, `uv_lock` | `sandbox_writable = List("~/.cache/uv")` | uv's cache (`uv cache dir`) |

Refit the builtin to add one:

```pkl
["uv_lock"] = (Builtins.uv_lock) {
    sandbox_writable = List("~/.cache/uv")
}
```

Two of the standing crew write beside or into the very files they inspect. `python_check_ast` (`python3 -m py_compile`) writes `__pycache__` next to each file, so it works only with each inspected directory's `__pycache__` in `sandbox_writable` (`pkg/__pycache__` for `pkg/a.py`), or with `PYTHONPYCACHEPREFIX` in the hand's `env` pointing at one directory in `sandbox_writable`. `tombi_format` (`tombi format --check`) opens each file for writing, so it fails unless the inspected files themselves are writable, which scuttles the sandbox.

## What hk does not do {#limits}

- It does not ask before running a ship's `hk.pkl`, and has no trust or allowlist mechanism for charts.
- It does not sandbox hands or `report` commands unless ye pass [`--sandbox`](#sandbox), and then only commands declared `read`. It never sandboxes Pkl evaluation.
- It does not verify checksums or signatures for modules and packages it downloads.
- It does not check that a command's declared effect matches what it does. `--sandbox` enforces `read` on Linux and macOS within the limits above; it does not check `write` or `destructive`.

## Reporting a vulnerability {#reporting}

See [SECURITY.md](https://github.com/jdx/hk/blob/main/SECURITY.md).
