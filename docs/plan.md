# Margin — improvement plan

Written 2026-10-22 from a code audit, competitor/user-demand research, and distribution research. This file is the work queue for the autonomous loop. Update it as tasks finish: tick boxes, add findings, reorder when evidence changes.

## Where we stand

Updated 2026-11-22; the release line below on 2027-01-01.

- v0.12.1 shipped 2026-12-28 and is current ([CHANGELOG.md](../CHANGELOG.md)). v0.13.0, the rebuilt interface (Phase 8), is prepared and not tagged. Automated checks for each release are in [verification.md](verification.md).
- Nothing has run on a real Mac or Windows machine since v0.8.1. Owner checks: [native-checks.md](native-checks.md), tracked in [#45](https://github.com/Abulkosim/margin/issues/45) (open, last updated 2026-11-10).
- 4 stars. The three listings from 3.12 are still open.
- Space is crowded (CodexBar 22.7k★, ccusage 19k★, dozens of 0–3-point Show HNs). Anthropic/OpenAI now show single-account usage natively.
- Nothing official covers: **many accounts, Claude + Codex together, usage while the CLI is idle, Windows, OS alerts, history.** That is the wedge. Lead every pitch with it.

## Rules for the loop

- One task per iteration. Smallest shippable slice. Commit per task: Conventional Commits `type(scope): summary`, imperative, lowercase, with a body saying what and why. Email `abulkasimkattaev@gmail.com`. No AI attribution trailers.
- Each task has a **Verify** line. Not done until it passes. Record evidence in `docs/verification.md` (short).
- Always run before commit: `pnpm verify`, `pnpm test:scripts` and `pnpm test:e2e`.
- UI change → screenshot light + dark via existing Playwright preview; look at it; refresh `docs/images` if copy/visuals changed.
- Never write CLI credential files. Never redeem credits. Read-only.
- Copy: plain, short. "Usage remaining", not slogans.
- Release only at phase boundaries (marked ⛳). Follow `docs/releasing.md`. Changelog per version.
- Owner-only items are marked 👤 — leave them unchecked with a prepared draft; do not post on the owner's behalf.
- If a task turns out wrong or blocked, write why under it and move on; do not stall.

## Phase 1 — Make the headline feature true (v0.4.0) ⛳

- [x] **1.1 Per-config-dir Keychain accounts (mac).** Find how Claude Code derives the `-<hash>` suffix (inspect CLI bundle in `~/.cursor/extensions/anthropic.claude-code-*/` or npm package; likely a short sha256 of the config dir path). Read those items; allow adding a custom `CLAUDE_CONFIG_DIR` on mac that has no `.credentials.json`. Also enumerate existing suffixed items in discovery and show them as "Claude (Keychain · <hash>)" until a profile call gives the email.
  Verify: unit test for hash derivation against a known pair; on this Mac discovery shows >1 Claude account with distinct emails (manual run of the app, screenshot).
  Done 2026-10-22: suffix = sha256(CLAUDE_CONFIG_DIR string)[..8], confirmed from CLI 2.1.308. Suffixed items on this Mac are Claude Desktop Cowork session dirs, so discovery links items to known folders instead of enumerating. Manual 2-account check pending (needs `CLAUDE_CONFIG_DIR=~/.claude-work claude` sign-in) 👤.
- [x] **1.2 Local `expiresAt` check for Claude.** Skip the request when expired; show "Signed out since <time> · run `claude` in <dir>" with a copy button for the command. Keep last snapshot visible with age.
  Verify: fixture test; e2e state renders.
- [x] **1.3 Cache the Claude profile call** (per account, 1h or on token change). Halves requests, fewer 429s.
  Verify: wiremock test asserts one profile call across N polls.
- [x] **1.4 Re-poll on wake / network return.** macOS `NSWorkspaceDidWake`, Windows `WM_POWERBROADCAST`, plus a wall-clock drift check in the poller (if `now - last_tick > 2×interval`, refresh).
  Verify: unit test on drift logic; manual sleep/wake on Mac, tray updates within 10s. Done 2026-10-22 (NSWorkspaceDidWake + wall-clock drift; Windows drift only). Manual sleep/wake check pending 👤.
- [x] **1.5 Rate-limited / credentials-changed are not "attention" states** until data is actually older than 2× interval. Keep subtle "retrying" text.
  Verify: e2e for both states.
- [x] **1.6 Store recovery.** Per-account tolerant validation; "Back up and reset settings" button in the recovery state.
  Verify: unit test with one corrupt account keeps the others; e2e of recovery screen.
- [x] **1.7 Release v0.4.0** — changelog, screenshots, install on owner's Mac, update check passes.
  Done 2026-10-22: published, provenance + SBOM + updater checks in `docs/verification.md`. In-app update of the owner's Mac from v0.3.0 pending 👤 (Settings → Check for updates).

## Phase 2 — Be more useful than the official indicators (v0.5.0) ⛳

- [x] **2.1 Tray metric selection.** Default "most constrained of session + weekly" (exclude model-scoped, routines/cowork, and expired windows). Options: pinned account, lowest across all, specific window. Expose in Settings.
  Verify: unit tests on selection; tray shows expected account in demo mode.
  Done 2026-10-22: `trayMetric` core|all|session|weekly, core = five_hour/primary + seven_day/secondary, expired windows skipped; Settings → Tray shows. Settings screenshots to recapture at 2.11.
- [x] **2.2 Tray legibility.** Mac: thicker ring, filled-dot low state (≤20%). Windows: follow taskbar theme, stronger track, warn tier at 20%, critical at 5%. Optional "42%" text beside the icon.
  Verify: render icons at 16/22/32px light+dark into `docs/images/tray-*.png`; eyeball; contrast ≥ 3:1 measured in test.
  Done 2026-10-22: `core/ring.rs`, contact sheet in `docs/images/tray/`, min contrast 3.7:1 measured in test; Windows theme from registry; Mac-only "Show percentage next to icon". Windows compile only via CI; real taskbar check 👤.
- [x] **2.3 Pace line.** From history: "At this rate, runs out ~Thu 14:00 (reset Fri 09:00)" or "On pace". Hide when <3 readings or <30 min of data. Weekly and session.
  Verify: unit tests on regression math incl. gaps and resets; e2e renders both states.
  Done 2026-10-22: `src/lib/pace.ts` OLS over the latest segment (gap/reset/window boundaries), hidden <3 points or <30 min; history now loads once per card.
- [x] **2.4 Per-model windows first-class.** Fable/Opus/Sonnet weekly shown as compact chips on the card, not buried. Add fixture with `limits[]` `weekly_scoped` + `scope.model.display_name: "Fable"`. Clamp >100% instead of failing the snapshot.
  Verify: fixture test; e2e.
  Done 2026-10-22: `scope` core|model|other derived from window id, chips under Weekly, shared `percent()` caps >100 for both providers; fixture `claude-weekly-scoped.json`. Overview screenshots to recapture at 2.11.
- [x] **2.5 Limit-reset grants, read-only.** Parse count/type/expiry from Claude usage response (confirm shape from a live sanitized capture). Show "1 reset available · expires in 3d". Never redeem.
  Verify: fixture test; e2e; grep proves no POST to reset endpoints.
  Done 2026-10-22: Claude `cedar_ember.grants`, Codex inline `rate_limit_reset_credits` + GET `/wham/rate-limit-reset-credits` only when the inline count > 0; a test scans src-tauri for non-GET methods. Shapes from CodexBar, no live capture with a non-empty grant yet.
- [x] **2.6 Notifications v2.** One-time permission prompt; on by default; thresholds editable; "window reset" alert optional; click opens popover; tolerate ±60s reset jitter; alert when a period is first seen already past a threshold.
  Verify: unit tests on dedupe; manual Mac notification once.
  Done 2026-10-22: on by default (existing stores keep their value), threshold chips 50/80/90/95/100, reset alert opt-in (only after a usage alert in the period), ±60s jitter, first-seen alert once, click opens popover via `on_action`. Plugin 2.7.0 never prompts on desktop so "denied" cannot occur. Manual Mac notification check at 2.11 smoke 👤.
- [x] **2.7 Compact overview mode.** Settings toggle: one row per account (name · session % · weekly % · next reset), history/extra behind expand. Popover height adapts to content.
  Verify: e2e screenshots 1 and 5 accounts, light+dark.
  Done 2026-10-22: `overviewLayout` cards|compact, `AccountRow.vue`, popover now sizes to content via `fit_popover` (200–660px; cards 1 account 525, compact 318). Native resize smoke at 2.11.
- [x] **2.8 Absolute reset time shown** next to countdown ("Resets in 2h 14m · 4:30 PM"), always visible, dropped by container query below 250px. Pace line no longer repeats the reset time. Done 2026-10-22.
- [x] **2.9 Native folder picker** for Add account (tauri dialog plugin). Ignore list so removed accounts don't return on "Find accounts".
  Done 2026-10-22: tauri-plugin-dialog 2.8.1 (`dialog:allow-open` only, invoked via the global bridge, no npm package), `ignoredSources` in the store, "Show them" restores. Real native picker not clicked yet; check at 2.11 smoke.
- [x] **2.10 Background update check daily**, small dot on Settings, opt-out. Done 2026-10-22: first check 2 min after launch, then every 24h (`lastUpdateCheckAt` persisted, re-check after wake), quiet failures, `autoCheckUpdates` default on, gear dot + "Settings, update available".
- [x] **2.11 Release v0.5.0.** Published 2026-10-22 (tag `3cbb8dc`). In-app update of the owner's Mac from v0.3.0 pending 👤 (Settings → Check for updates); report back natively: compact mode, popover resize, notification. Patch v0.5.1 (popover opens straight on the accounts) published 2026-10-23 (tag `97fe546`).

## Phase 3 — Trust and distribution (parallel with Phase 2; no release needed)

- [x] **3.1 README rewrite.** Hero: one real Mac menu-bar screenshot + one Windows tray screenshot (owner VM 👤 for Windows; use existing preview until then). 3-bullet value statement, Install within first screen. "Why Margin" table vs CodexBar / Claude-Usage-Tracker / official indicators (macOS+Windows, multi-account, Claude+Codex, OAuth-only, idle updates, free/MIT). Badges: release, downloads, platforms. Move Develop/Preview to CONTRIBUTING.md. Done 2026-10-22: hero, badges, comparison table, 112 lines. Real menu-bar + Windows screenshots still 👤.
- [x] **3.2 Install docs for macOS 15/26.** Lead with Privacy & Security → Open Anyway (with screenshot); `xattr -d com.apple.quarantine /Applications/Margin.app` as fallback only. Windows: SmartScreen "More info → Run anyway"; note Smart App Control blocks unsigned apps entirely.
  Done 2026-10-22: `docs/install.md` + README Install; screenshots (Open Anyway, SmartScreen) still 👤, filenames listed in docs/install.md TODO.
- [x] **3.3 15s demo GIF** (tray → popover → countdown tick → history) from the real app, light theme. Also a 1280×640 social preview PNG; 👤 owner uploads it in repo settings. Done 2026-10-22 from the browser preview (no screen-recording permission here): a 2.1 MB 15 s GIF and `docs/images/social-preview.png`. 👤 upload the preview in repo Settings. The GIF was removed 2026-11-10 as stale (`4a13ec4`); a new recording from the real app is part of 7.4.
- [x] **3.4 Artifact attestations + SBOM** in the release job (`actions/attest-build-provenance`, `anchore/sbom-action`; perms `id-token: write`, `attestations: write`). README: `gh attestation verify <file> --repo Abulkosim/margin`.
  Verify: next release assets verify. Added 2026-10-22; first real check at the v0.4.0 tag build.
- [x] **3.5 PRIVACY.md + SECURITY.md.** Exact files/Keychain items read, exact hosts contacted (api.anthropic.com, chatgpt.com, github.com for updates), no telemetry, never writes. Private vulnerability reporting and Discussions enabled 2026-10-22. Keychain section to update after 1.1.
- [x] **3.6 CI hardening.** `cargo audit`/`cargo deny`, `pnpm audit`, OpenSSF Scorecard action + badge, CodeQL default 👤 (settings), wiremock tests for provider `fetch` (400 fallback, 401, 429, swap), poller tests.
  Done 2026-10-22: `security.yml` (cargo audit, cargo deny with `src-tauri/deny.toml`, pnpm audit high), `scorecard.yml` (publishes results; needs code scanning on 👤), wiremock fetch tests for both providers. Fixed 3 RustSEC advisories (webpki) and vue 3.5.43 (GHSA-g2v6-rqmx-r4w6). CodeQL runs from `codeql.yml` since #48 (v0.10.2).
- [x] **3.7 Own Homebrew tap** `Abulkosim/homebrew-tap` with cask `margin`, `auto_updates true`. Done 2026-11-22: the `homebrew` job in `ci.yml` pushes with a deploy key limited to the tap (`HOMEBREW_TAP_DEPLOY_KEY`), dispatched from a published release tag; first push was `margin 0.12.0`. Real `brew install` on a Mac not yet tried 👤.
- [ ] **3.8 winget manifest** `Abulkosim.Margin` via `wingetcreate`, then `winget-releaser` action (PAT + fork 👤). Submit Defender false-positive if flagged. Prepared 2026-10-22: `packaging/winget/Abulkosim.Margin/0.11.0/`, gated `winget` job (`vars.WINGET_ENABLED`). 👤 fork winget-pkgs, first submission by hand, classic PAT.
- [x] **3.9 Repo hygiene.** Discussions on, feature-request + account issue forms, `config.yml`, PR template, CONTRIBUTING.md, CODE_OF_CONDUCT.md. Done 2026-10-22.
- [x] **3.10 GitHub Pages one-pager** (`site/`), set as homepage. Needed later for SignPath. Done 2026-10-22: `site/index.html`, `og.png`, `pages.yml`. Pages is live and set as the homepage: https://abulkosim.github.io/margin/.
- [x] **3.11 Decide repo name** — renamed to `Abulkosim/margin` 2026-10-22; GitHub redirects the old slug. Updater manifest still uses the old slug until v0.4.0 is the oldest supported version.
- [ ] **3.12 Listings.** PRs: awesome-mac, open-source-mac-os-apps (drafts prepared by loop, submitted 👤). awesome-claude-code via web form 👤 on/after **2026-10-30**. Drafts ready 2026-10-22 in `docs/launch/listings.md` (awesome-mac AI Tools, open-source-mac-os-apps `applications.json`, awesome-claude-code form ≥2026-10-30). Submitted by the owner 2026-11-01/03: [awesome-mac#4188](https://github.com/jaywcjlove/awesome-mac/pull/4188), [open-source-mac-os-apps#1948](https://github.com/serhii-londar/open-source-mac-os-apps/pull/1948), [awesome-claude-code#3408](https://github.com/hesreallyhim/awesome-claude-code/issues/3408); all open on 2026-11-22.
- [ ] **3.13 Launch posts 👤** — drafts prepared by loop, posted by owner in own words, spaced over days: r/ClaudeAI (showcase flair), r/ClaudeCode, r/codex, r/macapps, r/windowsapps, X clip. Show HN last, after 3.1–3.4, owner-written. Drafts ready 2026-10-22 in `docs/launch/posts.md`; r/macapps main feed needs 100★ or 1 year → megathread PCP comment instead.
- [ ] **3.14 SignPath Foundation application 👤** once there are some stars/releases (free Windows Authenticode).

## Release v0.6.0 — comfort and efficiency (published 2026-10-25)

From a performance and usability audit on 2026-10-25: buffered settings/history writes, run-length history with a per-window cap, skipped identical tray renders, open-only refresh of stale readings, Codex reset-credit cache, stuck-refresh fix, urgency ordering, inline email and sign-in command, reset view on reopen, ⌘1/⌘2, remaining-based alerts and tooltip reset time, new-install defaults (tray follows lowest, compact for 3+ accounts). Evidence in `docs/verification.md`.

## Phase 4 — Depth (v0.7+)

- [x] **4.1 Burn-rate alerts** ("used 20% in the last hour"), quiet by default. Done in v0.7.0 as Fast usage alerts (10/20/30% within an hour, off by default).
- [x] **4.2 Credits / extra-usage balance** on the card (Claude extra_usage already parsed; Codex credits if present). Shipped v0.8.0 as 5.1.
- [ ] **4.3 "Make active"** account switch: confirm, back up, then swap the default folder's sign-in with the chosen folder's (move only when the default is empty), so each refresh-token family lives in one place. Implemented in `core/switch.rs`; shipped in v0.7.0; needs the owner's manual checks on a real Mac and Windows before ticking 👤 ([#45](https://github.com/Abulkosim/margin/issues/45)).
- [x] **4.4 Local CLI / JSON output** (`margin --json`) for statuslines and scripts. Done in v0.7.0: `--json` (schema 1) and `--line [--all]`, read-only, no network.
- [ ] **4.5 Linux build** (AppImage/deb, menu-only tray since Tauri emits no tray click on Linux) — only after a demand signal.
- [ ] **4.6 Cost history from `~/.claude/projects/**/*.jsonl`** — low priority; ccusage shows it is fragile.

## Phase 5 — Codex depth, statusline, digest (v0.8.0) ⛳

Owner asked for these on 2026-10-26. Research first, then build; use Codex CLI as a second reviewer where useful.

- [x] **5.1 Balances on the card.** Claude `extra_usage` (already parsed) and Codex `credits` / `spend_control` from the usage response: show "Extra usage $4.28 of $20" / "Credits $12.40 left" compactly, only when present. Promote Codex `additional_rate_limits` to chips like Claude's model chips. Verify: fixture tests for every shape incl. absent/zero; e2e renders; screenshot.
- [x] **5.2 Make active for the Codex desktop app.** Research where the app stores its sign-in and whether it shares `~/.codex/auth.json`; extend or refuse accordingly. Verify: design note + tests with fakes; no real switch in tests.
- [x] **5.3 Statusline.** `margin --line` shows both providers, session and weekly each, compact: e.g. `C 42%·2h18m 86%·2d │ X 95%·45m –`. Research Claude Code statusline width/ANSI; add `--format` flags only if needed. Verify: unit tests for layouts; tried in the owner's real statusline.
- [x] **5.4 Weekly digest notification.** One Monday-morning notification per week from recorded history: per account, weekly peak used and how many sessions hit a limit. Off by default; Settings → Notifications. Verify: pure digest computation tests on run-length history; scheduling tests (missed Monday fires on next launch, never twice).
- [x] **5.5 Release v0.8.0.** Published 2026-10-26; see `docs/verification.md`.

## Phase 6 — Never surprised by a limit

Owner goal 2026-11-02: "Margin never surprises me with a limit." Threshold alerts were reactive, and an account Margin cannot read sends no alerts at all.

- [x] **6.1 Run-out warnings**, on by default. One forecast model in Rust and the card pace line. Verify: mirrored unit tests; e2e settings. Done 2026-11-02.
- [x] **6.2 "Usage not updating" alert**, on by default, 30 minutes. Verify: unit tests on outage tracking. Done 2026-11-02.
- [ ] **6.3 Native check** 👤 ([#45](https://github.com/Abulkosim/margin/issues/45)): a run-out warning and a not-updating alert arrive on the owner's Mac (e.g. block `api.anthropic.com` for 30 min).
- Known gap: a Claude account used only on claude.ai, with an expired Claude Code token, reads as signed out with no notification (the card and tray show it). Alerting on every idle token expiry would be noise.

## Phase 7 — Make the claims true, prove them, then launch again

Written 2026-11-04 from independent Codex and Claude Opus reviews of v0.9.0; code claims checked against the source. Launch so far: 3 outside stars, 18 unique visitors, no issues. No new alert types until 7.2 passes.

Status 2026-11-22: 7.1–7.3 merged in #38–#40 and shipped in v0.10.0, which the owner chose to release before the native checks; v0.11.0 (2026-11-10) is current. No native check has been recorded in #45 yet, so 7.4 has not started. Automated checks pass (see `docs/verification.md`). The 👤 steps in `docs/native-checks.md` are tracked in [#45](https://github.com/Abulkosim/margin/issues/45). If macOS notifications don't arrive, the next step is replacing the notification backend.

- [x] **7.1 Truthful readings (S–M).** Shipped v0.10.0; native check pending #45. An idle Claude account whose token expired reads "Signed out" and stops alerting (`providers/claude.rs:94`, `src/lib/format.ts:174`, `poller.rs:391`), while the README says Margin updates while the CLI is idle. Show "Idle, last read 3h ago" on the card, row and CLI; keep "Signed out" for a real 401. After a reset has passed, show "Reset 14:00, not read since" with no percentage. Recheck expired accounts every 60 s. Qualify the README row. A malformed optional limit keeps the core windows and marks the reading incomplete (`providers/codex.rs:461`; check `providers/claude.rs:478`).
  Verify: fixture tests; e2e for each state; after an idle night no false "Signed out", and a reading returns within 60 s of running `claude` 👤.
- [x] **7.2 Alerts you can trust (S–M code, half a day 👤).** Shipped v0.10.0; native check pending #45. Delivery errors are dropped (`poller.rs:211`) and thresholds are marked sent before delivery (`notifications.rs:378`). Network errors never count as an outage (`outage.rs:16`), which misses a failure of only the usage host. Add "Send test notification" with a pointer to OS settings, show delivery failures, retry within a limit, and alert once when the usage host fails for 30 minutes while the connection works.
  Verify: tests with injected failures; dated pass/fail rows in `docs/verification.md` for a real alert, a real Make active with Undo and next-day sign-in, and a Windows install, in-app update, toast and DPI check 👤. Label Make active "beta" until they pass; turn it off on any platform that fails.
- [x] **7.3 Keep running, and report problems (S).** Shipped v0.10.0; native check pending #45. Start at login is off by default (`settings.rs:102`), so a reboot ends the alerts. Offer it on first run; on macOS warn when the app is outside Applications. Add "Report a problem": a prefilled issue with version, OS and error kinds, with a preview and no emails, paths or tokens. Record `latest.json` downloads weekly as a telemetry-free count of installs.
  Verify: e2e; secret-leak test on the report; a fresh install returns after a reboot 👤.
- [ ] **7.4 Launch again with proof (S, mostly 👤).** v0.11.0 is out; starts once the 7.1 and 7.2 native checks in #45 pass. 20-second recording of the real app at the top of the README and site; turn on the Homebrew tap (3.7); follow up on the open listings (3.12); space the posts (3.13). Follow five real users from install to day 7 and fix what repeats before adding features.
  Verify: five install outcomes and day-7 answers recorded; 150+ unique visitors, 50+ installer downloads and a first outside issue within 14 days. These targets are estimates.

## Phase 8 — One design system with Wick (v0.13.0) ⛳

Owner direction 2026-12: Margin and its sibling Wick share one design system, approved from mockups. Every screen was rebuilt on it; features and behaviour stayed. The specification is [design.md](design.md).

- [x] **8.1 Shared design system.** Tokens, base, controls, components, one icon set and the select, switch and tooltip parts, identical in both repositories. Neutral surfaces, colour only as a signal.
  Verify: `tests/unit/design.test.ts` fails when a shared file drifts from `src/design/CHECKSUM`. Done 2027-01-01.
- [x] **8.2 Popover shell and overview.** Provider filters are tabs with counts, the footer carries the status, the first read shows account-shaped placeholders and "Reading accounts", empty and unavailable states have one sentence and one action, toasts sit over the footer.
  Verify: `tests/e2e/popover.spec.ts`, `toast.spec.ts` and the walk. Done 2027-01-01.
- [x] **8.3 Account card.** One group per account: head row with plan and state badges and an always-visible pin, one aligned row per limit, model limits and reset grants as chips, History and details toggles in the foot. A limit past its reset shows a dashed track and a dash.
  Verify: `tests/e2e/account-card.spec.ts`. Done 2027-01-01.
- [x] **8.4 Compact table.** One group of rows under quiet column heads. Right arrow opens the focused row, Left arrow closes it.
  Verify: `tests/e2e/compact.spec.ts`. Done 2027-01-01.
- [x] **8.5 History chart.** Clock-time marks, amber at 20% or less, shaded gaps, dashed new-period marker, and a legend.
  Verify: `tests/e2e/history.spec.ts`, `tests/unit/history-ticks.test.ts`. Done 2027-01-01.
- [x] **8.6 Settings.** Sections of rows. Tray and Refresh are separate sections, alert levels are one multi-select row, the version sits in the Updates row, accounts are renamed in the row and Add account opens in place.
  Verify: `tests/e2e/controls.spec.ts`, `notifications.spec.ts`, `updater.spec.ts`, `make-active.spec.ts`. Done 2027-01-01.
- [x] **8.7 Site.** `site/index.html` rebuilt on the same tokens.
  Verify: `node scripts/check-docs.mjs`; the screenshot stage viewed with the new captures at 1280 px in light and dark. Done 2027-01-01.
- [x] **8.8 Screenshots, docs and changelog.** Every image in `docs/images` (except `tray/`) and `site/og.png` retaken by `scripts/screenshots.mjs`; README, install notes, native checks and `screenshots.md` match the rebuilt interface; `changelogs/v0.13.0.md` written.
  Verify: each image viewed; `node scripts/check-release.mjs v0.13.0` and `node scripts/check-docs.mjs` pass. Done 2027-01-01 on Linux, Chromium only; counts in [verification.md](verification.md).
- [x] **8.9 Release v0.13.0.** Merge, CI green on `main` (WebKit, macOS and Windows jobs), annotated tag, draft checks, checksums, the updater install test on a Mac, then publish on the owner's word 👤.
  Verify: [verification.md](verification.md) entry completed. The rebuilt interface has not run in the native window on a Mac or Windows; the checks in [native-checks.md](native-checks.md) are pending 👤 ([#45](https://github.com/Abulkosim/margin/issues/45)).

## Phase 9 — Read the tray without opening it (v0.14.0) ⛳

Owner direction 2027-01-01: the percentage should be readable straight from the tray, for Claude and Codex at once, as a number over a meter.

- [x] **9.1 Number renderer.** Percent left in Inter tabular figures over a thin meter, drawn in Rust from outlines generated by `scripts/tray-digits.py`. Template image for the menu bar, tier colours for the Windows taskbar, dimmed when stale, a dash with no reading.
  Verify: `cargo test core::numeral` (contrast at 16 to 32 px, every whole percent distinct, meter monotonic); `docs/images/tray/numbers-sheet@3x.png` viewed. Done 2027-01-01.
- [x] **9.2 One number per account.** **Tray account** gains **Every account** (the default, macOS only, up to four); **Tray style** chooses Number or Ring. Saved settings from before keep a pinned account and move "lowest" to every account.
  Verify: `cargo test core::tray core::settings`, `tests/e2e/controls.spec.ts`. Done 2027-01-01.
- [x] **9.3 Release v0.14.0.** Merge, CI green on `main`, annotated tag, draft checks, publish on the owner's word 👤.
  Verify: [verification.md](verification.md) entry completed. The icon has not been seen in a real menu bar or taskbar; check width, baseline and dark mode by hand 👤.
  Published 2027-01-01 22:26 UTC. The hand check of the icon is still open 👤.

## Explicitly not doing

- Official homebrew-cask (unsigned apps disabled Sept 2026), Scoop Extras (<100★), awesome-tauri (closed), Azure Trusted Signing ($, US/CA only), Apple notarization ($).
- Cookie import, CLI scraping, redeeming resets, more providers.
- In-app Claude sign-in or token refresh: Anthropic's terms don't permit third-party Claude.ai login, and refresh breaks the read-only promise.

## Open questions for owner

1. Windows VM available for real screenshots + winget test? (3.1, 3.8)
