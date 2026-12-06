# Theme menu

A disclosure menu where a person picks one of the catalog themes and a color scheme, saved for their next visit.

## Facts

| Fact | Value |
|---|---|
| Export | `themeMenu` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/theme-menu.js` |
| Markup | `<details class="gr-menu gr-theme-menu">` with a `summary` and a `fieldset` of radios |
| Classes | `.gr-menu`, `.gr-theme-menu`, `.gr-theme-menu-button`, `.gr-theme-chip`, `.gr-theme-panel`, `.gr-theme-option`, `.gr-theme-swatch`, `.gr-theme-schemes`, `.gr-theme-note` |
| Role | group, holding a group named "Theme" of radios and a group named "Color scheme" |
| Agent actions | click, check, press Escape |
| State | the menu and the root element: the choice lives in `data-theme`, `data-scheme` and storage |
| Dioxus | `ThemeMenu` |
| Checked at | 0.1.8 |

## When to use

Use it once per app, in the header, so a person can change the theme. It only changes the theme when a person picks one; the saved choice is applied on load by the head script or `initializeTheme`, as the [theming reference](theming.md) shows. Put both on the page with the same storage key.

## Quick start

```js
import { themeMenu } from "@moonbase2090/graphite-ui";

const header = document.createElement("header");
header.append(themeMenu({ storageKey: "app.theme", fallbackTheme: "graphite" }));
document.body.append(header);
```

## Options

| Option | Default | Effect |
|---|---|---|
| `storageKey` | required | The key the choice is saved under, as `{"theme":"<id>","scheme":"light"\|"dark"\|null}`. A missing key throws a `TypeError`. |
| `fallbackTheme` | `"indigo"` | The theme marked `(default)` and checked when nothing valid is saved. An id outside the catalog falls back to `graphite`. |
| `storage` | `localStorage` | Where to read and save the choice. Pass `null` to save nothing. |

## Appearance and states

The closed menu is a `summary` with the text Theme. Open, it shows `fieldset.gr-theme-panel` with the legend Theme, one radio per [catalog theme](theming.md#themes) with its swatch and name, then `fieldset.gr-theme-schemes` with System, Light and Dark, and the note "Light and dark follow your device."

| Part or state | How it looks | Tokens |
|---|---|---|
| Menu | The anchor for the panel. | none |
| Panel | Floats under the summary over the page, ink on the raised surface, a 1px control edge, rounded corners. | `--gr-space-2`, `--gr-ink`, `--gr-surface-raised`, `--gr-control-edge`, `--gr-radius` |
| Option | A row of the radio, the swatch and the name, at least the target height. | `--gr-target`, `--gr-space-2` |
| Swatch | A 1rem circle in the theme's first swatch color. | `--gr-swatch-graphite-a`, `--gr-swatch-indigo-a`, `--gr-swatch-mono-slate-a`, `--gr-swatch-forest-mint-a`, `--gr-swatch-mono-sand-a`, `--gr-swatch-analog-azure-a`, `--gr-swatch-midnight-indigo-a`, `--gr-swatch-comp-coral-a` |
| Keyboard focus on the summary | A 2px accent outline. | `--gr-accent` |

The menu, the summary's chip, the scheme group and the note carry classes (`gr-theme-menu`, `gr-theme-menu-button`, `gr-theme-chip`, `gr-theme-schemes`, `gr-theme-note`) that `components.css` does not style; the chip is an empty span. The menu checks the saved theme and scheme when it is built and does not change the page then.

## Layout

The panel is absolutely placed under the summary and at least 14rem wide, above the content that follows (`z-index: 2`). It does not flip or shrink near the edge of the viewport.

## Input and events

- A theme radio's `change` sets `data-theme` on `<html>` and saves the choice.
- A scheme radio's `change` sets `data-scheme` to `light` or `dark`, or removes it for System, and saves the choice. With no `data-scheme`, the page follows the system.
- Escape in the open menu closes it and moves focus to the summary.
- A click outside the open menu closes it. The menu stops listening to document clicks at the first click after it leaves the document.
- A save that throws keeps the choice for the session only.

The menu owns its open state; the choice lives on the root element and in storage.

## Named control and agent

The `summary` has no button role: Chromium reports it as a disclosure triangle named Theme, so an agent opens the menu by its text, Theme. Inside, it finds the group named `Theme` and checks the radio named after a theme, and the group named `Color scheme` and checks System, Light or Dark. The default theme's radio is named with `(default)`, such as `Indigo (default)`. The Color scheme group sits inside the Theme group, so the Theme group holds all eleven radios. Escape closes the menu. The result is on `<html>`: `data-theme` and `data-scheme`.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| An agent picks a theme and a scheme, then presses Escape | `data-theme` and `data-scheme` change, and the menu closes. | `agent: theme menu` |
| A pick with storage | The choice is saved as JSON with `theme` and `scheme`. | `component behavior mismatch` |
| A saved value from before schemes existed, a bare theme id | That theme is checked. | `component behavior mismatch` |
| A click outside the open menu | It closes. | `component edge mismatch` |
| `storage: null`, then a pick of Dark and then System | Nothing is saved, and System removes `data-scheme`. | `component edge mismatch` |
| A storage that throws on save | The choice holds for the session only. | no test yet |
| Two theme menus on one page | Their radios share the names `gr-theme` and `gr-scheme`, so a pick in one unchecks the other's. Use one menu per page. | no test yet |
| A panel near the edge of the viewport | It can overflow; it is not repositioned. | no test yet |

## Related

- [Theming reference](theming.md)
- [Web UI design](../../../docs/web-ui-design.md)
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: theme menu`
- `web/ui/tests/contracts.cjs`: `component behavior mismatch`
- `web/ui/tests/contracts.cjs`: `component edge mismatch`
