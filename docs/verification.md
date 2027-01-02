# Verification

Status must describe checks actually run, not the presence of test code. Record the date, command, platform, and outcome when changing this file. One `## vX.Y.Z (YYYY-MM-DD)` section per release, newest first, dated as in [CHANGELOG.md](../CHANGELOG.md). Real-machine checks are in [native-checks.md](native-checks.md).

## v0.14.0 (2027-01-01)

Prepared 2027-01-01 on Linux (Ubuntu 24.04, Node 22.24, pnpm 11.25, cargo 1.100.1); the project asks for Node 24 or later, and CI runs that. **The new tray icon has not been seen in a real menu bar or taskbar.** Its size, baseline and width on macOS follow from the tray library scaling a 44 px tall image to 22 pt; that is read from the library's source, not observed.

`cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` passed. `cargo test --locked` passed (489 library tests and 7 integration tests, 2 ignored preview writers). The tray tests cover: contrast of the number and meter at 16, 20, 24 and 32 px on light and dark taskbars and at 44 px on both menu bars, a distinct image for every whole percent, a meter that only grows with the value, the image width for one to four accounts, the render cache, which accounts are shown for each **Tray account** choice, and the upgrade of saved settings.

`pnpm typecheck` passed. `pnpm test` passed (133 frontend tests). `pnpm test:scripts` passed (41 tests). `node scripts/check-release.mjs v0.14.0` and `node scripts/check-docs.mjs` passed.

`pnpm exec playwright test --project=chromium --trace off --workers=3` passed (368, Chromium only, 0 failures). WebKit is not installed on this machine; CI runs both.

`node scripts/screenshots.mjs` rewrote the images whose content changed: both heroes (the menu bar now shows 42, 68 and 18 for the three sample accounts), `settings-light.png` and both `settings-menu` images. Each was opened and checked. `docs/images/tray/numbers-sheet.png` and `numbers-sheet@3x.png` were written by the ignored `write_previews` test in `src-tauri/src/core/numeral.rs` and viewed.

