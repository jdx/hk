---
description: What running hk executes, what Pkl evaluation can read and fetch, how global hooks reach every repository, what --safe does and does not guarantee, and what the experimental --sandbox enforces on each platform.
---

# Security model

hk runs the commands your configuration declares. Treat `hk.pkl` like a Makefile or a CI workflow: it is code, and running hk in a repository runs that repository's configuration with your privileges.

hk has no trust prompt, and by default it does not sandbox anything. An experimental [`--sandbox`](#sandbox) mode confines the commands a configuration declares read-only. This page states what hk does so you can decide what to review and where to run it.

## What counts as code {#what-counts-as-code}

hk executes or evaluates all of the following when it loads configuration:

- **The project config.** hk looks in the current directory, then in each parent directory, for the first directory that has `hk.local.pkl`, `.config/hk.local.pkl`, `hk.pkl`, or `.config/hk.pkl`. `HK_FILE` replaces that search with one path.
- **Everything the config imports or amends.** That includes local files, `https://` modules, `package://` packages such as the one that provides `Builtins` and `Config`, and `hk:/git/` modules from a Git repository. Whoever can push a tag to that repository decides what a configuration pinned to the tag runs.
- **The user config**, `~/.config/hk/config.pkl` (or `$HK_CONFIG_DIR/config.pkl`). Its steps and hooks are added to every project's configuration. When a project defines the same step, the project's definition wins.

A step's `check`, `check_list_files`, `check_diff`, and `fix` commands, its `shell` and `prefix`, and a hook's `report` command then run on your machine as you, with your environment. A step's `env` and a root config's `env` are added to that environment. hk exports the root config's `env` to its own process, so every step and `report` command inherits it.

A repository you clone does not carry hooks installed with `hk install`, because Git does not clone `.git/hooks` or a repository's local config. It does carry its `hk.pkl`, which runs as soon as anything runs hk there.

## What Pkl evaluation can do {#pkl-evaluation}

hk evaluates Pkl with its built-in evaluator, not the `pkl` binary. On a cache miss, evaluation happens before any step runs; a fresh resolved configuration cache can be loaded without evaluating Pkl again. Commands that load project configuration include `hk validate`, `hk install`, `hk check`, and the hooks Git runs. Evaluation can:

- **Read environment variables** with `read("env:NAME")`. hk records the variables a config reads and includes their values in its config cache key.
- **Read local files** with `read("file:///path")` or a relative path. Nothing restricts the path to the project directory.
- **Fetch over the network.** A config can `import` or `amends` an `https://` module, `read` an `https://` URL, or import a `package://` package. Packages are downloaded to `HK_PKL_CACHE_DIR`.
- **Fetch from a Git repository with your credentials.** An `hk:/git/<host>/<repository>@<ref>/<path>` import makes hk run the system `git fetch` for `https://<host>/<repository>`, once per repository and ref; the files are kept in `HK_CACHE_DIR`. See [Git repository](/configuration#share-git).

Apart from that `git`, the evaluator has no facility for running a process. Commands run later, when steps run.

A Git fetch uses your Git configuration: credential helpers, SSH keys and agent, `core.sshCommand`, and `url.<base>.insteadOf` rules, so a config can make hk fetch any repository you can read. hk does not send the fetched files anywhere; they only become configuration. hk runs `git` without the variables that tie it to the current repository (`GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and the rest of `git rev-parse --local-env-vars`), in a new empty repository under the cache, with no hooks. It checks nothing out and reads only regular `.pkl` files from Git's object database, so the fetched repository's hooks, filters, Git LFS, symlinks and submodules never run or resolve, and a module path cannot leave the fetched tree.

hk does not pin or verify a checksum for a downloaded module or package. The version in the URL, as in `https://github.com/jdx/hk/releases/download/vX.Y.Z/hk@X.Y.Z.zip`, is the only pin. The only check is that a downloaded package is a readable archive.

For a Git module, the ref is the pin. A full commit SHA names exact contents; a tag is whatever the tag pointed to when hk first fetched it, and hk never checks it again. A branch, written `@~name`, is fetched again after `HK_PKL_GIT_BRANCH_TTL` seconds (an hour by default), so anyone who can push to the branch changes what every repository following it runs, without a change in those repositories; protect the branch as you would the repositories that use it, or pin a tag or commit instead. hk does not verify tag or commit signatures.

Three settings change where evaluation gets its input:

| Setting                | Effect                                                                                                                                                                         |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `HK_PKL_EMBEDDED`      | On by default. When a config imports the package for the running hk's own version, hk uses the copy embedded in the binary and makes no request. See [environment variables](/environment_variables#hk-pkl-embedded). |
| `HK_PKL_OFFLINE`       | Disables network access, including Git fetches. Packages and Git refs already in the cache, and the embedded package, still load; anything else fails. See [environment variables](/environment_variables#hk-pkl-offline). |
| `HK_PKL_HTTP_REWRITE`  | Rewrites URL prefixes before the evaluator fetches them, in the form `https://source.example/=https://mirror.example/`. It applies to modules and packages alike, so whoever sets it controls what those URLs return. It is part of the config cache key. See [environment variables](/environment_variables#hk-pkl-http-rewrite). |

`HK_PKL_HTTP_REWRITE` is read from the environment of the hk process. A config cannot set it, but anything that can set the process environment can use it to point imports at another server.

## Global hooks {#global-hooks}

`hk install --global` (Git 2.54 or newer) writes `hook.hk-<event>.command` and `hook.hk-<event>.event` entries to your global git config: `~/.gitconfig`, or `~/.config/git/config` when that is the one git uses. Run inside a project with a config, it installs that project's enabled hooks other than `check` and `fix`; run anywhere else, it installs `commit-msg`, `pre-commit`, `pre-push`, and `prepare-commit-msg`. Each hook runs `hk run <event> --from-hook` using the absolute path of the hk that installed it; the `pre-commit` hook also passes `--staged`. With `--mise` (or `HK_MISE=1`), Git instead runs hk through mise, as `<mise path> x hk -- hk run <event> --from-hook`, using the absolute path of the mise found on `PATH`.

Git then runs hk for those events in every repository on the machine:

- With no project config in the repository or any parent directory, hk exits silently. It does not load the user config.
- With a project config, hk evaluates it and runs its steps. This includes a repository you have just cloned, before you have read its `hk.pkl`, and a repository where you never ran `hk install`.

A global install changes who decides that a repository's `hk.pkl` runs on commit: without it, you do, by running `hk install` in the repository; with it, the repository does.

To opt out, set `HK=0` for one command (`HK=0 git commit`), or disable a global entry in one repository with `git config --local hook.hk-pre-commit.enabled false`. Use the entry's event name for the other hooks.

## What `--safe` does {#safe}

`--safe` is a gate on declared effects. Before any step starts, hk looks at every command the run could execute: the `check`, `check_list_files`, `check_diff`, or `fix` command for the run, plus the fallback and recheck commands of a check-first step. Steps whose jobs are all skipped are not examined. hk refuses the whole run if any of those commands has an effect that is unknown or `destructive`:

```text
Error: --safe refused to run:
  probe.check: effect is unknown
```

A command has a known effect only when `hk.pkl` wraps it in `Config.CommandSpec` with `effect = "read"`, `"write"`, or `"destructive"`. A plain string, `Script`, or `Command` has an unknown effect. Most builtins declare effects. See [coding agents](/agents) for how `--safe` fits an agent workflow; the MCP server's `start_safe_check` and `start_safe_fix` tools pass it, and `start_check` does not.

`--safe` is not a sandbox:

- The effect is a declaration written in the same `hk.pkl` that defines the command. hk does not observe what a command does. A command declared `read` can still write files, and one declared `write` can still reach the network.
- It does not limit the filesystem, network, or environment a command sees.
- It does not examine a hook's `report` command, which runs after the steps.
- It does not restrict Pkl evaluation, except that it does not fetch `hk:/git/` modules: a ref that is not already in the cache fails the run. The other reads and downloads described above happen before the gate runs.

So `--safe` helps keep an agent or automation from running commands your configuration does not vouch for. It does not make an untrusted configuration safe to run.

## The read-only sandbox (experimental) {#sandbox}

`--sandbox` makes the operating system enforce `effect = "read"`. Every command declared `read` runs in a sandbox that refuses writes outside its own temp directory and the step's [`sandbox_writable`](#sandbox-writable) paths, and refuses network access unless the step sets `sandbox_network`. A check that tries to edit the files it checks leaves them unchanged, unless they are under one of its `sandbox_writable` paths, and fails if its tool reports the refused write:

```sh
hk check --all --sandbox
HK_SANDBOX=1 hk run pre-commit
git config hk.sandbox true
```

The sandbox is experimental: what it enforces and how it is configured may change.

### Which commands it covers {#sandbox-commands}

It covers every step command declared `read` (usually `check`, `check_list_files`, and `check_diff`) and a hook's `report` command declared `read`. It also covers `hk test` when `HK_SANDBOX=1` is set. It does not cover:

- Commands declared `write` or `destructive`, such as fixers. Several builtin checks that write a cache, such as `ruff`, `mypy`, and `cargo_clippy`, are declared `write` and run unsandboxed.
- Commands with no declared effect. hk warns about them under `--sandbox`; add `--safe` to refuse to run them.
- hk itself, its git operations, and Pkl evaluation.
- A check with `cache = true` that already passed on the same inputs. hk skips it without running anything, even when that pass was recorded without `--sandbox` or with other `sandbox_writable` or `sandbox_network` settings. Set `HK_CACHE=0` to run it under the current settings.

The effect is declared by the same `hk.pkl` that defines the command, so a configuration can opt a command out by declaring it `write`. The sandbox protects you from a declared-read command that misbehaves, such as a linter, plugin, or tool that edits files, phones home, or has been compromised. It does not make an untrusted `hk.pkl` safe to run.

### What a sandboxed command can write {#sandbox-writable}

- Its own temp directory. hk creates a fresh one for each command inside `TMPDIR`, points `TMPDIR`, `TMP`, and `TEMP` at it, and deletes it afterward. With `TMPDIR` unset, that is the system default (`/tmp` on Linux). If the directory does not exist, is not writable, or is inside the work tree, hk refuses to run before any step starts. A step's `env` that sets `TMPDIR`, `TMP`, or `TEMP` replaces these, and a tool that writes there then fails unless the path is writable.
- The step's `sandbox_writable` paths, such as a checker's cache directory:

  ```pkl
  ["ruff_format"] = (Builtins.ruff_format) {
      sandbox_writable = List(".ruff_cache")
  }
  ```

  A relative path is relative to the repository root, or under `hk test` to the test's directory, which with `tmpdir` is a fixture directory outside the repository. A path that does not exist is created as a directory before the command runs. hk refuses a path that is the repository root or one of its parents, or a parent of the git directory, which may be outside the work tree (a linked worktree, `--separate-git-dir`, or `GIT_DIR`). Naming a git directory itself (including a linked worktree's common git directory), or a path inside one, is allowed.
- Terminal and null devices such as `/dev/null` and `/dev/tty`, and on Linux `/dev/shm`. hk refuses to run with the work tree or git directory under `/dev/shm`.

Everything else is read-only to the command: the working tree, `.git` (including hooks and config), your home directory, hk's own cache, and `/tmp`. hk sets `GIT_OPTIONAL_LOCKS=0` so `git status` does not try to refresh the index. Listing `.git` in `sandbox_writable` lets a command change hooks and config that later run outside the sandbox.

A writable path stays writable after the command ends. If an unsandboxed command later trusts what is there, such as a build cache, a sandboxed command can influence it through that path.

`sandbox_network = true` gives a step's read commands network access, including UNIX domain sockets, which some tools use to talk to their plugins. That also lets them reach services on your machine that may act outside the sandbox for them, so allow it only for steps that need it.

### Linux {#sandbox-linux}

hk restricts itself with [Landlock](https://docs.kernel.org/userspace-api/landlock.html) and a seccomp filter, then executes the command. Both are inherited by every process the command starts, including processes that call `setsid` or keep running after the step ends, and neither can be removed.

It needs Linux 6.2 or newer (Landlock ABI 3) with Landlock enabled (it is listed in `/sys/kernel/security/lsm`), on x86_64, aarch64, or riscv64. A container's seccomp policy can also forbid installing the sandbox, so hk first installs it in a test process and checks that a write outside its allowed paths is refused. If any of this fails, hk refuses to run before any step starts:

```text
Error: --sandbox: cannot enforce read-only commands on this system: the kernel's Landlock ABI is 2; hk needs ABI 3 (Linux 6.2) or newer
hk refused to run any step. To run them unsandboxed, drop --sandbox, unset HK_SANDBOX, and unset hk.sandbox (git config --unset hk.sandbox, with --global or --system where it is set).
```

Enforced on every supported kernel:

- **Files.** The command cannot create, write, truncate, rename, link, or delete files, or create directories, symlinks, FIFOs, or device nodes, outside its writable paths. hk resolves each writable path, its temp directory included, before the command starts; if part of one has since been replaced with a symlink (by a process left running by a command that could write there), the command fails rather than being allowed to write where the symlink points.
- **Network and other processes.** Without `sandbox_network`, the command cannot create sockets other than netlink and `socketpair`: no TCP, UDP, ICMP, vsock, or UNIX domain sockets. That includes DNS lookups and connections to `localhost`, and it stops the command from asking a process outside the sandbox to write for it (the systemd user manager over D-Bus, a tmux server, or the Docker daemon). On Linux 6.7 and newer, Landlock also refuses TCP connect and bind.
- **Terminal.** It cannot type into the terminal hk runs in (`TIOCSTI`).
- **Processes.** It cannot trace or write into the memory of processes outside the sandbox. `io_uring` is unavailable to it, and a 32-bit x86 program is killed.

Not enforced:

- **File metadata.** Landlock does not restrict `chmod`, `chown`, timestamps, or extended attributes, so a command can still change the mode of a file it can read. Git reports a changed executable bit as a modification.
- **Reads.** A command can read anything your user can, including secrets.
- **Signals.** Before Linux 6.12 (Landlock ABI 6), a command can signal your other processes.
- **With `sandbox_network`,** the network is open, including services on `localhost` that may act on your behalf.

### macOS {#sandbox-macos}

hk runs the command with `/usr/bin/sandbox-exec` and a Seatbelt profile. The profile is inherited by every process the command starts, including processes that call `setsid`. Apple marks `sandbox-exec` deprecated, but it works on current macOS; hk was tested on macOS 27.2.1. If it stops working, hk refuses to run before any step starts.

Enforced:

- **Files.** The command cannot create, write, truncate, rename, link, or delete files, or change their mode, flags, timestamps, or extended attributes, outside its writable paths.
- **Other processes.** It cannot send Apple events, look up Mach services other than a short list of system services (user lookups, logging, preferences, and certificate checks), or signal processes outside the sandbox. This stops `launchctl submit`, `open`, and scripting Terminal from starting a process outside the sandbox.
- **Network.** Without `sandbox_network`, it has no network and no UNIX domain sockets.

Not enforced:

- **Reads.** A command can read anything your user can.
- **The per-user temp directory.** Bare `mktemp` on macOS ignores `TMPDIR` and writes to the per-user temp directory, which the sandbox refuses. Use `mktemp "$TMPDIR/name.XXXXXX"`.

macOS logs each refusal. To see what a failing command was refused:

```sh
log show --last 5m --style compact --predicate 'sender == "Sandbox"'
```

### Other platforms {#sandbox-other}

Windows and other platforms have no sandbox. `--sandbox` fails before any step starts.

### When a sandboxed step fails {#sandbox-failures}

A refused write fails with the tool's own error, usually `Permission denied` or `Operation not permitted`. When a sandboxed command fails with output like that, hk adds a hint at the end of the run naming the step, `sandbox_writable`, and `sandbox_network`. hk cannot see the refusal itself, so the hint says the failure _may_ come from the sandbox.

Most builtins with read commands pass their own tests under the sandbox on Linux. These need an allowance on the step:

| Builtin | Allowance | Why |
| --- | --- | --- |
| `ansible_lint` | `sandbox_writable = List("~/.ansible/tmp")` | Ansible's local temp directory |
| `clj_kondo` | `sandbox_writable = List(".clj-kondo/.cache")` | Its analysis cache |
| `osv_scanner` | `sandbox_network = true` | Queries the OSV database |
| `phpstan` | `sandbox_writable = List("/tmp")` | PHP's opcache lock file; refused when the repository is under `/tmp` |
| `pinact` | `sandbox_network = true` | Resolves action versions on GitHub |
| `ruff_format` | `sandbox_writable = List(".ruff_cache")` | Its cache |
| `ryl`, `ryl_format`, `ryl_markdown`, `ryl_markdown_format` | `sandbox_writable = List(".ryl_cache")` | Its cache |
| `snakemake` | `sandbox_writable = List(".snakemake", "~/.cache/snakemake")` | Its working and source cache directories |
| `tf_lint` | `sandbox_network = true` | Talks to its plugins over UNIX sockets |
| `uv_export`, `uv_lock` | `sandbox_writable = List("~/.cache/uv")` | uv's cache (`uv cache dir`) |

Amend the builtin to add one:

```pkl
["uv_lock"] = (Builtins.uv_lock) {
    sandbox_writable = List("~/.cache/uv")
}
```

Two builtins write beside or into the files they check. `python_check_ast` (`python3 -m py_compile`) writes `__pycache__` next to each file, so it works only with each checked directory's `__pycache__` in `sandbox_writable` (`pkg/__pycache__` for `pkg/a.py`), or with `PYTHONPYCACHEPREFIX` in the step's `env` pointing at one directory in `sandbox_writable`. `tombi_format` (`tombi format --check`) opens each file for writing, so it fails unless the checked files themselves are writable, which defeats the sandbox.

## What hk does not do {#limits}

- It does not ask before running a repository's `hk.pkl`, and has no trust or allowlist mechanism for configs.
- It does not sandbox steps or `report` commands unless you pass [`--sandbox`](#sandbox), and then only commands declared `read`. It never sandboxes Pkl evaluation.
- It does not verify checksums or signatures for modules and packages it downloads.
- It does not check that a command's declared effect matches what it does. `--sandbox` enforces `read` on Linux and macOS within the limits above; it does not check `write` or `destructive`.

## Reporting a vulnerability {#reporting}

See [SECURITY.md](https://github.com/jdx/hk/blob/main/SECURITY.md).
