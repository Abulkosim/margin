# Privacy

Margin reads sign-in data that Claude Code and Codex already store on your computer. It uses that data to request usage from each provider, then shows the result. No Margin account or hosted backend is involved.

This page describes Margin's current release. It is derived from the source code; see the files linked in each section.

## Summary

- No telemetry, analytics, crash reporting, or ads.
- Margin contacts providers for usage, Claude profiles and Codex reset credits. It contacts GitHub Releases for update checks and downloads.
- Margin changes CLI sign-ins only when you choose **Make active**, **Undo**, or **Restore backup**.
- Rust handles tokens. The interface never receives them. Switch backups contain tokens.
- Margin stores settings, last-known usage, and usage history on your computer only.
- **Report a problem** opens a GitHub issue page in your browser after you review its contents. GitHub receives those details when the page opens, and they become public only if you submit it.

## What Margin reads

### Files and folders

| Provider | Read | Source |
| --- | --- | --- |
| Claude | `<config folder>/.credentials.json` | [`claude.rs`](src-tauri/src/core/providers/claude.rs) |
| Claude | For account switches, the `oauthAccount` entry in `~/.claude.json` (default) or `<config folder>/.claude.json`. A nonempty `<config folder>/.config.json` takes precedence. | [`switch.rs`](src-tauri/src/core/switch.rs) |
| Codex | `<config folder>/auth.json` | [`codex.rs`](src-tauri/src/core/providers/codex.rs) |
| Codex | `<config folder>/config.toml` for `chatgpt_base_url`. **Make active** also checks `cli_auth_credentials_store` and refuses to switch with `keyring` or `auto`. | [`codex.rs`](src-tauri/src/core/providers/codex.rs), [`switch.rs`](src-tauri/src/core/switch.rs) |

Configuration folders come from these places ([`accounts.rs`](src-tauri/src/core/accounts.rs)):

- `~/.claude` and `~/.codex`.
- The folders named by the `CLAUDE_CONFIG_DIR` and `CODEX_HOME` environment variables, when set.
- Hidden folders directly in your home folder whose name contains `claude` or `codex` (case-insensitive). Margin lists your home folder to find them. A folder is added only if it contains the provider's credential file or, for Claude on macOS, has a matching Keychain item.
- Folders you add in Settings.

On Windows, `~` is your user profile folder.

From Claude credentials, Margin uses the `claudeAiOauth` access token, its scopes, and plan hints. From Codex credentials, it uses the access token, the account ID, and the email and plan claims inside the tokens. **Make active** checks for refresh tokens and compares them to detect conflicting sign-ins. Margin never uses them to refresh access.

### macOS Keychain

On macOS only, Claude Code stores tokens in Keychain instead of `.credentials.json`. Margin lists Keychain item names with `/usr/bin/security dump-keychain`. This reads names and attributes only, never passwords. It then reads generic password items with `/usr/bin/security find-generic-password -s <service> -w`:

- `Claude Code-credentials`, for `~/.claude`. Read during discovery when no `~/.claude` account is found, and at refresh before `~/.claude/.credentials.json`, the same order Claude Code uses.
- `Claude Code-credentials-<suffix>`, for another Claude configuration folder Margin knows about. The suffix is the first 8 hex characters of the SHA-256 of the NFC-normalized folder path, as Claude Code computes it. Read at refresh before that folder's `.credentials.json`.

Claude items that match no known folder are ignored. **Restore backup** also reads Margin’s own `Margin backup` items. macOS may ask you to allow access.

## Network requests

All requests use HTTPS. Provider requests do not follow redirects and send a `Margin/<version>` user agent. Update requests use the Tauri updater’s name and version.

