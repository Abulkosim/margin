# Command line

The app binary prints the usage Margin last saved. It makes no network requests and works whether or not Margin is running.

```sh
/Applications/Margin.app/Contents/MacOS/margin --line
# Claude 42%·2h18m   86%·2d     │ Codex 95%·45m     60%·4d
/Applications/Margin.app/Contents/MacOS/margin --line --all
# Personal 42%·2h18m   86%·2d
# Work     71%·4h02m   12%·18h
# Codex    95%·45m     60%·4d
/Applications/Margin.app/Contents/MacOS/margin --line --short    # Personal 42% · resets 16:30
/Applications/Margin.app/Contents/MacOS/margin --json
```

Installed in `~/Applications`? Use that path instead. To type `margin`, link it into a folder on your `PATH`:

```sh
ln -s /Applications/Margin.app/Contents/MacOS/margin ~/.local/bin/margin
```

In Windows Command Prompt, run `"%LOCALAPPDATA%\Margin\Margin.exe" --line`. For an MSI install, run `"%ProgramFiles%\Margin\Margin.exe" --line`. Margin is a windowed app, so the shell may print its prompt before the output. Pipes and redirects work as usual.

`--line` shows one account per tracked provider. Each row shows usage remaining and time to reset for the session, then the week. Set `COLUMNS` to fit a narrow terminal. Margin drops the countdowns, shortens the labels, then drops the weekly window. If the line still won’t fit, it ends in `…`.

`–` means the provider did not report a window. `~42%` marks an old reading. `reset` means the window has reset since the last reading. It becomes `–` when countdowns are hidden. A rejected sign-in shows `signed out`. A failed first reading shows `no data`. A pending first reading shows `…`. When a Claude token expires on disk, Margin shows `idle, last read 3h ago` or `idle, no reading yet`.

Margin checks `CLAUDE_CONFIG_DIR` and `CODEX_HOME` separately. If a variable points to a folder Margin doesn’t track, that provider shows `not tracked`. If it’s unset, Margin shows the default folder (`~/.claude` or `~/.codex`). If that folder isn’t tracked, it uses the tray selection for that provider.

`--line --all` prints one row per account, Claude first, in your account order. `--line --short` shows one account and one window, following **Tray account** and **Tray shows** in Settings (with **Every account**, the lowest one). `--line --short --all` puts all accounts on one line (`Personal 42% · Work 68%`).

`--line` uses colors in a terminal or under Claude Code unless `NO_COLOR` is nonempty. Override with `--line --color` or `--line --no-color`. Short output is always plain. Only the 16 basic colors are used, so your terminal theme applies: yellow below 40% remaining, red below 20%, bold red at 0%.

`--json` reports `schema` (1), `generatedAt`, `appRunning`, and an `accounts` array. `appRunning` is left out when Margin can't tell. Each account has `id`, `provider`, `label`, `email`, `plan`, `fetchedAt`, `stale`, `status` (`ok`, `stale`, `signedOut`, `error`, `pending`), `idle`, `incomplete`, `error` (`kind`, `message`), and `windows` with `id`, `label`, `scope` (`core`, `model`, `other`), `usedPercent`, `remainingPercent`, `resetsAt`, `resetPassed`. `idle` is true when the Claude token expired on disk. `status` stays `signedOut` for compatibility. Run Claude Code to renew the sign-in. `incomplete` is true when an optional limit could not be read, so `windows` may be missing some. `resetPassed` is true when the window has reset with no reading since: its percentages predate the reset and are not current. New fields may be added; `schema` changes only when existing fields change. The output contains account emails but never tokens.

`--version` prints the version and `--help` the flags.

Exit codes: `0` ok, `1` no accounts (`--line` prints `No accounts`) or unreadable settings, `2` bad arguments. `MARGIN_DATA_DIR` points it at another settings folder (used by tests).

## Claude Code statusline

In `~/.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "/Applications/Margin.app/Contents/MacOS/margin --line",
    "refreshInterval": 60
  }
}
```

`refreshInterval` keeps the countdowns moving while the session is idle. Claude Code sets `COLUMNS`, so the line fits the terminal. Codex's own status line only shows its built-in items and cannot run a command, so Margin cannot feed it; Codex users see their limits in the Codex TUI and in Margin.

