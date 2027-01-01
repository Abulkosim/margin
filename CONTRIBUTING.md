# Contributing

Margin shows Claude Code and Codex usage in the menu bar or system tray. Questions go to [Discussions](https://github.com/Abulkosim/margin/discussions); bugs and requests go to [issues](https://github.com/Abulkosim/margin/issues/new/choose); vulnerabilities go to [SECURITY.md](SECURITY.md).

## Scope and rules

- Two providers only: Claude and Codex.
- Usage comes from the providers' OAuth usage APIs only. No browser cookies, no CLI scraping, no running the CLIs.
- Read-only by default. Write CLI credential files or Keychain items only for **Make active**, **Undo**, or **Restore backup** ([`switch.rs`](src-tauri/src/core/switch.rs)). Never refresh tokens. Never redeem or spend reset credits.
- If a request fails, show the last reading with its age. Never estimate a missing value.
- Tokens stay in Rust. The interface receives account details and snapshots only.
- No telemetry, analytics, or crash reporting. Network hosts are listed in [PRIVACY.md](PRIVACY.md#network-requests); adding one needs a strong reason and a PRIVACY.md update.
- Margin displays limits. Do not describe it as a way around them.

## Prerequisites

- Node.js 24 and pnpm 11.25.0 (pinned in `package.json`).
- Stable Rust via [rustup](https://rustup.rs), 1.90 or newer, with `clippy` and `rustfmt`.
- [Tauri's platform prerequisites](https://v2.tauri.app/start/prerequisites/). macOS: Xcode Command Line Tools. Windows: Microsoft C++ Build Tools (Desktop development with C++) and WebView2.
- Playwright browsers for e2e tests: `pnpm exec playwright install chromium webkit`.

## Run

```sh
pnpm install --frozen-lockfile
pnpm tauri dev
```

This reads your real CLI sign-ins. To work on the interface without credentials or network requests, use the browser preview:

```sh
pnpm dev
```

Open the printed URL with `?demo=1`. Sample accounts are labeled as such. The plain URL shows the desktop-app entry screen. Add `&theme=light` or `&theme=dark`, and `&state=` one of:

| State | Shows |
| --- | --- |
| `empty` | No accounts |
| `single` | One account |
| `claude-only` | Claude accounts only |
| `compact` | Compact overview with a pinned tray account and two extra accounts |
| `same-email` | Two accounts with the same email |
| `loading` | First refresh in progress |
| `stale` | Expired session with the last reading and its age |
| `error` | Expired session with no reading |
| `signed-out` | Signed-out account |
| `idle` | Expired token with a last reading, with no reading, and windows past their reset |
| `incomplete` | Reading with an unreadable optional limit |
| `retrying` | Rate limited and changed-account retries |
| `recovery` | Damaged settings file |
| `recovered` | An account skipped while loading settings |
| `hidden` | Removed accounts kept out of discovery |
| `notification-failed` | Last notification could not be sent (Settings) |
| `switch-restore` | A failed Make active with its Restore backup offer (Settings) |
| `update-available` | An update ready to install (Settings) |

Add `&layout=cards` or `&layout=compact` to set the overview, `&prompt=1` to show the Start at login prompt, and `&location=outside` to show the warning for a copy outside Applications.

States are defined in [`src/lib/demo.ts`](src/lib/demo.ts). Public screenshots follow [docs/screenshots.md](docs/screenshots.md); `pnpm screenshots` retakes them. The interface follows [docs/design.md](docs/design.md). The [design study](design/directions.html) shows the directions considered before the first release.

## Test

```sh
pnpm verify       # build, unit tests, cargo fmt --check, strict Clippy, cargo test
pnpm test:scripts # release, packaging, docs and workflow checks
pnpm test:e2e
```

`pnpm verify` builds first because the native checks need the frontend assets. `pnpm lint:rust` and `pnpm test:rust` run the Rust steps alone.

CI runs the same commands ([`ci.yml`](.github/workflows/ci.yml)). Browser tests cover the preview only; native behavior needs the [native checks](docs/native-checks.md). Provider tests use [synthetic and sanitized fixtures](src-tauri/fixtures/README.md) without network. A provider parsing change needs a fixture and a regression test. Property tests in `src-tauri/src/core/providers/properties.rs` run with `cargo test`. For longer fuzzing of the usage parsers, run `cargo +nightly fuzz run usage` in `src-tauri` after `pnpm build`; it needs [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) and is not run in CI.

Never commit real tokens, credential files, account IDs, unredacted emails, or raw provider responses.

## Layout

```
src-tauri/src/
  commands.rs          Tauri command surface
  runtime.rs           shared app state and saving
  cli.rs               margin --line and --json
  make_active.rs       Make active commands
  updates.rs           explicit update check and install
  support.rs           install location warning and Report a problem
  core/
    providers/         claude.rs, codex.rs: credentials, fetch, parsing
    accounts.rs        discovery and account list
    poller.rs          refresh schedule, backoff, stale handling
    store.rs           local state file
    settings.rs        settings defaults and validation
    switch.rs, switch/ Make active: the only writer of CLI sign-ins
    history.rs         local usage history
    fsutil.rs          size-capped reads and private atomic writes
    security.rs        macOS Keychain access through /usr/bin/security
    install.rs         Applications folder check
    autostart.rs       Start at login path repair
    report.rs          problem report allowlist
    notifications.rs   threshold notifications
    forecast.rs, burn.rs, outage.rs, digest.rs  run-out, fast usage, not updating, weekly digest
    delivery.rs        notification submission and retries
    tray.rs, ring.rs   tray menu and icon rendering
src-tauri/fixtures/    provider response fixtures
src/
  App.vue, components/ popover, settings, history
  design/              shared design system (docs/design.md)
  styles/              app styles, one file per view
  lib/                 state, formatting, demo data
tests/unit/, tests/e2e/
```

## Commits and pull requests

- [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`, imperative and lowercase, e.g. `feat(accounts): add a folder picker`. The body says what changed and why. An optional `Refs:` trailer is fine; no AI attribution lines.
- Keep pull requests focused. Fill in the template checklist.
- User-facing changes add a short bullet to the next `changelogs/vX.Y.Z.md`.
- UI changes include light and dark screenshots from the preview, with sample data.
- Copy is short and plain: name the action or the information. "Usage remaining", not slogans.

## Releases

The maintainer tags releases. See [docs/releasing.md](docs/releasing.md). Checks actually run for each release are recorded in [docs/verification.md](docs/verification.md).

## Conduct

See [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).