| Host | Request | When | Sent |
| --- | --- | --- | --- |
| `api.anthropic.com` | `GET /api/oauth/usage` (with `?cedar_ember=1`, retried once without it on 400 or 403) | Each refresh of a Claude account | Access token |
| `api.anthropic.com` | `GET /api/oauth/profile` | After a successful Claude usage request. A profile that names the account is reused for an hour, or until the token changes; while the request fails, it is retried on each refresh | Access token |
| `chatgpt.com` | `GET /backend-api/wham/usage` | Each refresh of a Codex account | Access token, ChatGPT account ID if available |
| `chatgpt.com` | `GET /backend-api/wham/rate-limit-reset-credits` | When usage shows a reset credit. Margin reuses the result for 15 minutes unless the token, account ID, URL or credit count changes. Nothing is redeemed. | Access token, ChatGPT account ID if available |
| `chatgpt_base_url` host | For `chatgpt.com`, `chat.openai.com` or a path containing a `backend-api` segment, Margin uses `/wham/usage` and can check reset credits. Otherwise it uses `/api/codex/usage` only. | Instead of `chatgpt.com`, when set | Access token, ChatGPT account ID if available |
| `github.com` | `GET /Abulkosim/margin/releases/latest/download/latest.json` | Once a day while **Check for updates daily** is on (default), and when you choose **Check for updates** | Nothing about you or your accounts |
| `github.com` | Download of the matching release asset | Only when you choose to install an update | Nothing about you or your accounts |

GitHub may redirect release files to its own download storage. Update requests send no CLI credentials, account identities, or usage readings.

Refreshes follow the polling interval in Settings, or a manual refresh. Usage history adds no requests. A Claude token that has expired is not sent anywhere: Margin rechecks the local credentials until the CLI replaces it.

The interface itself has no network access. Its content security policy allows connections only to Margin's local process ([`tauri.conf.json`](src-tauri/tauri.conf.json)).

The Windows installer may download Microsoft's WebView2 setup program if WebView2 is missing. That is part of installation, not the app.

## Report a problem

**Report a problem** in Settings shows the details below, then opens `github.com/Abulkosim/margin/issues/new` in your default browser only when you choose **Open GitHub issue**. Margin makes no request itself. The details are in the page address, so your browser and GitHub receive them when the page opens, and they become public only if you submit the issue. You can edit them first.

- Margin version.
- Operating system and version.
- Number of accounts per provider.
- Error kinds per provider, such as `network`. A kind Margin doesn't recognize is listed as `other`.

The report is built in Rust from these fields only ([`report.rs`](src-tauri/src/core/report.rs)). It never includes emails, account names, folder paths, tokens, error messages, or provider responses. The interface can't supply the address or its contents ([`support.rs`](src-tauri/src/support.rs)), and [`capabilities/main.json`](src-tauri/capabilities/main.json) gives it no permission to open URLs.

## What Margin writes

Margin stores its local data here:

