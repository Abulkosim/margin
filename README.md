# Margin

**Claude Code and Codex usage in your menu bar.** Usage remaining and reset times for every account you use, in the macOS menu bar or the Windows system tray. Free and open source.

[![CI](https://github.com/Abulkosim/margin/actions/workflows/ci.yml/badge.svg)](https://github.com/Abulkosim/margin/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Abulkosim/margin)](https://github.com/Abulkosim/margin/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Abulkosim/margin/total)](https://github.com/Abulkosim/margin/releases)
[![Platforms](https://img.shields.io/badge/platform-macOS%2012%2B%20%C2%B7%20Windows%2010%2F11-747a87)](docs/install.md)
[![MIT license](https://img.shields.io/badge/license-MIT-747a87)](LICENSE)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/Abulkosim/margin/badge)](https://scorecard.dev/viewer/?uri=github.com/Abulkosim/margin)

[Download](https://github.com/Abulkosim/margin/releases/latest) · [Install](#install) · [Keyboard](#keyboard) · [Connect accounts](#connect-accounts) · [Command line](#command-line) · [Privacy](#privacy) · [Changelog](CHANGELOG.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png" />
  <img src="docs/images/hero-light.png" alt="Margin popover open below its menu bar icon, next to a terminal running margin --line, with sample accounts" width="880" />
</picture>

<sub>Interface preview with sample data.</sub>

## Install

1. Download **v0.12.1**: [macOS 12+ (Universal DMG)](https://github.com/Abulkosim/margin/releases/download/v0.12.1/Margin_0.12.1_universal.dmg) · [Windows x64 (Setup EXE)](https://github.com/Abulkosim/margin/releases/download/v0.12.1/Margin_0.12.1_x64-setup.exe) · [MSI](https://github.com/Abulkosim/margin/releases/download/v0.12.1/Margin_0.12.1_x64_en-US.msi)
2. Open it. Margin finds the Claude Code and Codex sign-ins already on your computer.

Builds are not signed with an Apple Developer ID or Windows publisher certificate, so the first launch shows a warning:

- **macOS.** Drag Margin to Applications and open it. On macOS 15 and later, when **“Margin” Not Opened** appears, click **Done**, then **System Settings → Privacy & Security → Open Anyway**. Margin lives in the menu bar, with no Dock icon.
- **Windows.** On **Windows protected your PC**, click **More info → Run anyway**. If Smart App Control blocks Margin, there’s no **Run anyway** option.

Updates are signed and verified in the app. Margin checks daily and never installs on its own. On a Mac you can also run `brew install --cask Abulkosim/tap/margin`; winget is not available yet. Full guide with uninstall: [docs/install.md](docs/install.md).

## What it shows

- **Many accounts at once.** Finds existing Claude Code and Codex sign-ins, including separate configuration folders; add more in Settings.
- **Make active (beta).** Switch which account Claude Code or Codex uses, after a confirmation, with a backup of the previous sign-in. It hasn't had enough real-world testing yet.
- **Session, weekly, and model limits.** Usage remaining, reset countdown and time, and a pace line: "On pace", or when usage runs out at the current rate.
- **Cards or a compact table.** One card per account, or one row per account that opens to the same detail. Switch in Settings → General → Appearance → **Overview**, or with ⌘1 and ⌘2.
- **Last-known values, labeled.** A failed request keeps the last reading with its age. A limit past its reset shows a dashed bar and no percentage until the next reading. Missing data stays unknown, never guessed.
- **Alerts.** Choose any of 50%, 20%, 10%, 5%, or 0% left in Settings → General → Notifications → **Notify at**. Margin can also warn when a limit may run out early, when an account stops updating for 30 minutes, or when a session or weekly limit resets after a usage alert. Connection errors count as not updating only while an account from the other provider still updates, so offline time and sleep stay silent. With one provider, Margin can't tell a usage server failure from being offline and stays quiet. Settings has a test notification; Margin can tell it sent one, not that the system displayed it.

## Command line

`margin --line` prints the usage Margin last saved, without a network request:

```text
Claude 72%·2h18m   42%·4d6h   │ Codex 91%·3h40m   68%·5d2h
```

Use it as your Claude Code statusline. In `~/.claude/settings.json`:

```json
{
  "statusLine": {
    "type": "command",
    "command": "/Applications/Margin.app/Contents/MacOS/margin --line",
    "refreshInterval": 60
  }
}
```

`margin --line --all` prints one row per account. `margin --json` prints a report for all accounts. Flags, Windows paths, colors and the JSON schema: [docs/cli.md](docs/cli.md).

## Why Margin

|  | Margin | [CodexBar](https://github.com/steipete/CodexBar) | [Claude Usage Tracker](https://github.com/hamed-elfayome/Claude-Usage-Tracker) | Claude Code `/usage`, Codex `/status` |
| --- | :-: | :-: | :-: | :-: |
| macOS | ✓ | ✓ | ✓ | ✓ |
| Windows | ✓ | – | – | ✓ |
| Multiple accounts | ✓ | ✓ | ✓ | – |
| Claude and Codex together | ✓ | ✓ | ✓ | – |
| OAuth only, no browser cookies | ✓ | – | – | ✓ |
| Updates while the CLI is idle | Until the token expires | ✓ | ✓ | – |
| Free, MIT | ✓ | ✓ | ✓ | – |

While the CLI is idle, usage refreshes until the token expires. Margin then shows the last reading until the CLI next runs.

CodexBar supports over 100 providers. Pick it if you need more than Claude and Codex.

## Screenshots

| Compact overview | History |
| :-: | :-: |
| <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/compact-dark.png" /><img src="docs/images/compact-light.png" alt="Compact overview with one row per sample account" width="300" /></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/images/history-dark.png" /><img src="docs/images/history-light.png" alt="Seven-day session history for a sample account" width="300" /></picture> |

<sub>Interface previews with sample data.</sub>

## Keyboard

| Keys | Action |
| --- | --- |
| ⌘R | Refresh usage |
| ⌘, | Open Settings |
| ⌘1, ⌘2 | Cards, compact table |
| ↑ ↓ Home End | Move between rows in the compact table |
| → ← | Open or close the focused row |
| Esc | Leave Settings, or close the window |

On Windows, use Ctrl in place of ⌘.

## Connect accounts

Sign in through Claude Code or Codex first. Margin reads those OAuth credentials; API-key-only accounts are unsupported. Keep each account in its own configuration folder.

| Provider | Default credentials | Custom configuration |
| --- | --- | --- |
| Claude | `~/.claude/.credentials.json`; on macOS the `Claude Code-credentials` Keychain item, read first | `CLAUDE_CONFIG_DIR` or an added folder; on macOS its `Claude Code-credentials-<suffix>` Keychain item, read first |
| Codex | `~/.codex/auth.json` | `CODEX_HOME` or an added folder |

For a second Claude account, start Claude Code with its own folder and sign in. On macOS, use Terminal.

```sh
CLAUDE_CONFIG_DIR=~/.claude-work claude
```

On Windows, use a separate PowerShell window.

```powershell
$env:CLAUDE_CONFIG_DIR = "$HOME\.claude-work"
claude
```

Margin scans home dotfolders containing `claude` or `codex` on first launch. To scan again, use **Settings → Accounts → Find accounts**. For a folder elsewhere, use **Add account** at the end of that list, then **Choose folder…**. To rename an account, use the pencil in its row. Apps opened from Finder or the Start menu may not see terminal environment variables.

Idle means the Claude token expired on disk. Margin shows the last reading and the command that gets a new one. Signed out? Margin shows the command to run. For a custom Codex account, run `codex login` with that `CODEX_HOME`. Claude usage needs the `user:profile` OAuth scope.

Provider usage endpoints are undocumented and may change. A displayed quota is the provider's reading, not a guarantee that the next request will be accepted.

## Verify a download

Compare checksums with `SHA256SUMS.txt`, then check the build attestation. Replace `<version>` with the version in the filename.

```sh
gh attestation verify "Margin_<version>_universal.dmg" --repo Abulkosim/margin
```

Both platforms: [docs/install.md](docs/install.md#verify-a-download).

## Privacy

Credentials and provider requests stay in Rust; the interface never receives tokens. Settings, last-known usage, and up to seven days of history are stored locally and can include account emails and folder paths.

Only **Make active**, **Undo**, and **Restore backup** change CLI sign-ins. **Make active** swaps sign-ins between folders. If the default folder has no sign-in, Margin moves the chosen sign-in there and signs out the source folder. The Codex desktop app shares the CLI's sign-in, so a Codex switch applies to it after you reopen it. Margin does not rotate CLI tokens, read browser cookies, or spend reset credits. No Margin account or hosted backend. Update checks contact GitHub Releases without sending credentials, identities, or usage.

Exact files, Keychain items, and hosts: [PRIVACY.md](PRIVACY.md). Vulnerabilities: [SECURITY.md](SECURITY.md).

## Develop

Run from source, preview with sample data, and run tests: [CONTRIBUTING.md](CONTRIBUTING.md).

## Contribute

[Report a bug](https://github.com/Abulkosim/margin/issues/new/choose) with the version, OS, display scaling, and steps. Redact account details; never attach tokens or credential files. Provider parsing changes need a fixture and a regression test.

The project stays focused on Claude and Codex. Inspired by [CodexBar](https://github.com/steipete/CodexBar). Independent, unaffiliated with Anthropic or OpenAI.

## License

[MIT](LICENSE). Bundles the [Inter](https://github.com/rsms/inter) typeface, © The Inter Project Authors, under the [SIL Open Font License 1.1](https://openfontlicense.org).
