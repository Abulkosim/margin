# Screenshots

Public images use explicit sample accounts. Capture from `?demo=1`; never publish a live account, email, configuration path, or credential.

## Regenerate

```sh
pnpm screenshots
```

`scripts/screenshots.mjs` starts its own preview server on port 1437 (`MARGIN_SHOTS_PORT` changes it), writes every image below and stops the server. The dev server refuses to start while another one runs for the same checkout; pass that server's address instead:

```sh
pnpm screenshots http://127.0.0.1:1420
```

Add `--out <folder>` to write the set somewhere else for review. The script needs Playwright's Chromium (`pnpm exec playwright install chromium`). Two runs on the same machine produce identical files.

Look at each image before committing it. The Pages workflow copies the two overview images into the site when it deploys.

## v0.13.0 captures (2027-01-01)

Playwright Chromium at 420×660 CSS pixels and 2× scale, the size of the macOS window. The app bundles Inter, so captures use the same font on every platform. The clock is fixed at Monday 4 January 2027, 2:20 PM UTC with a 12-hour `en-US` locale, so reset times and the history chart do not change between runs.

The page around the popover is transparent. The popover is drawn as in the native window: a hairline edge and no shadow, because the system draws the window shadow. The sample-data label stays visible.

| Image | State |
| --- | --- |
| `docs/images/overview-light.png`, `overview-dark.png` | `?demo=1` cards, lowest remaining first: Studio (18% session, run-out line, Sonnet chip and a reset grant), Personal (Active, three model chips), then the top of Work. The pin shows on every card. |
| `docs/images/compact-light.png`, `compact-dark.png` | `?demo=1&state=compact&layout=compact`: five accounts in one group, pinned first, the tighter limit in full ink, last-known and signed-out rows last. The popover fits its content and is centred in the frame. |
| `docs/images/history-light.png`, `history-dark.png` | History open on Personal, Session tab, with the card at the top of the list: a low stretch in amber, a new period, a shaded gap, and the legend. |
| `docs/images/settings-light.png` | Top of Settings, General tab: Appearance (Theme, Overview, Account order), Tray (Tray account, Tray shows, Tray style), and Refresh. Notifications, Startup, Updates and Support are below the fold. |
| `docs/images/settings-menu-light.png`, `settings-menu-dark.png` | Settings with the Tray account menu open and its selected option visible. |

All nine PNGs are 840×1320 pixels with a transparent background. Earlier screenshots remain available at their release tags.

Caption browser captures as browser previews with sample data. Native screenshots need their own platform label. Release image URLs should use the release tag, not `main`.

## README hero

`docs/images/hero-light.png` and `hero-dark.png` (2400×1520) are composites, not native screenshots: a plain menu bar drawn in HTML with the tray numbers (one per sample account in Accounts order: Personal 42, Work 68, Studio 18; template style from `src-tauri/src/core/numeral.rs`), the overview capture under it with the popover shadow from `src/design/tokens.css`, and a terminal showing `margin --line` for the sample Personal and Work accounts (format per the `cli.rs` tests). The menu bar clock matches the fixed capture time. A “Preview with sample data” label stays visible. No OS or vendor marks.

## Social preview

Both are browser previews with sample data (light theme), not recordings of the native menu bar.

| Image | Size | State |
| --- | --- | --- |
| `docs/images/social-preview.png` | 1280×640 | Wordmark, “Claude Code and Codex usage in your menu bar”, “macOS · Windows · Free · MIT”, and the light overview capture. Upload in repo Settings → Social preview. |
| `site/og.png` | 1280×640 | The same layout with “Multiple accounts · macOS and Windows · Open source”. |

## Tray icon

`docs/images/tray/` holds the native tray icon contact sheets, written by the ignored `write_previews` tests: `numbers-sheet.png` from `src-tauri/src/core/numeral.rs` (menu bar template on light and dark, then taskbar squares at 16, 20, 24 and 32 px) and `contact-sheet.png` from `src-tauri/src/core/ring.rs`. The capture script does not touch them.