| OS | Folder |
| --- | --- |
| macOS | `~/Library/Application Support/com.abulkosim.margin/` |
| Windows | `%APPDATA%\com.abulkosim.margin\` |

| File | Contents |
| --- | --- |
| `state.json` | Settings (including your answer to the Start at login prompt), account list (label, color, provider, folder path or Keychain source), account email, plan, and hashed account identifier, last-known usage and last error per account, notification thresholds already sent |
| `history/<account id>.json` | Usage readings for up to seven days, at most 10,240 per window and 80,000 per account, with the account's source, email, plan, and a hashed account identifier |
| `state.json.bak-<time>` | A copy of `state.json`, made before Margin resets a damaged settings file or drops entries it could not load. The newest five are kept. |

On macOS, settings and history files are created with owner-only permissions (`0600`). Files are replaced atomically. Removing an account deletes its history file. See [`store.rs`](src-tauri/src/core/store.rs) and [`history.rs`](src-tauri/src/core/history.rs).

Tokens are never written to these files.

`margin --json` and `margin --line` only read `state.json` and print to the terminal. They make no network requests and write nothing. See [`cli.rs`](src-tauri/src/cli.rs).

Other changes Margin makes, only when you turn them on or ask for them:

- **Make active** moves the chosen sign-in to the default folder (`~/.claude` or `~/.codex`) after you confirm. The source folder gets the previous default sign-in. If there was none, the source folder is signed out. Margin verifies the change locally. After a swap, **Undo** switches back.
  - For Claude, Margin updates the Keychain item or `.credentials.json` and the `oauthAccount` entry in the files listed above. It holds Claude Code's locks while writing.
  - For Codex, Margin updates `auth.json`. It refuses to switch while Codex or its desktop helper (`codex app-server`) is running. Reopen the Codex desktop app to use the new sign-in.
  - Before writing, Margin backs up both folders’ sign-ins, including tokens. It uses Keychain items named `Margin backup` on macOS and a plain file, `backups/<id>.json`, in its data folder on Windows. `switches.json` records folder paths, local account IDs, emails when available, and hashes. It contains no tokens.
  - **Restore backup** can write the old sign-ins back after a failed or interrupted switch. The offer expires after 30 minutes and requires unchanged sign-ins. The next switch removes backups and records older than seven days or beyond the last five switches, except those still eligible for restore. See [`switch.rs`](src-tauri/src/core/switch.rs).
- **Start at login:** registers Margin with the OS. On macOS this is a LaunchAgent in `~/Library/LaunchAgents`. On Windows this is a per-user startup entry.
- **Notifications:** shown through the OS notification system.
- **Updates:** replaces the installed app with the downloaded release.

## What Margin never does

- Write to, move, or delete CLI credential files or Keychain items, except during **Make active**, **Undo**, or **Restore backup**.
- Refresh or rotate CLI tokens.
- Read browser cookies or run the CLIs.
- Redeem or spend reset credits.
- Send telemetry, analytics, or crash reports.

## Tokens

Tokens are parsed in Rust into structures that cannot be serialized ([`claude.rs`](src-tauri/src/core/providers/claude.rs), [`codex.rs`](src-tauri/src/core/providers/codex.rs)). Margin reads them again for each refresh. Switch backups can still contain tokens after a refresh. The interface receives account details, usage snapshots, and errors through Margin's own commands. Its only Tauri permissions are listening for state events and opening the folder picker ([`capabilities/main.json`](src-tauri/capabilities/main.json)).

## Updates

Margin checks for updates once a day, starting two minutes after launch, unless you turn off **Check for updates daily** in Settings. You can also check at any time. A background check only reads the manifest; it never downloads or installs. Margin installs only after you confirm.

- The manifest URL is fixed to the latest GitHub release of `Abulkosim/margin`.
- Downloads must be HTTPS on `github.com`, from this repository's release for that exact version, with an expected file name ([`updates.rs`](src-tauri/src/updates.rs)).
- Each download must carry a valid minisign signature from the public key in [`tauri.conf.json`](src-tauri/tauri.conf.json). The signed version must match the offered version (`requireSignedVersion`). Otherwise nothing is installed.

## Installers

Installers are not signed by Apple or Microsoft yet. macOS builds are ad-hoc signed. See [Install](README.md#install) for first-launch steps.

Each release includes `SHA256SUMS.txt` with checksums for every installer and updater file. Releases after v0.3.0 also have GitHub build attestations; see [Verify a download](README.md#verify-a-download). Replace `<version>` with the version in the filename and compare the checksum.

```sh
shasum -a 256 "Margin_<version>_universal.dmg"
```

```powershell
Get-FileHash "Margin_<version>_x64-setup.exe" -Algorithm SHA256
```

## Removing your data

Quit Margin, delete the app, then delete the data folder listed above. Turn off Start at login first, or remove the LaunchAgent (`~/Library/LaunchAgents/Margin.plist`) or startup entry by hand. On macOS, also delete any Keychain items named `Margin backup` in Keychain Access; they exist only if you used **Make active** and hold copies of CLI tokens.

## Questions

Open an [issue](https://github.com/Abulkosim/margin/issues). For security problems, see [SECURITY.md](SECURITY.md).