CI on `main` at `817e91f` passed: [Verify and build](https://github.com/Abulkosim/margin/actions/runs/53193943226) (frontend with Chromium and WebKit, macOS formatting, Clippy, Rust tests and the universal build, Windows), Security, CodeQL and Scorecard. The first run on the pull request failed two menu tests in WebKit only, which assumed the Tray account list has no **Every account** option; they were fixed before the merge and the whole suite was rerun locally in Chromium with a macOS user agent (368 passed).

The [tag build](https://github.com/Abulkosim/margin/actions/runs/53205610808) for `v0.14.0` passed on its second attempt and created the draft. On the first attempt the macOS job was cancelled after 15 minutes because no hosted runner picked it up; it was rerun once and passed. The browser job ran 736 tests (368 each in Chromium and WebKit, 0 failures). The macOS job's "Verify the signed macOS archive installs through the updater" step passed.

Draft checked 2027-01-01 from Linux:

- Ten files: the DMG, `Margin.app.tar.gz`, the NSIS EXE, the MSI, three `.sig` files, `latest.json`, `SHA256SUMS.txt` and `margin-0.14.0.sbom.spdx.json`.
- `sha256sum -c SHA256SUMS.txt` passed for all eight listed files. `Margin_0.14.0_universal.dmg` is `be2b2ae7d1246323c4a96f0509867ca1fb782c430c5b5472a8ee4a221dfb39e7`; `Margin.app.tar.gz` is `2e6635f373913e12ea70d8a9c7e409719a40ea6fb8a412716ca43eec3e3c7db3`.
- `scripts/updater-signature.mjs` verified all three signatures against the public key in `tauri.conf.json` and version 0.14.0, and rejected the archive with one bit changed and with version 9.9.9.
- `latest.json` names 0.14.0, carries this changelog as its notes, and every URL points at the `v0.14.0` release.
- GitHub lists a build provenance attestation and an SPDX attestation for the DMG and the archive. `gh attestation verify` could not run: the machine's network does not reach the Sigstore trust root.

Published 2027-01-01 22:26 UTC by the owner from the GitHub release page and marked latest; the live `latest.json` serves 0.14.0. The Homebrew cask in `packaging/homebrew` is updated to 0.14.0.

Pending: the hand checks in [native-checks.md](native-checks.md) (12 and 14 cover the new icon) 👤.

## v0.13.0 (2027-01-01)

Prepared 2027-01-01 on Linux (Ubuntu 24.04, Node 22.24, pnpm 11.25); the project asks for Node 24 or later, and CI runs that. **Nothing here has run on a real Mac or Windows machine**, and the rebuilt interface has not been opened in the native window on either.

`pnpm typecheck` and `pnpm build` passed. `pnpm test` passed (133 frontend tests). `pnpm test:scripts` passed (41 tests, including `scripts/check-docs.mjs`). `node scripts/check-release.mjs v0.13.0` and `node scripts/check-docs.mjs` passed.

`MARGIN_E2E_PORT=1441 pnpm exec playwright test --project=chromium --trace off --workers=2` passed (364, Chromium only, 0 failures). WebKit is not installed on this machine, so the WebKit half of the browser tests did not run.

`node scripts/screenshots.mjs` wrote the thirteen public images (twelve in `docs/images`, plus `site/og.png`). Each was opened and checked. A second run after the version change produced identical files. See [screenshots.md](screenshots.md).

Not run here: `cargo fmt`, Clippy and the Rust tests. No Rust source changed in this release; the only change under `src-tauri` is the version in `Cargo.toml`, `Cargo.lock` and `tauri.conf.json`. The lockfile was edited by hand because the crates are not available offline, so `cargo metadata --locked` has not confirmed it. `pnpm audit`, `cargo audit` and `cargo deny` were not run.

CI on `main` at `57e2abe` passed: [Verify and build](https://github.com/Abulkosim/margin/actions/runs/53155195828) (frontend with Chromium and WebKit, macOS formatting, Clippy, Rust tests and the universal build, Windows x64) and [Security](https://github.com/Abulkosim/margin/actions/runs/53155195869) (`cargo audit`, `cargo deny`, `pnpm audit`), after `zbus` 5.19.3 and `zvariant` 5.15.3 cleared RUSTSEC-2026-0740, -0741 and -0752. That also confirmed the hand-edited `Cargo.lock`.

The [tag build](https://github.com/Abulkosim/margin/actions/runs/53173363100) for `v0.13.0` passed and created the draft. Its browser job ran 728 tests (364 each in Chromium and WebKit, 0 failures). Its macOS job ran `src-tauri/tests/updater_install.rs` on the signed `Margin.app.tar.gz` it had just built: the archive installed into a disposable app, and altered bytes and a mismatched signed version were rejected (1 passed).

Draft checked 2027-01-01 from Linux:

- Ten files: the DMG, `Margin.app.tar.gz`, the NSIS EXE, the MSI, three `.sig` files, `latest.json`, `SHA256SUMS.txt` and `margin-0.13.0.sbom.spdx.json`.
- `sha256sum -c SHA256SUMS.txt` passed for all eight listed files. `Margin_0.13.0_universal.dmg` is `dd8b74c8ef40a3dd56676a87c35ae935fffcb6469a823628f6cdaa581f954a0f`; `Margin.app.tar.gz` is `d8cdc77767d0968a21acf37f109a9a7913cd0c076d27bae65b4781f522dbdf21`.
- `scripts/updater-signature.mjs` verified all three signatures against the public key in `tauri.conf.json` and version 0.13.0, and rejected the archive with one bit changed and with version 9.9.9.
- `latest.json` names 0.13.0, carries this changelog as its notes, and every URL points at the `v0.13.0` release.
- GitHub lists a build provenance attestation and an SPDX attestation for the DMG and the archive. `gh attestation verify` could not run: the machine's network does not reach the Sigstore trust root.

Published 2027-01-01 19:08 UTC by the owner from the GitHub release page, marked latest. `packaging/homebrew/Casks/margin.rb` names 0.13.0 and the published DMG's checksum.

Still not run:

- `hdiutil verify` on the DMG, and opening the app. Both need a Mac.
- macOS and Windows checks in [native-checks.md](native-checks.md), owner, tracked in [#45](https://github.com/Abulkosim/margin/issues/45). Every screen changed in this release, so the whole list applies, not only the update check.

## v0.12.1 (2026-12-28)

Checked 2026-12-28 on macOS 26.7.3. `pnpm verify` passed (build, 128 frontend tests, Rust formatting, strict Clippy, 479 Rust library tests and 7 CLI tests). The preview writer and signed updater install test were ignored. `MARGIN_TEST_NATIVE_GEOMETRY=1 cargo test --manifest-path src-tauri/Cargo.toml --test native_geometry --locked` verified a hidden 420 × 660 point window at 2×.

`pnpm audit --prod --audit-level high`, `cargo audit` (three allowed warnings) and `cargo deny --locked check advisories licenses bans sources` passed. The existing Linux-only zbus exception remains.

`pnpm test:scripts` (41 tests) and `node scripts/check-release.mjs v0.12.1` passed.

`MARGIN_E2E_PORT=15133 pnpm test:e2e --workers=4` passed (690, Chromium and WebKit, 0 failures), run at 01:20 local time. An earlier run that night failed `narrow-idle` in both themes: at 280 px the line "Reset Sun 11:42 PM, not read since" was cut off when the reset fell on the previous day, which the walk only meets in the hour after local midnight. #103 lets the line wrap and adds a test with a fixed clock.

[Tag build](https://github.com/Abulkosim/margin/actions/runs/52258759443) passed on every job (frontend, macOS universal, Windows x64, draft). The draft had ten files: all eight checksums matched, `gh attestation verify` passed for provenance on six files and for the SBOM on the four installers, `hdiutil verify` passed on the DMG, and `latest.json` names 0.12.1 with five targets, every URL on the v0.12.1 tag.

The signed updater install test ran on macOS 26.7.3 against the downloaded draft (`MARGIN_UPDATE_ARTIFACT_DIR`, `MARGIN_REQUIRE_UNIVERSAL=1`, `cargo test --test updater_install --locked -- --ignored`): altered bytes and a wrong signed version were rejected, then 0.12.1 installed for x86_64 and arm64. `Margin.app.tar.gz` SHA-256 `ca0c3684f4745d372312ec2af8ee1d71b5f6848fad0a881c19b6410bd7d7fcd5`. DMG SHA-256 `1db0135fd608d8238a5693fdb9ecdc1d48b22f006227a745688b2c47ba0d1448`.

Published 2026-12-28 09:04 UTC and marked latest; `releases/latest/download/latest.json` serves 0.12.1. The Homebrew job was dispatched from the tag ([run 52262357292](https://github.com/Abulkosim/margin/actions/runs/52262357292)).

The tag was pushed before the `main` build of the same commit had run; #104 had passed every check on the identical tree. The [manual Mac and Windows checks](native-checks.md) are pending, and nobody opened the installed app.

## v0.12.0 (2026-11-22)

Sweep, PRs #74–#79 (plus Dependabot #69–#73). Checked 2026-11-22 on Linux on the combined code before #79 merged, then on #79 rebased onto `main`: `pnpm verify` (127 frontend unit tests, 477 Rust library tests and 7 CLI tests, 1 ignored, `cargo fmt --check`, strict Clippy; built with `CARGO_PROFILE_DEV_DEBUG=0` for disk space), `pnpm test:scripts` (41) and `pnpm test:e2e` (684, Chromium and WebKit, 0 failures). CI passed on each PR, including the macOS universal and Windows x64 jobs.

- **chrono to jiff (#74).** Golden files written by the chrono code pin date parsing, stored files, backup names, `margin --json`/`--line` and local clocks in New York, Tashkent and UTC; they are unchanged after the migration and run on Windows in CI. `cargo deny` passes.
- **Rust fixes (#75, #79).** Each confirmed with a test that failed first. Not fixed yet: history points dated after a clock that moved back are still deleted (`history.rs` `prune`); a Mac can list one Keychain sign-in twice after Claude Code writes `~/.claude/.credentials.json`; a failed restore of a failed switch offers the stale backup.
- **Interface (#76, #77, #79).** A walk of about 200 states per browser now runs in `pnpm test:e2e`. The WebKit test "a hundred long account names" failed in 6 of 8 runs on `main`; the cause was motionless pointer events moving a menu's highlight, now fixed.
- **Real app on Linux.** A debug build ran under Xvfb with the owner's real Claude and Codex sign-ins and throwaway settings: both accounts were found and read, a second read followed, and `margin --json`/`--line` matched. The popover did not render on the headless display.

**[v0.12.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.12.0).** Published 2026-11-22 20:55 UTC from `c4aa632`, after the [release build](https://github.com/Abulkosim/margin/actions/runs/45068044857) passed. Checked from Linux on the downloaded draft: all eight listed checksums matched; provenance verified for the four installers, `latest.json` and `SHA256SUMS.txt`; the SBOM attestation verified on the four installers; `latest.json` lists 0.12.0 for all five platforms with signatures; release notes matched `changelogs/v0.12.0.md`. The public latest endpoint serves 0.12.0. The [Homebrew job](https://github.com/Abulkosim/margin/actions/runs/45069158644) pushed `margin 0.12.0` to `Abulkosim/homebrew-tap`; its sha256 matches the DMG in `SHA256SUMS.txt`. As before, the macOS artifact check and updater install test were skipped.

**Nothing here has run on a real Mac or Windows machine.** Pending, owner: [#45](https://github.com/Abulkosim/margin/issues/45).

## v0.11.0 (2026-11-10)

Technical-debt sweep, PRs #55–#66 (plus Dependabot #59–#61). Checked 2026-11-10 on Linux at `9872571` (`main` after #66): `pnpm verify` (120 frontend unit tests, 446 Rust library tests and 7 CLI tests, with 1 ignored preview writer, `cargo fmt --check`, strict Clippy; built with `CARGO_PROFILE_DEV_DEBUG=0` for disk space), `pnpm test:scripts` (30) and `pnpm test:e2e` (314, Chromium and WebKit). CI passed on each PR, including the macOS universal and Windows x64 jobs.

- **Rust (#58, #63, #65).** The poller copies the app state only when it publishes. History matches emails case-insensitively, like alerts, and an unreadable stored timestamp marks a gap instead of aborting. Settings backups are pruned to the newest five. One `/usr/bin/security` runner, shared capped reads and private atomic writes (`core/fsutil.rs`), one session/weekly classification, and the fetch-result handler extracted into `apply_result` with 7 tests. The `image-png` Tauri feature was unused and is gone. Keychain paths compile on macOS in CI only; the native checks in #45 cover them.
- **Frontend (#64, #66).** Light focus ring raised from 2.3–3.1:1 to 3.6–4.7:1 against its backgrounds. Inter is bundled (latin variable woff2, +73 KB) and the app mounts after it loads, at most 1 s. Toast live regions stay mounted, and dismissal pauses on hover or focus. A closed card reloads history only when the loaded points no longer cover its forecast: at the 80k-point cap a reload was about 12 MB of JSON and ~150 ms of parsing per account per poll. Before/after `?demo=1` screenshots at 340/420/470 px in light and dark matched pixel for pixel, apart from clock digits and the Linux-preview platform fix.
- **CI and docs (#55–#57, #62).** Release scripts are tested (`pnpm test:scripts`). Native jobs build the frontend once; on tag builds `beforeBuildCommand` is skipped through `--config`, first exercised by this release's build. Public copy now says Make active writes CLI sign-ins.
- Skipped on purpose: disk writes off the state lock (saves must succeed before a change commits or rolls back), an error-kind enum (persisted and frontend contract), and module splits (no user value).

**[v0.11.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.11.0).** Published 2026-11-10 21:20 UTC from `7afc844`, after main CI and the [release build](https://github.com/Abulkosim/margin/actions/runs/42902246789) passed; the tag build skipped `beforeBuildCommand` as intended. Checked from Linux on the downloaded draft: all eight listed checksums matched; provenance verified for the four installers, `latest.json` and `SHA256SUMS.txt`; the SBOM attestation verified on the four installers; `latest.json` lists 0.11.0 for all five platforms with signatures; release notes matched `changelogs/v0.11.0.md`; `Margin.app.tar.gz` unpacks to `Margin.app` with its binary. The public latest endpoint serves 0.11.0. The Homebrew cask seed and winget manifests now point at v0.11.0, with hashes from its `SHA256SUMS.txt`. As before, the macOS artifact check and updater install test were skipped.

**Nothing here has run on a real Mac or Windows machine.** Pending, owner: [#45](https://github.com/Abulkosim/margin/issues/45).

## v0.10.2 (2026-11-10)

PRs #48–#51. Checked 2026-11-10 on Linux on the combined code, whose tree matches `main` after #51: `pnpm verify` (110 frontend unit tests, 425 Rust library tests and 7 CLI tests, with 1 ignored preview writer, `cargo fmt --check`, strict Clippy; built with `CARGO_PROFILE_DEV_DEBUG=0` because the disk was low) and `node --test scripts/*.test.mjs` (20). No frontend code changed, so `pnpm test:e2e` ran only in CI. CI passed on each PR, including the macOS universal and Windows x64 jobs.

- **#50 Start at login after a move.** `is_enabled()` in `tauri-plugin-autostart` 2.7.0 only checks that an entry exists (read from source), so a moved app kept a stale path. On launch Margin compares the registered program with its own path. On macOS it re-registers only from Applications; on Windows only when the registered program no longer exists. Unit tests cover the decision. The plist and registry reads compile in CI only, and no reboot test has been run.
- **#49 Alerts across restarts.** Queued alerts and digests are left out of the saved alert memory until shown, so a quit before delivery raises them again on the first reading after restart, if they still apply. A fixed Claude window standing in for a malformed scoped limit keeps that limit's id. Before the fix, six alternating readings raised the same Opus 80% alert three times; now it fires once. Remaining gap: if the save after a successful retry fails, a restart can repeat that alert.
- **#51 Parser properties.** 16 `proptest` properties, 256 cases each, add about 2 s. They found five bugs, each now fixed with a fixture and a regression test: reset-grant count overflow, reset times outside years 0000–9999, Codex window lengths above 2^53−1, unreadable core windows not marking the reading incomplete, and blank Codex limit names. Out-of-range values used to fail the interface's schema for the whole app state. `src-tauri/fuzz/` holds a cargo-fuzz target (`cargo +nightly fuzz run usage`). It has been checked to build but not run, and CI doesn't build it.
- **#48 CodeQL** scans workflows, TypeScript and Rust. Its first run found nothing.

**[v0.10.2 is published](https://github.com/Abulkosim/margin/releases/tag/v0.10.2).** Published 2026-11-10 17:20 UTC from `4811a08`, after main CI and the [release build](https://github.com/Abulkosim/margin/actions/runs/42862053835) passed. Checked from Linux on the downloaded draft: all eight listed checksums matched; provenance verified for the four installers, `latest.json` and `SHA256SUMS.txt`; the SBOM attestation verified on the four installers; release notes matched `changelogs/v0.10.2.md`. The public latest endpoint serves 0.10.2. As with v0.10.1, the macOS artifact check and updater install test were skipped.

**Nothing here has run on a real Mac or Windows machine.** Pending, owner: [#45](https://github.com/Abulkosim/margin/issues/45).

## v0.10.1 (2026-11-06)

Dependency updates. Checked 2026-11-06 on Linux with the updated lockfiles: `pnpm verify` (110 frontend unit tests, 387 Rust library tests and 7 CLI tests, with 1 ignored preview writer, `cargo fmt --check`, strict Clippy), `node --test scripts/*.test.mjs` (20), and `pnpm test:e2e` (306, Chromium and WebKit). Vite 8.3.6 came after that run, followed by `pnpm build` and the frontend unit tests; CI ran the browser tests on the final code. `pnpm audit` reports nothing. `cargo audit` and `cargo deny` pass in CI, with 5 allowed notices (proc-macro-error, glib, zvariant, zvariant_derive, zbus_names), all in Tauri's dependencies with no update Margin can take.

**[v0.10.1 is published](https://github.com/Abulkosim/margin/releases/tag/v0.10.1).** Published 2026-11-06 06:53 UTC from `614bf31`, after [main CI](https://github.com/Abulkosim/margin/commits/main) and the [release build](https://github.com/Abulkosim/margin/actions/runs/42176194273) passed. Checked from Linux on the downloaded draft: all eight listed checksums matched; provenance verified for the four installers, `latest.json` and `SHA256SUMS.txt`; the SBOM attestation verified on the four installers; release notes matched `changelogs/v0.10.1.md`. The public latest endpoint serves 0.10.1.

The owner asked for this release with the real-machine checks still to come, so it skipped the releasing guide's macOS artifact check and the macOS updater install test.

**Nothing here has run on a real Mac or Windows machine.** Pending, owner: every check in [native-checks.md](native-checks.md), tracked in [#45](https://github.com/Abulkosim/margin/issues/45).

Dependabot alerts were turned on 2026-11-07. One is open: glib 0.18 ([GHSA-wrw7-89jp-8q8g](https://github.com/advisories/GHSA-wrw7-89jp-8q8g), RUSTSEC-2024-0429). `cargo tree -i glib` finds it only for the Linux target, through Tauri's gtk 0.18, and not for the macOS or Windows targets Margin ships. Tauri has no compatible upgrade.

## v0.10.0 (2026-11-05)

PRs #38, #39, #40.

**[v0.10.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.10.0).** Published 2026-11-05 04:56 UTC from `eb00195`, after [main CI](https://github.com/Abulkosim/margin/commits/main) and the [release build](https://github.com/Abulkosim/margin/actions/runs/41969627325) passed. Checked from Linux on the downloaded draft: all eight listed checksums matched; provenance verified for the four installers, `latest.json` and `SHA256SUMS.txt`; the SBOM attestation verified on the DMG; release notes matched `changelogs/v0.10.0.md`. The public latest endpoint serves 0.10.0.

The owner chose to publish before the real-machine checks, so this skipped the releasing guide's macOS artifact check and the macOS updater install test. No install or in-app update of this release has been run. The release notes say it hasn't been checked by hand.

Checked 2026-11-04 on Linux on the combined stack at `650b636`: `pnpm verify` (110 frontend unit tests, 387 Rust library tests and 7 CLI tests, with 1 ignored preview writer, `cargo fmt --check`, strict Clippy), `node --test scripts/*.test.mjs` (20), and `pnpm test:e2e` (306, Chromium and WebKit). [Readings](https://github.com/Abulkosim/margin/actions/runs/41927918671), [alerts](https://github.com/Abulkosim/margin/actions/runs/41927925910) and [first run](https://github.com/Abulkosim/margin/actions/runs/41927932352) CI passed, including the macOS universal and Windows x64 jobs.

**Nothing here has run on a real Mac or Windows machine.** Pending, owner: every check in [native-checks.md](native-checks.md).

- `tauri-plugin-notification` 2.8.0 reports only preparation errors, and drops OS errors on a background thread (read from source). Only the test notification, checked by eye, proves delivery. On macOS it uses `NSUserNotificationCenter` through mac-notification-sys 0.6.15, because `preview-macos-un` is off; behavior on macOS 26 is unverified.
- Screens were read from `?demo=1` Playwright screenshots in light and dark. Public screenshots are unchanged: on 2026-11-05 new overview and compact captures matched the current images apart from clock times, and the new copy appears only in states and Settings sections they don't show.
- Accepted limits: retries are lost on quit; a malformed scoped limit with a valid fixed fallback can repeat one threshold alert; turning on Start at login and then moving the app leaves autostart on the old path until toggled.

## v0.9.0 (2026-11-02)

Run-out warnings and not-updating alerts. Checked 2026-11-02 on Linux (Rust 1.99.1, Node 24): `pnpm build`, 90 frontend unit tests, 14 release-script tests, 232 Chromium/WebKit browser cases, `cargo fmt --check`, strict Clippy, and 333 Rust tests passed. Notification delivery, the 30-minute not-updating alert, and the Windows build are not checked natively yet 👤.

- `core/forecast.rs` and `src/lib/pace.ts` share one model and mirrored test cases: average rate over the last fifth of the window (1 h session, ~34 h week), readings spanning a tenth of it, current period only, interpolated between readings except across a gap. A run-out within a sixtieth of the window before the reset counts as on pace.
- Run-out warning fires once per period when the run-out is within the look-back from the reading; a usage alert in the same poll carries the run-out time instead. Session, weekly and model windows; routines, cowork and extra windows are skipped.
- Not-updating alert: once per outage after 30 minutes of failures with a reading at least that old. Network failures and tokens expired on disk never count; waking from sleep restarts the clock.

## v0.8.2 (2026-11-02)

**[v0.8.2](https://github.com/Abulkosim/margin/releases/tag/v0.8.2), a draft since 2026-11-02, was published 2026-11-07 without being marked latest, at the owner's request,** so the rollback steps link to downloadable files. Checked first on the downloaded draft: all eight listed checksums matched; provenance verified for the four installers, `latest.json` and `SHA256SUMS.txt`; the SBOM attestation verified on the DMG; release notes matched `changelogs/v0.8.2.md`. Afterwards the latest release and the public `latest.json` were still 0.10.1.

## v0.8.1 (2026-10-27)

**[v0.8.1 is published](https://github.com/Abulkosim/margin/releases/tag/v0.8.1).** Published by the owner 2026-10-27 09:50 UTC; built, verified and installed the same day on macOS 26.6.2. Clock format follows the system, Make active names accounts by label and plan when emails match, the Add account hint gives the sign-in command, and dependencies moved to Tauri 2.12.5, tokio 1.54, base64 0.23, sha2 0.11, toml 1.x, windows-registry 0.100, Vite 8, Playwright 1.64 and @types/node 26. TypeScript stays on 5.9 until vue-tsc supports 7.

- `pnpm typecheck`, 89 frontend unit tests, 230 Chromium/WebKit browser cases, 313 Rust tests, formatting, strict Clippy, `cargo deny`, and 14 release-script tests passed on `056c3bb`. [Main CI](https://github.com/Abulkosim/margin/actions/runs/40480209578) and the [release build](https://github.com/Abulkosim/margin/actions/runs/40481908554) passed first time, including Windows x64, which is the only compile of the registry crate upgrade and the Windows clock-format reader.
- sha2 0.11 dropped hex formatting on digests, so nine call sites now share one `hex` helper; toml 1.x parses documents as `Table`, checked against the Codex `config.toml` tests.
- All eight listed checksums matched. The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and 0.8.1 installed for x86_64 and arm64. `latest.json` reports 0.8.1. Release notes match `changelogs/v0.8.1.md`.
- Installed on the owner's Mac over v0.8.0 from the verified archive (backup under `.cache/`); one instance, accounts refreshed, `margin --line` prints both providers.
- The public latest endpoint serves 0.8.1. Pending: a real 12-hour-clock check on a Mac set to 12-hour time.

## v0.8.0 (2026-10-26)

**[v0.8.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.8.0).** Published 2026-10-26 14:14 UTC; verified on 2026-10-26 on macOS 26.6.2. Adds the two-provider statusline, the weekly digest, Codex balances and chips, Codex desktop-app detection for Make active, and the duration-based Codex window mapping.

- `pnpm typecheck`, 88 frontend unit tests, 224 Chromium/WebKit browser cases, 309 Rust tests (302 library, 7 CLI), formatting, strict Clippy, `cargo deny`, and 14 release-script tests passed on `3c1a2a7`. [Main CI](https://github.com/Abulkosim/margin/actions/runs/40328216322) passed after one re-run of the frontend job, which hit the known apt mirror stall; the [release build](https://github.com/Abulkosim/margin/actions/runs/40335902433) passed first time, including Windows x64.
- Research first: the Codex usage response was fetched once read-only and saved redacted as `fixtures/codex-live-2026-10-26.json`; its `credits` and `spend_control` shapes were checked against the Codex CLI 0.164 source. The Codex desktop app (`ChatGPT.app`, bundle `com.openai.codex`) has no sign-in store of its own and reads `$CODEX_HOME/auth.json`, so the existing swap covers it; its `codex app-server` helper is detected and named in the refusal.
- Found during the work: the owner's Codex plan reports a single 7-day window as `primary_window`, which four places treated as the 5-hour session. Window ids are now chosen by `limit_window_seconds`; stored snapshots, history and alert keys from v0.7 are migrated on load. The owner's live state shows the Codex window as Weekly after the upgrade.
- Two independent reviews of the diff, one by Claude and one by the Codex CLI, found 17 issues and no ship-blockers; all were fixed with tests: duplicate window ids, soft-failing balance parsing, "not tracked" instead of a wrong account in the statusline, helper detection without bystander matches, digest coverage and reset accounting, persist-before-send, remaining-based digest copy, a six-day minimum between digests, width in terminal cells with a hard `COLUMNS` bound, and the v0.7 migration.
- `margin --line` against the owner's live state: `Claude Team 17%·14m     53%·3d21h  │ Codex –           82%·6d17h`; `--all` lists three accounts including one signed out. The statusline example in the README and the `CLAUDE_CONFIG_DIR` match were not exercised inside Claude Code's own statusline (owner).
- All eight listed checksums matched. The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and 0.8.0 installed for x86_64 and arm64. `latest.json` reports 0.8.0; the public latest endpoint serves it. Release notes match `changelogs/v0.8.0.md`.
- Installed on the owner's Mac over v0.7.0 from the verified archive (backup under `.cache/`). All accounts refreshed within 25 seconds; settings were kept and the new fields added with defaults.
- Pending, owner: the statusline inside Claude Code, a real weekly digest next Monday, a real Make active switch (see v0.7.0), Windows.

## v0.7.0 (2026-10-26)

**[v0.7.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.7.0).** Published 2026-10-26 04:38 UTC; verified on 2026-10-26 on macOS 26.6.2. Adds Make active, fast usage alerts, and `margin --json` / `--line`.

- `pnpm typecheck`, 79 frontend unit tests, 212 Chromium/WebKit browser cases, 255 Rust tests (251 library including 42 for the switch module, 4 CLI integration), formatting, strict Clippy, `cargo deny`, `pnpm audit`, and 14 release-script tests passed on `ebca3f1`. [Main CI](https://github.com/Abulkosim/margin/actions/runs/40268545191) and the [release build](https://github.com/Abulkosim/margin/actions/runs/40269334501) passed, including Windows x64, which is the only compile of the Windows switch and console code. The Security workflow had failed since v0.6.0 on GHSA-mrhx-c7xc-m3w5 (zod below 4.6.6); zod is now 4.6.7.
- **Make active** follows a written design based on Claude Code 2.1.310's refresh code, claude-swap, and Codex's `refresh_token_reused` handling: copying a sign-in leaves two live copies of one rotating refresh token, so Margin swaps instead. Tests use fake stores and temporary folders only: plan table, failure injection at every write with rollback, Claude Code lock folders (held lock aborts with nothing written), `.claude.json` splicing that keeps other keys, journal recovery, guarded restore, history relocation, no secrets in IPC, and a source scan that fails if any other module writes files. An independent review found no ship-blockers; ten fixes followed, including refusing while Codex runs, clearing every copy on a move, and expiring restore offers after 30 minutes. **No real switch was performed on this Mac.**
- **Fast usage alerts** are covered by unit tests for dense and run-length history, gaps, resets, cooldown, and suppression next to threshold alerts. No real notification was triggered.
- **Command line:** against the owner's live data, `margin --line` printed one account line and `--json` returned schema 1 with `appRunning: true` and both accounts `ok`, without starting a second app instance. The output contains no tokens or credential paths. Windows console attachment is compile-checked only.
- All eight listed checksums matched. The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and 0.7.0 installed for x86_64 and arm64. `latest.json` reports 0.7.0; the public latest endpoint serves it. Release notes match `changelogs/v0.7.0.md`.
- Installed on the owner's Mac over v0.6.0 from the verified archive (backup under `.cache/`). Both accounts refreshed within 15 seconds; settings were kept and the fast-alert fields added with defaults.
- Pending, owner: a real Make active switch and Undo on the Mac (no Keychain prompt, four `Margin backup` items, `/status` in both folders), both folders still signed in the next day, the same for Codex, Windows switching with the CLIs closed and open, the Windows command line, and a real fast usage alert.

## v0.6.0 (2026-10-25)

**[v0.6.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.6.0).** Published 2026-10-25 03:07 UTC; verified on 2026-10-25 on macOS 26.6.2. Comfort and efficiency release from a performance and usability audit of v0.5.1.

- Audit of the running v0.5.1 (2 accounts, 45 h uptime): 0.3% idle CPU, 38–58 MB. History and settings were written one JSON token per `write()` (142 ms per save on a 214 KB file, under the runtime lock); 78% of stored history points repeated the previous one.
- `pnpm typecheck`, 73 frontend unit tests, 186 Chromium/WebKit browser cases, 181 Rust tests, formatting, strict Clippy, and 14 release-script tests passed on `6f1b506`. `node scripts/check-release.mjs v0.6.0` passed. [Main CI](https://github.com/Abulkosim/margin/actions/runs/40155985114) and the [release build](https://github.com/Abulkosim/margin/actions/runs/40156455871) passed, including Windows x64.
- New tests cover buffered writes, run-length history (dense and compacted series give the same pace and hourly change), per-window caps, release of accounts whose source changed mid-fetch, skipped identical ring renders, refresh-on-open of readings older than 30 s, the 15-minute Codex reset-credit cache, remaining-based alert copy with the actual remaining value, the local reset clock, new-install defaults, urgency ordering, reset on reopen, ⌘1/⌘2, ↑/↓, and the attention button.
- An independent review of the diff found no ship-blockers. Fixed before tagging: tray mode after removing the pinned account, alert titles overstating what is left after a jump, a stale clock in the reopen sort, and Settings resetting after the folder picker. Not fixed: history compaction before pruning when the system clock moves back, `resetsAt` jitter adding history points, and a 24-hour clock in tooltips and notifications.
- All eight listed checksums matched. The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and 0.6.0 installed for x86_64 and arm64. `latest.json` reports 0.6.0 with `Abulkosim/usagebar` URLs; the public latest endpoint serves it. Release notes match `changelogs/v0.6.0.md`.
- Installed on the owner's Mac by replacing v0.5.1 with the verified archive (backup kept under `.cache/`). Both accounts refreshed within 20 seconds of launch; existing settings were kept and `accountOrder` was added. The real Codex history compacted from 1414 points (214 KB) to 408 points (62 KB) on first load.
- Pending: Windows checks of `visibilityState` for the paused clock and skipped history loads, the native popover reset after a minute, and notification wording on a real threshold.

## v0.5.1 (2026-10-23)

**[v0.5.1 is published](https://github.com/Abulkosim/margin/releases/tag/v0.5.1).** Published 2026-10-23 04:53 UTC; verified on 2026-10-22/23 on macOS 26.6.2. A layout patch: the popover opens straight on the accounts, the title block is gone, and provider filters sit in the header and only appear when both Claude and Codex accounts exist.

- `pnpm typecheck`, 60 frontend unit tests, 164 Chromium/WebKit browser cases, 164 Rust tests, formatting, and strict Clippy passed locally and in [main CI](https://github.com/Abulkosim/margin/actions/runs/39816861155) on `97fe546`. The [release build](https://github.com/Abulkosim/margin/actions/runs/39818075986) passed for the tag, including Windows x64.
- New browser tests assert the first account card starts under 72 CSS pixels from the top (it was about 206) and that the provider filters are absent with a single provider. The header shrinks and scrolls its filters on narrow Linux WebKit fonts, which had overflowed 360 px in CI; the expand re-measure test now polls instead of asserting once.
- All eight listed checksums matched. The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and 0.5.1 installed for x86_64 and arm64. `latest.json` reports 0.5.1 and still points at the `Abulkosim/usagebar` slug; the public latest endpoint serves it.
- Attestations were not re-verified from this network (see v0.5.0). Native checks remain pending: in-app update of the owner's Mac, the compact header on a real menu bar, notifications, and Windows.

## v0.5.0 (2026-10-22)

**[v0.5.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.5.0).** Published 2026-10-22 16:19 UTC; verified on 2026-10-22 on macOS 26.6.2. Adds tray metric selection, a more legible tray ring, pace lines, model-limit chips, read-only reset grants, notifications on by default, absolute reset times, a native folder picker with an ignore list, daily update checks, and a compact overview with a popover that fits its content.

- `pnpm typecheck`, 60 frontend unit tests, 160 Chromium/WebKit browser cases, 164 Rust tests, formatting, strict Clippy, and 14 release-script tests passed locally on `d34bf86`. `node scripts/check-release.mjs v0.5.0` passed. The tag `v0.5.0` points at `3cbb8dc`, which adds only a longer frontend job timeout.
- Tray ring contrast is measured in a Rust test at 16/22/32 px on light and dark backgrounds; the minimum is 3.7:1 and the template image varies only in alpha. A contact sheet is in `docs/images/tray/`.
- Pace, reset-grant, window-scope, compact-summary, and reset-clock formatting have unit tests. Provider fetch paths are covered with wiremock for 400/403 retry without `cedar_ember`, 401, 429 with `retry-after`, 5xx, and the Codex reset-credits request, which is only made when the usage response reports a nonzero count. A test scans `src-tauri/src` and fails on any non-GET HTTP call.
- A local optimized build read both accounts within 5 seconds of launch, and the background update check contacted GitHub about two minutes after launch and recorded `lastUpdateCheckAt`. The installed app and its data were restored afterwards. Popover resizing, compact mode, chips, notifications, and the folder picker were checked in browser tests only; the native tray UI cannot be driven from this session.
- [Main CI](https://github.com/Abulkosim/margin/actions/runs/39782117895) passed for `d34bf86` and the [release build](https://github.com/Abulkosim/margin/actions/runs/39801428623) passed for the tag, including Windows x64, which compiles the registry theme read, dialog plugin, notification click handler, and popover placement for the first time. The first two tag builds were cancelled when the Ubuntu runner's apt mirror stalled for 20 minutes during Playwright's dependency install; the frontend job timeout is now 45 minutes.
- All eight listed checksums matched. The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and 0.5.0 installed for x86_64 and arm64. `latest.json` still points at the `Abulkosim/usagebar` slug so v0.3.0 clients can update; GitHub redirects it.
- The attestations API reports two attestations (provenance and SBOM) for the DMG, Mac archive, installer, and MSI, and one for `latest.json` and `SHA256SUMS.txt`. Full `gh attestation verify` runs timed out on the verifying network on 2026-10-22; re-run them from another network before relying on them.
- Pending: in-app update of the owner's installed v0.3.0, a manual notification and sleep/wake check on the Mac, the real folder picker, Windows tray tiers and toast clicks, interactive Windows installation, and privileged macOS installation.

## v0.4.0 (2026-10-22)

**[v0.4.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.4.0).** Verified on 2026-10-22 on macOS 26.6.2. Adds Keychain-backed Claude accounts on macOS, a signed-out state, refresh after wake, calmer retry handling, settings recovery, and release provenance. The repository moved from `Abulkosim/usagebar` to `Abulkosim/margin` during this release.

- `pnpm typecheck`, 36 frontend unit tests, 88 Chromium/WebKit browser cases, 115 Rust tests, formatting, and strict Clippy passed locally on `5eda609`.
- Keychain suffix derivation (`sha256(CLAUDE_CONFIG_DIR)[..8]`) was confirmed against Claude Code CLI 2.1.308 and covered by unit tests. Discovery links Keychain items only to known config folders; the four suffixed items on this Mac belong to Claude Desktop session folders and were correctly ignored. A manual two-account sign-in check (`CLAUDE_CONFIG_DIR=~/.claude-work claude`) is still pending.
- Tests cover expired tokens, 401 → signed out, hourly profile caching, wall-clock drift after sleep, transient errors keeping fresh readings live, per-account tolerant settings loading, timestamped backups, and the reset command. The macOS wake notification path is implemented but its manual sleep/wake check is still pending.
- An optimized local Mac build read the Codex file and the Claude Keychain item, fetched both accounts within 8 seconds, and reported no errors.
- [Main CI](https://github.com/Abulkosim/margin/actions/runs/39760737594) and [release CI](https://github.com/Abulkosim/margin/actions/runs/39762408473) passed for `5eda609`, including frontend/browser checks on Ubuntu 24.04, strict Rust checks, macOS universal packaging, and Windows x64 packaging. The frontend job is pinned to `ubuntu-24.04` because Playwright 1.60 does not support Ubuntu 26.04.
- All eight listed checksums matched. `gh attestation verify --repo Abulkosim/margin` passed for the DMG, the Mac updater archive, the Windows installer, the MSI, `latest.json`, and `SHA256SUMS.txt`. The SPDX SBOM attestation passed for the DMG and installer. This is the first release with provenance and SBOM.
- `latest.json` deliberately points download URLs at the old `Abulkosim/usagebar` slug, which GitHub redirects; v0.3.0 clients only trust that prefix. v0.4.0 trusts both slugs and is covered by a unit test. Switch the manifest to `Abulkosim/margin` once v0.4.0 is the oldest supported version.
- The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, and valid installation passed for x86_64 and arm64. GitHub release notes and updater notes match `changelogs/v0.4.0.md`; the public latest endpoint serves the checked manifest.
- Pending: in-app update of the owner's installed v0.3.0 through **Check for updates** (manual, requires the tray UI), interactive Windows installation, and privileged macOS installation.

## v0.3.0 (2026-10-17)

**[v0.3.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.3.0).** Verified on 2026-10-17 on macOS 26.6.2. Adds local usage history and includes the readability patch below.

- `pnpm build`, 32 frontend unit tests, 80 Chromium/WebKit browser cases, 93 Rust tests, strict Clippy, formatting, and 14 release-script tests passed. The final compact chart was rechecked in all 12 history browser cases; its section fits within 350 CSS pixels at the standard width.
- History persistence tests cover atomic replacement, owner-only permissions, seven-day and 10,000-reading bounds, damaged files, write failures, restarts, missing windows, partial sampling, out-of-order readings, unknown identities, account removal, and workspace changes. Existing v1 settings remain readable; history uses separate files.
- Independent review found and fixed false gaps from independently sampled windows and history loss during temporary profile failures. Stable account/workspace identifiers are hashed for local history matching; tokens are never stored in history. Unknown identity pauses recording without replacing previous history.
- Chart tests cover honest period/gap boundaries, observed percentage-point changes, keyboard inspection, empty/error/loading states, validated IPC, and late responses. Light/dark previews were inspected at 1×/2× and 360 × 480. Seven public sample screenshots were refreshed and visually inspected.
- An optimized, ad-hoc-signed local Mac build launched successfully. Both existing accounts recorded live readings in separate owner-only files. The native interface progressed from its first-reading state to a chart, and keyboard inspection selected an earlier reading. Restart preserved the readings and marked the next point as resumed recording. Light/dark native checks passed; the original light preference was restored.
- [Main CI](https://github.com/Abulkosim/margin/actions/runs/39057547907) and [signed release CI](https://github.com/Abulkosim/margin/actions/runs/39058156374) passed for `9eff289`, including frontend/browser checks, strict Rust checks, macOS universal packaging, and Windows x64 packaging.
- All eight listed checksums and all nine uploaded asset digests matched. Three updater signatures, their signed versions, and all five manifest targets passed. GitHub release notes and updater notes match `changelogs/v0.3.0.md`; the public latest endpoint serves the checked manifest.
- The exact universal Mac archive passed the real updater test: altered bytes and mismatched signed versions were rejected, while valid installation passed version, both architectures, and strict ad-hoc signature checks. The DMG passed integrity verification and contains the identical app. Windows installer formats and the MSI x64 template were checked.
- The downloaded release launched with saved history intact. Native scrolling exposed the complete compact chart and legend. The installed v0.2.2 app then found and installed v0.3.0 through **Install and restart**. Both accounts, the pinned account, theme, polling intervals, disabled notification/autostart preferences, and recorded history were preserved. Settings reports version 0.3.0 and “Up to date.” The installed executable and plist match the verified release; strict signature validation passed.
- Interactive Windows installation/updating and privileged macOS installation remain unverified. The Windows results above cover automated checks and installer packaging, not native UI testing.

### Readability patch (included in v0.3.0)

Prepared on 2026-10-17 on macOS without a separate release or tag. The initial patch retained version 0.2.2; it is included in v0.3.0.

- Text now starts at 13px, main labels use 14px, and quota values use 21px. Reset times sit below their labels. Secondary text has stronger contrast in both themes; selects keep the default “Lowest remaining” value readable.
- `pnpm build` passed, including type checking. All 68 existing Chromium/WebKit cases passed after the final CSS changes. `git diff --check` passed.
- Light/dark overview, Settings, account lists, and open menus were visually inspected in WebKit at 420 × 660 CSS pixels, at both 1× and 2× scale. Five public sample screenshots were refreshed. Checked normal text/background token pairs meet 4.5:1 contrast; this is not a full accessibility audit.
- `pnpm tauri build --bundles app --ci --config '{"bundle":{"createUpdaterArtifacts":false}}' -- --locked` produced an optimized, ad-hoc-signed local Mac app. Automatic approval review initially blocked launch pending action-time confirmation. The owner subsequently authorized building, testing, and releasing v0.3.0; native light/dark inspection then passed with the history feature included.
- This initial patch changed only styles and screenshot documentation. The v0.3.0 work above adds usage history; native window geometry and updater behavior remain unchanged.

## v0.2.2 (2026-10-16)

**[v0.2.2 is published](https://github.com/Abulkosim/margin/releases/tag/v0.2.2).** Verified on 2026-10-16.

This release simplifies interface copy and adds per-version changelogs based on Git tags and published release dates. GitHub release notes and updater notes now use the same Markdown file. The native sizing fix is unchanged.

- Production frontend build, 26 frontend unit tests, 68 Chromium/WebKit browser cases, 75 Rust tests, and 14 release-script tests passed locally.
- All four historical release dates and changelog links were checked against repository history. The new changelog is included in release preflight checks.
- Five public WebKit screenshots were refreshed at 420 × 660 CSS pixels and 2× scale. Light/dark overviews and Settings menus were visually checked; all retain the sample-data label. The browser entry and empty state were also inspected.
- [Main CI](https://github.com/Abulkosim/margin/actions/runs/38865976350) and [release CI](https://github.com/Abulkosim/margin/actions/runs/38866794042) passed, including strict Clippy and both native installer builds.
- All eight listed checksums and all nine remote asset digests matched. All three updater signatures, signed versions, and five manifest targets passed. The GitHub release body and manifest notes match `changelogs/v0.2.2.md`.
- The exact signed universal Mac archive passed the real updater smoke test: altered files and mismatched versions were rejected, and valid installation passed version, both architectures, and strict ad-hoc signature checks. The DMG passed integrity checks and contains the same app.
- The downloaded release launched with “Usage remaining” and the shorter Settings copy, without clipping. The installed v0.2.1 app then found and installed v0.2.2 through **Install and restart**. Accounts, the pinned account, theme, polling intervals, and disabled notification/autostart preferences were preserved. Settings shows version 0.2.2 and a new check reports “Up to date.” The installed executable and plist match the verified release; strict signature validation passed.
- The four older GitHub release descriptions were replaced with their concise historical changelogs. Their published installers, manifests, signatures, and tags were not changed. Interactive Windows updating and privileged macOS installation remain unverified.

## v0.2.1 (2026-10-16)

**[v0.2.1 is published](https://github.com/Abulkosim/margin/releases/tag/v0.2.1).** Verified on 2026-10-16.

The owner reported clipping only on the external monitor; reopening restored the correct size. The previous macOS path sized in physical pixels using the target monitor scale, while Tao converted that size using the window’s current scale before an asynchronous move. A 1× destination with a 2× source could therefore produce a 210 × 330 point window. Its monitor lookup also mixed physical tray coordinates with a logical-point API.

The patch obtains the tray status item’s actual screen, calculates in Cocoa points, and applies the complete content frame synchronously on the main thread. Windows retains its existing placement logic.

- 75 Rust unit tests passed, including Cocoa geometry for displays to either side/above the main screen, arrow alignment, and small work areas. Formatting and strict Clippy passed.
- The opt-in native test used one hidden disposable AppKit window on this Mac’s real 2× built-in and 1× external screens. It reproduced 210 × 330 points under the old conversion, then verified 420 × 660 points and the expected backing scale on each screen. No visible window or display preference was changed.
- The native debug build rendered the full overview and Settings at 420 × 660, with the tray arrow and no outer scrollbars. The optimized production build also rendered without clipping at 840 × 1320 physical pixels on Retina. The owner’s reported first-open interaction still needs confirmation after installation.
- The installed v0.2.0 app’s explicit update check successfully reported “You’re up to date” against the published manifest.
- [Main CI](https://github.com/Abulkosim/margin/actions/runs/38863357727) passed: frontend/browser checks, Rust checks, macOS universal packaging, and Windows x64 packaging. [Signed release CI](https://github.com/Abulkosim/margin/actions/runs/38864063245) also passed. All nine uploaded asset digests matched local files; all eight listed checksums, three updater signatures, signed versions, and manifest targets passed. The DMG passed integrity verification and matched the updater-installed app.
- The exact universal signed archive passed the real updater installation smoke test, including tamper/version rejection, both architectures, and strict ad-hoc signature validation. It launched without clipping.
- The owner’s installed v0.2.0 app found v0.2.1 through Settings, installed it with **Install and restart**, and relaunched with both accounts and the pinned account preserved. The installed version is 0.2.1; its executable and plist match the verified universal release, and strict codesign verification passed. The previous installation is backed up locally. This verifies the user-level macOS UI update flow; Windows and privileged macOS updating remain unverified.

Run the optional real-display check in a macOS desktop session:

```sh
MARGIN_TEST_NATIVE_GEOMETRY=1 cargo test --manifest-path src-tauri/Cargo.toml --test native_geometry --locked
```

It uses AppKit on the process main thread, never orders the test window on screen, and does not access Margin accounts or settings. Normal CI skips this desktop-only check.

## v0.2.0 (2026-10-16)

**[v0.2.0 is published](https://github.com/Abulkosim/margin/releases/tag/v0.2.0).** Verified on 2026-10-16. This release adds explicit update checks and signed installation through GitHub Releases, and removes the clipped CSS shadow around native windows. The native OS shadow remains.

| Check | Result |
| --- | --- |
| Release preflight and build | Matching package, Cargo, and Tauri versions; production frontend build passed. Public updater key, HTTPS endpoint, and signed-version enforcement configured. |
| Automated checks | 26 frontend unit tests, 68 Chromium/WebKit cases, 73 Rust tests, 14 release-script tests, Rust formatting, and strict Clippy passed locally and in CI. Browser tests include both themes, native-frame transparency, updater progress/errors, retry, stale IPC, duplicate clicks, and navigation during a download. |
| Cross-platform CI | [Main run 38859821037](https://github.com/Abulkosim/margin/actions/runs/38859821037) and [tag run 38860790512](https://github.com/Abulkosim/margin/actions/runs/38860790512) passed for release commit `e27c77e`. The tag build produced signed updater artifacts and a complete manifest. |
| Signature and version checks | All three downloaded updater artifacts independently passed signature and signed-version verification. Release-script tests include a real Tauri CLI signature and rejection of altered bytes, wrong keys, mismatched versions, and unexpected files. |
| Real macOS updater installation | The ignored `updater_install` integration test passed against the exact downloaded universal release archive with `MARGIN_REQUIRE_UNIVERSAL=1`. It used the real plugin and public key through a loopback fixture. Corrupt downloads/installations and inflated manifest versions were rejected while preserving the old test app. Valid installation replaced only a disposable app; the resulting bundle reported 0.2.0, contained `arm64` and `x86_64`, and passed strict ad-hoc signature verification. This exercises the plugin installation path, not the UI's install button or privileged installation. |
| macOS release app | The DMG passed integrity verification. Every app file and symlink matched the updater-installed bundle. The verified universal app was installed in the owner's user Applications folder with the old app backed up. It launched with both existing accounts, the pinned account, and settings preserved; Settings displayed version 0.2.0 and the corrected window edge. The earlier native debug test verified both light/dark edges and recoverable updater errors before the manifest was published. Notifications and autostart remained off. |
| Release assets and endpoint | All eight listed SHA-256 checksums matched; all nine uploaded asset digests, including the checksum file, matched local files. The manifest includes both Mac architectures and separate Windows NSIS/MSI targets. Anonymous installer/checksum downloads returned HTTP 200; the public latest updater manifest returned version 0.2.0. Release/manifest notes were finalized before publication without changing signed binaries. |
| Windows | x64 compile, Rust checks, NSIS/MSI packaging, checksums, updater signatures, and the MSI x64 template passed. The owner reported successful interactive testing of v0.1.1. Interactive v0.2.0 Windows self-updating remains unverified. |
| Signing setup | The owner explicitly approved the dedicated updater key, owner-only local backup, and encrypted repository Actions secret. Only trusted release-tag builds receive it. No paid service or OS publisher certificate was configured. |

v0.1.1 and earlier require one manual upgrade. Subsequent releases use Settings → General → Updates; checks/downloads are explicit, and installation requires the Install and restart action. Publisher signing/notarization, privileged macOS installation, and interactive Windows self-updating remain separate checks.

## v0.1.1 (2026-10-16)

**v0.1.1 is published.** This update replaces platform-rendered controls with Reka UI selects, tooltips, switches, tabs, and account-removal confirmation. It keeps Margin's existing visual direction and provider behavior. The v0.1.0 results below are historical evidence, not verification of this update.

| v0.1.1 check | Status | Evidence or remaining work |
| --- | --- | --- |
| Version consistency | Passed locally | `node scripts/check-release.mjs v0.1.1` passed. Package, Cargo manifest, Cargo lock entry, and Tauri versions all match `0.1.1`; Reka UI remains pinned to `2.11.0`. |
| Frontend build and unit tests | Passed locally and in CI | `pnpm build` and all 17 Node unit tests passed. |
| Browser interaction and appearance | Passed locally and in CI | All 48 Playwright cases passed: 24 Chromium and 24 WebKit. Covers select keyboard/typeahead navigation, complete visibility of long-list options, tooltip dismissal, switches, tabs, confirmation focus, failed saves/removals, and both themes. Failure scenarios use a mocked desktop bridge. |
| Rust regression checks | Passed locally and in CI | All 70 Rust unit tests, formatting, and strict Clippy with `-D warnings` passed. |
| Windows owner testing | Passed, owner-reported | On 2026-10-16 the owner reported checking the Windows app and finding everything okay. Exact OS build and per-scenario results were not supplied. A subsequent macOS screenshot identified the dark perimeter addressed in v0.2.0. |
| Native macOS controls | Passed in debug and release apps | Light/dark menus were visually inspected. Keyboard selection changed refresh from 1 to 2 minutes, saved, and restored trigger focus; the original interval was restored. Escape closed the select while keeping Settings open. The removal dialog focused Keep account; Escape preserved the account and Settings, then restored trigger focus. Light appearance was restored. The downloaded universal release app was installed and launched with both existing accounts and the pinned account preserved. Its version read 0.1.1; custom menus, keyboard saves, focus return, and Escape behavior passed again. The original one-minute refresh interval was restored. Native notifications and autostart remained off and were not tested. |
| macOS universal and Windows x64 CI | Passed | [Main run 38847806220](https://github.com/Abulkosim/margin/actions/runs/38847806220) and [tag run 38848296438](https://github.com/Abulkosim/margin/actions/runs/38848296438) passed for the original release commit `ba4a557`. Both native jobs passed Rust checks and produced installers; the tag run prepared the release draft. |
| Screenshots | Verified locally | Five 840×1320 browser previews were generated and visually inspected: light/dark overview, light settings, and light/dark open settings menus. All show sample data; see [screenshot notes](screenshots.md). |
| Release artifacts and publication | Published | [v0.1.1](https://github.com/Abulkosim/margin/releases/tag/v0.1.1) includes a universal DMG, x64 EXE/MSI, and checksums. All SHA-256 values match. The DMG passed integrity checks, strict ad-hoc signature verification, version validation, and Intel/Apple Silicon architecture checks; it matches the installed tag artifact byte-for-byte. Windows installer formats and the MSI x64 template were verified. |

## v0.1.0 (2026-10-16)

Verification on 2026-10-16. Local frontend/Rust checks, live provider requests, and packaged macOS smoke tests passed. [CI run 38840596545](https://github.com/Abulkosim/margin/actions/runs/38840596545) passed all frontend, macOS universal, and Windows x64 jobs for release commit `a03e880`. The [v0.1.0 tag run](https://github.com/Abulkosim/margin/actions/runs/38841132411) passed all jobs and prepared the release assets.

| Area | Status | Evidence or remaining work |
| --- | --- | --- |
| Dependency installation and locks | Passed locally | Normal dependency resolution and a subsequent frozen offline installation with pnpm 11.25.0 passed. Tauri CLI 2.12.3 is an exact development dependency. Both pnpm and Cargo lockfiles are present. |
| Frontend typecheck and production build | Passed locally and in CI | `pnpm build`, including `vue-tsc --noEmit`, passed locally on macOS and in CI. |
| Frontend unit tests | Passed locally and in CI | `pnpm test`: 17 passed, 0 failed. Includes IPC failures, out-of-order responses, subscription races, stale readings, countdowns, and settings validation. |
| Browser interaction | Passed locally and in CI | All 26 Playwright tests passed locally and in CI across Chromium and WebKit, using sample accounts and a mocked desktop bridge. Placement checks cover screen-edge arrows, stale responses, and Windows framing. |
| Browser screenshots | Verified locally | WebKit captures at 840×1320 pixels: dark and light overview plus light settings. All three were visually inspected and contain sample accounts only; see `docs/images/`. |
| Rust core and provider unit tests | Passed locally and in CI | All 70 Rust unit tests passed locally and on both native CI runners, including 35 provider tests and tray geometry at 100/125/150/200% scaling. Synthetic fixtures cover edge cases; sanitized live-schema fixtures preserve verified response structure with account-specific values replaced. Native checks passed on macOS and Windows runners. |
| Rust formatting and Clippy | Passed locally and in CI | Rust 1.99.1 locally: formatting check and strict `cargo clippy --all-targets --locked -- -D warnings` passed. Both native CI jobs passed the same checks. |
| Claude live usage and profile | Passed locally | Read-only OAuth usage and profile requests returned HTTP 200. The usage query with `cedar_ember=1` was accepted; session, weekly, and scoped windows were verified. |
| Codex live usage | Passed locally | Read-only OAuth usage request returned HTTP 200. A weekly primary window with no secondary window was verified and rendered without inventing a session window. |
| macOS packaged app | Initial smoke passed locally | On macOS 26.6.2, the packaged app launched and displayed live Claude and Codex usage, including scoped windows. The final universal release artifact was installed in the user Applications folder, launched, quit, and restarted. Dark appearance persisted across restart, then the original light preference was restored. The bundle passed strict signature verification. The final debug bundle also handled a live Claude rate limit while refreshing Codex. This Mac reported a hidden tray rectangle with zero height; such anchors now fall back to a centered panel without an arrow. Visible tray anchoring and the broader native checks below remain pending. |
| macOS universal build and DMG | Passed in CI | Apple Silicon/Intel app and DMG built. The downloaded DMG passed integrity verification; its app passed strict ad-hoc signature verification and contained both `arm64` and `x86_64` executable slices. |
| Windows compile and installers | Passed in CI | Windows x64 Rust checks and NSIS/MSI packaging passed. Downloaded EXE and MSI file formats were verified; interactive installation remains pending. |
| Windows native UI and DPI | Planned | Owner will test in a VM after the first CI-built release. |
| App icon files | Passed locally | PNG, ICNS, and ICO files decoded with Pillow. Native tray appearance remains unverified. |
| Release helper scripts | Passed locally | Node syntax checks and isolated fixtures: version/lock rejection, required installer formats, duplicate rejection, allowlisted copying, and SHA-256 verification. |
| Workflow YAML and action pins | Verified locally and in CI | Workflow, Dependabot, and issue form parse. All seven action pins were checked against official upstream refs; annotated tags were resolved to their commit SHAs. Native assets build before Rust checks. All three build/test jobs executed successfully. |
| Release preflight | Passed locally | `node scripts/check-release.mjs v0.1.0` confirms matching application versions and both dependency lockfiles. |
| Release automation | Passed | The annotated `v0.1.0` tag triggered all checks and produced a draft with a universal DMG, x64 EXE/MSI, and `SHA256SUMS.txt`. All downloaded checksums match; the Mac release asset matches the installed tag artifact byte-for-byte. |

Live probes did not log or save tokens, raw identities, or personal usage values. Public screenshots use explicit sample accounts. The main and tag CI runs passed. Release downloads passed SHA-256 verification, DMG integrity, strict ad-hoc signature, universal architecture, and Windows installer-format checks. Interactive Windows and DPI checks are planned separately in the owner's VM.

## Native checks

Real-machine checks live in [native-checks.md](native-checks.md); results for the current release are tracked in [#45](https://github.com/Abulkosim/margin/issues/45). Use downloaded release artifacts and dedicated test accounts. Never replace a working CLI credential file just to test Margin, and confirm CLI credential files are unchanged after normal use. Treat account emails, configuration paths, screenshots, and snapshots as private even though they contain no tokens. Share only sanitized fixtures.

## Boundary checks

- Browser preview always identifies sample data and never presents it as current usage.
- IPC output contains snapshots and account metadata, never access or refresh tokens.
- Missing or invalid provider windows do not become 0% used or 100% remaining.
- A failed request retains the prior successful timestamp and value.
- Out-of-order IPC responses cannot replace newer state.
- Damaged settings stay untouched; the app shows a recovery message and blocks writes.
- HTTP 429 follows provider backoff; manual refresh cannot create a tight retry loop.
- Claude retries without `cedar_ember` only after HTTP 400 or 403.
- Codex retries partial credential writes without writing to its source file.
- Provider requests do not follow a credential-bearing redirect to another host.
- No workflow or application path redeems credits or automatically activates an account.

## Repository

Commit identities were corrected on 2026-10-16. Every existing commit kept its original file tree, message, and date. Release tags now point to `862b8fd` for v0.1.0 (previously `a03e880`) and `7e16644` for v0.1.1 (previously `ba4a557`); published installers and checksums are unchanged. The linked CI runs retain the original commit IDs.

Target: `Abulkosim/margin`. Commit identity: `abulkosim <abulkasimkattaev@gmail.com>`.

Release commit `e13f59d` is pushed to `main` and tagged `v0.2.2`. Main and tag CI passed. [Margin v0.2.2](https://github.com/Abulkosim/margin/releases/tag/v0.2.2) is published as the latest release with installers, updater signatures, the changelog-backed update manifest, and checksums. The installed app was upgraded through its own UI. v0.2.1 remains available for rollback.
