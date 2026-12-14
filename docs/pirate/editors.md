---
sourceHash: f8bbc0e67895
---

# Hosts at the chart table: editors

::: warning Still a trial run (experimental)
`hk lsp` is experimental. How it behaves, and the code action it offers, may change in a minor release.
:::

`hk lsp` is a [Language Server Protocol](https://microsoft.github.io/language-server-protocol/) server. A host (yer editor) that starts it hears what every hand in the ship's `check` hook sings out, and gets formatting from their `check_diff` patches, with no separate plugin for each lookout. The host shows what `hk check` reports, so it agrees with the hook and the harbour-master.

The server speaks LSP on standard input and output. It also takes `--stdio`, which some editor clients fly when they start a server, and pays it no mind.

## What the server does {#what-the-server-does}

- **Diagnostics.** When a file is opened or saved, the server runs the check commands of the `check` hook's hands that select it, as `hk check <file>` would, and publishes the findings of the hands that set [`diagnostic_format`](/configuration#diagnostics). Each hand's findings show as soon as that hand is done. A finding goes away when a later check no longer reports it, and every finding of a file is cleared when the host closes it.
- **Formatting.** "Format document" (`textDocument/formatting`) runs the `check_diff` command of each hand that selects the file and hands the patches back as edits. The host applies them; the server never writes a file. The same edits are offered as a `source.fixAll.hk` code action ("Apply hk check_diff fixes").
- **Changed charts.** Saving a `.pkl` file in the host, or a change to any `.pkl` file the host's file watcher reports, inspects every open file again by the new charts.

A check never mends the canvas: the server passes `--check`, so a `check` hook with `fix = true` still runs only check commands.

### Which hands haul {#which-steps-run}

The server musters the hands of the `check` hook. For each file it finds the ship the way hk does from the current directory: it looks for `hk.local.pkl`, `.config/hk.local.pkl`, `hk.pkl`, or `.config/hk.pkl` in the file's directory and its parents (only the file `HK_FILE` names, with no fallback to the others, when the server's environment sets it), and runs hk from that ship's root, which is the directory above `.config` for a `.config/hk.pkl`. hk stows nothing in the stash for these runs, whatever the hook's `stash` setting, so hands read the saved file and other unstaged changes stay where they lie. A hand that fails doesn't stop the rest either; they keep hauling, whatever `fail_fast` says, so every hand's findings reach the editor. A file outside any hk ship gets no diagnostics and no edits, and so does a file that no hand selects.

Hands in the `slow` profile sit this one out unless that profile is enabled, so a slow type check doesn't hold up every save. Start the server with `--slow` (or `--profile slow`) to call them up, or set `HK_PROFILE` or the `profiles` setting, which each check reads too. Other `--profile` flags are passed on to each check too.

When a file is saved again while its check is still hauling, the server stops that check, its hands with it, and starts a new one. What the stopped check found is never shown.

### Hands without a diagnostic format {#steps-without-a-diagnostic-format}

A hand that fails without reporting a finding in the file, most often because it has no `diagnostic_format`, shows one diagnostic on the file's first line. It names the hand and carries its output, so a check that would haul the voyage back to port is never silent in the host. A hand with `allow_failure` shows it as a warning; the others as an error. A hand without a format that passes shows nothing.

## Rigging a host {#setting-up-an-editor}

Point the host's LSP client at the command `hk lsp`, for every file type. hk must be on the `PATH` the host uses, or give the absolute path to it.

### Neovim {#neovim}

Tried and true with Neovim 0.13, on its built-in client (0.11 or later):

```lua
vim.lsp.config('hk', {
  cmd = { 'hk', 'lsp' },
  root_markers = { 'hk.pkl', '.config/hk.pkl', '.git' },
})
vim.lsp.enable('hk')
```

Without `filetypes`, the client starts for every file type. `vim.lsp.buf.format()` formats the buffer with the hands' `check_diff` patches.

### Other hosts {#other-editors}

No other host has been tried yet. Any LSP client that can start a command for all file types should serve: it needs to run `hk lsp` and send open, change, save, and close notifications.

## Where she won't sail {#limitations}

- **Saved files only.** The hands read files from disk, so the server inspects the saved file, not unsaved changes in the host. Diagnostics point at the saved contents and can sit out of place in a buffer edited since.
- **Formatting needs a saved buffer.** The edits are worked out from the saved file, so a format request for a buffer whose text differs from the file on disk is refused with an error: save, then format. A host that formats before writing the file (format on save) gets that error when the buffer has unsaved changes. If the file or the buffer changes while hk works out the edits, the request fails rather than return edits for other contents.
- **Only `check_diff` formats.** A hand formats only if it defines `check_diff`. Hands with only a `fix` command aren't used for formatting, since running them would write the file. When two hands both change a file, their patches are applied in order; a patch that no longer applies after an earlier one is skipped and logged. A `check_diff` that fails without printing a patch, such as a formatter that can't make sense of the file, goes in the log with its output, and the other hands' patches still apply; if no hand changed the file, the formatting request fails with that output. A hand with `allow_failure` that fails this way isn't reported, though a patch it prints still applies.
- **Findings in other files aren't shown.** Only findings for the checked file are published. A hand that inspects a whole workspace, such as a type checker, can report others; they show when those files are opened or saved.
- **Columns.** hk can't tell whether a tool counts columns in characters or bytes. The server takes them as characters, so a finding on a line with multi-byte characters can be a few columns off.

The server writes what it skipped, and why, to the host's LSP log (`window/logMessage`). When hk can't run at all, say because `hk.pkl` fails to load, the host also shows the error once.
