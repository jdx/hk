# Editors

`hk lsp` is a [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) server. An editor that starts it gets the findings of every step in your project's `check` hook, and formatting from their `check_diff` patches, without a separate plugin for each linter. The editor shows what `hk check` reports, so it agrees with the commit hook and CI.

::: warning Experimental
`hk lsp` is experimental. Its behavior and the code action it offers may change in a minor release.
:::

The server speaks LSP on standard input and output. It also accepts `--stdio`, which some editor clients pass, and ignores it.

## What the server does

- **Diagnostics.** When a file is opened or saved, the server runs the check commands of the `check` hook's steps that select the file, as `hk check <file>` would, and publishes the findings of steps that set [`diagnostic_format`](/configuration#diagnostics). Each step's findings appear as soon as that step finishes. Findings go away when a later check no longer reports them, and every finding of a file is cleared when the editor closes it.
- **Formatting.** "Format document" (`textDocument/formatting`) runs the `check_diff` command of each step that selects the file and returns the patches as edits. The editor applies them; the server never writes a file. The same edits are offered as a `source.fixAll.hk` code action ("Apply hk check_diff fixes").
- **Configuration changes.** Saving a `.pkl` file in the editor, or a change to any `.pkl` file that the editor's file watcher reports, checks every open file again with the new configuration.

Checks never fix: the server passes `--check`, so a `check` hook with `fix = true` still runs only check commands.

### Which steps run

The server runs the steps of the `check` hook. For each file it finds the project the way hk does from the current directory: it looks for `hk.local.pkl`, `.config/hk.local.pkl`, `hk.pkl`, or `.config/hk.pkl` in the file's directory and its parents (only the file `HK_FILE` names, with no fallback to the others, when the server's environment sets it), and runs hk from that project's root, which is the directory above `.config` for a `.config/hk.pkl`. hk stashes nothing for these runs, whatever the hook's `stash` setting, so steps read the saved file and other unstaged changes stay where they are. A failing step does not stop the others either, whatever `fail_fast` says, so every step's findings reach the editor. A file outside any hk project gets no diagnostics and no edits, and a file that no step selects gets none either.

Steps in the `slow` profile sit out unless that profile is enabled, so a slow type check does not hold up every save. Start the server with `--slow` (or `--profile slow`) to enable it, or set `HK_PROFILE` or the `profiles` setting, which each check reads too. Other `--profile` flags are passed on to each check too.

When a file is saved again while its check is still running, the server stops that check, with its steps, and starts a new one. Results of the stopped check are never shown.

### Steps without a diagnostic format

A step that fails without reporting a finding in the file, usually because it has no `diagnostic_format`, shows one diagnostic on the file's first line. It names the step and carries the step's output, so a check that would fail the commit is never silent in the editor. A step with `allow_failure` shows it as a warning; others show an error. A passing step without a format shows nothing.

## Setting up an editor

Point the editor's LSP client at the command `hk lsp`, for every file type. hk must be on the `PATH` the editor uses, or give the absolute path to it.

### Neovim

Tested with Neovim 0.13, using the built-in client (0.11 or later):

```lua
vim.lsp.config('hk', {
  cmd = { 'hk', 'lsp' },
  root_markers = { 'hk.pkl', '.config/hk.pkl', '.git' },
})
vim.lsp.enable('hk')
```

Without `filetypes`, the client starts for every file type. `vim.lsp.buf.format()` formats the buffer with the steps' `check_diff` patches.

### Other editors

Other editors have not been tested. Any LSP client that can start a command for all file types should work: it needs to run `hk lsp` and send open, change, save, and close notifications.

## Limitations

- **Saved files only.** Steps read files from disk, so the server checks the saved file, not unsaved changes in the editor. Diagnostics refer to the saved contents and can be out of place in a buffer edited since.
- **Formatting needs a saved buffer.** The edits are computed from the saved file, so a format request for a buffer whose text differs from the file on disk is refused with an error: save, then format. An editor that formats before writing the file (format on save) therefore gets that error when the buffer has unsaved changes. If the file or the buffer changes while hk computes the edits, the request fails instead of returning edits for other contents.
- **Only `check_diff` formats.** A step formats only if it defines `check_diff`. Steps with only a `fix` command are not used for formatting, since running them would write the file. When two steps both change a file, their patches are applied in order; a patch that no longer applies after an earlier one is skipped and logged. A `check_diff` that fails without printing a patch, such as a formatter that cannot parse the file, is logged with its output and the other steps' patches still apply; if no step changed the file, the formatting request fails with that output. A step with `allow_failure` that fails this way is not reported, though a patch it prints still applies.
- **Findings in other files are not shown.** Only findings for the checked file are published. A step that checks a whole workspace, such as a type checker, can report others; they appear when those files are opened or saved.
- **Columns.** hk does not know whether a tool counts columns in characters or bytes. The server treats them as characters, so a finding on a line with multi-byte characters can be a few columns off.

The server writes what it skipped and why to the editor's LSP log (`window/logMessage`). When hk cannot run at all, for example because `hk.pkl` fails to load, the editor also shows the error once.
