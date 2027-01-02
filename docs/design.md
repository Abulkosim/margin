# Design system

Margin, Wick and Weir share one design system. The files below are identical in all three repositories, and `tests/unit/design.test.ts` fails when they drift from `src/design/CHECKSUM`.

| File | Holds |
| --- | --- |
| `src/design/tokens.css` | Colour, type, spacing, radius, size and motion tokens, light and dark. |
| `src/design/fonts.css` | The bundled Inter face. |
| `src/design/base.css` | Reset, root type, focus ring, selection, reduced motion. |
| `src/design/controls.css` | Buttons, inputs, select and menu, switch, segmented control, tabs, kbd, badge, dot, meter, tooltip. |
| `src/design/components.css` | Popover surface, header, footer, sections, groups, rows, banner, toast, empty state. |
| `src/components/AppIcon.vue` | Every icon, 24px grid, 1.6 stroke. |
| `src/components/ui/*` | Select, switch and tooltip on Reka UI. |

To change the system: make the same edit in all three repositories, run `node scripts/design-checksum.mjs --write` in each, and confirm all three record the same checksum. App-specific styling lives in `src/styles/` and never redefines a token or a shared class.

## Principles

1. **Neutral first.** Surfaces, text and controls are graphite. Nothing is tinted for decoration.
2. **Colour is a signal.** Green (`--accent`) means on, active or healthy. Amber (`--warning`) means attention. Red (`--danger`) means failed or exhausted. `--flame` is Wick's candle and time left. If a colour carries no state, remove it.
3. **Numbers lead.** Every number is tabular. The value the user came for is the heaviest thing in its row.
4. **Rows, not cards.** Content sits in groups: a `--card` surface with a hairline ring and hairline dividers between rows. Groups never nest.
5. **One primary action per view.** It uses `.button-primary` (ink). Everything else is secondary or a text button.
6. **Quiet until needed.** Hover, focus and pressed states are visible but small. Nothing moves unless a value changed.
7. **Keyboard complete.** Every action is reachable by keyboard, focus is always visible, and shortcuts are shown with `.kbd` where they exist.

## Colour

Use tokens only. No hex values, no `rgba()` and no new colours in app styles; `color-mix()` between tokens is allowed.

| Token | Use |
| --- | --- |
| `--surface`, `--surface-translucent` | Popover background. |
| `--card` | Groups, inputs, secondary buttons. |
| `--raised` | Menus and anything floating above the popover. |
| `--hover`, `--pressed` | Hover and pressed fills, selected tabs, icon tiles. |
| `--track` | Meter and switch tracks, skeletons. |
| `--line`, `--line-strong` | Hairline dividers and rings; control outlines. |
| `--ink`, `--secondary`, `--tertiary` | Primary text, supporting text, meta text. All three pass 4.5:1 on `--surface` and `--card`. |
| `--accent`, `--accent-ink`, `--accent-soft` | On, active, healthy. `--accent-ink` for text on `--accent-soft`. |
| `--warning`, `--warning-fill`, `--warning-soft` | Attention. `--warning` for text, `--warning-fill` for bars and dots. |
| `--danger`, `--danger-fill`, `--danger-soft` | Failure. Same split. |
| `--flame` | Wick's flame and session time. |
| `--button`, `--button-hover`, `--button-ink` | Primary button. |
| `--inverse`, `--inverse-ink` | Tooltips and toasts. |
| `--focus` | Focus ring. |
| `--shadow`, `--shadow-raised`, `--shadow-control` | Popover, menus, controls. |

Dark and light are both first-class. Theme is set with `data-theme` on the root element.

## Type

Inter Variable, 13px base, line height 1.45, tracking `--tracking-normal`. Numbers are tabular everywhere.

| Token | Size | Use |
| --- | --- | --- |
| `--text-xs` | 11px | Badges, kbd, column heads. |
| `--text-sm` | 12px | Hints, meta, section labels, footer. |
| `--text-md` | 13px | Body, controls, row titles. |
| `--text-lg` | 15px | View titles, key values. Use `--tracking-tight`. |
| `--text-xl` | 20px | A single hero value. |
| `--text-2xl` | 28px | Landing page, empty-state numerals and Weir's measured speed. |

Weights: `--weight-regular` for body and hints, `--weight-medium` for labels and controls, `--weight-semibold` for titles and the key value. No other weights, no italics, no uppercase labels. Commands, paths and process names use `--font-mono`.

## Space, size, shape

- Spacing steps are 4, 8, 12, 16, 20, 24 (`--space-1` to `--space-6`). The popover gutter is `--gutter` (12px).
- Controls are `--control` (28px) tall; `--control-sm` (24px) inside dense rows; `--control-lg` (32px) for a lone primary action. Pointer targets are never smaller than 24px.
- Rows are at least `--row` (36px). Two-line rows grow with their content.
- Radii: `--radius-xs` 4 (badges, menu items), `--radius-sm` 6 (controls), `--radius-md` 8 (menus, banners, segmented tracks), `--radius-lg` 10 (groups), `--radius-xl` 12 (popover; 8 on Windows).

## Motion

`--fast` (120ms) for hover and press, `--normal` (180ms) for switches and view changes, `--slow` (280ms) for meters easing to a value. Use `--ease` or `--ease-out`. Nothing bounces, nothing loops except the `.dot-pulse` that marks work in progress. Refresh is a pulse, not a spinner. `prefers-reduced-motion` turns all of it off in `base.css`.

## Building blocks

```html
<div class="popover">
  <header class="popover-header">… <span class="spacer"></span> <button class="icon-button">…</button></header>
  <div class="popover-body">
    <section class="section">
      <div class="section-head"><h2 class="section-label">Appearance</h2><button class="text-button">Add</button></div>
      <div class="group">
        <div class="row">
          <span class="row-icon">…</span>
          <div class="row-copy"><div class="row-title">Launch at login</div><div class="row-hint">One plain sentence.</div></div>
          <AppSwitch />
        </div>
      </div>
    </section>
  </div>
  <footer class="popover-footer"><span class="status"><span class="dot dot-accent"></span>Updated just now</span><span class="spacer"></span>…</footer>
</div>
```

| Class | Notes |
| --- | --- |
| `.button`, `.button-primary`, `.button-danger`, `.button-small`, `.button-large` | Secondary by default. One primary per view. |
| `.text-button` | Low-emphasis action in a section head, row or footer. |
| `.icon-button`, `.icon-button-small` | Always has an accessible name and a tooltip. |
| `.text-input`, `.field-error` | Single-line input. The error goes below it as `.field-error`. |
| `AppSelect` | A choice among named options. |
| `AppSwitch` | A setting that applies at once. |
| `.segmented` | Two to four exclusive options that fit on one line. Mark the selection with `aria-pressed`, `aria-selected` or `aria-checked`. |
| `.tabs` | Filters and view switches in a header. |
| `.badge`, `.badge-accent`, `.badge-warning`, `.badge-danger` | A short state or plan label. |
| `.dot`, `.dot-accent`, `.dot-warning`, `.dot-danger`, `.dot-hollow`, `.dot-pulse` | State beside text. Never colour alone: the text says the state too. |
| `.meter`, `.meter-warning`, `.meter-danger` | A 4px bar. Ink when fine, amber when low, red when out. |
| `.kbd` | A key. |
| `AppTooltip` | `text` plus optional `keys`. |
| `.banner`, `.banner-danger` | A problem that needs an action, above the content it concerns. Amber by default, red for a failure. |
| `.skeleton` | A loading placeholder shaped like the content it stands for. |
| `.toast` | The result of an action. One line. |
| `.empty`, `.empty-glyph` | Nothing to show: a glyph, a title, one sentence, one action. |
| `.menu`, `.menu-item`, `.menu-separator` | Action menus; same look as the select list. |

## States

Every view designs its empty, loading, active, stale or paused, error and permission-needed states. Loading uses skeleton rows in `--track`, shaped like the content. Errors say what happened and what to do, in one or two sentences, with the action beside them. Disabled controls are 45% opaque and explain why in a hint or tooltip.

## Copy

Short, practical, plain. Name the action or the information. Sentence case. No slogans, no filler, no exclamation marks. Hints are one sentence and end with a full stop; labels do not. Numbers carry their unit: "42m left", "18%", "Resets in 2h 18m · 16:30".

## Accessibility

Text meets 4.5:1, control outlines and state indicators 3:1. Focus is a 2px `--focus` outline, offset 2px, never clipped by a scroll container. State is never colour alone. Everything works at 200% text size and in forced colours.
