# Graphite UI for the web: design

Status: built. This document describes the web layer as it exists in this
repository: the token generator, the shared component CSS, the JavaScript
package and the Dioxus crate. It started as a proposal; the sections below are
updated to match the code.

## Goal

Moonbase web apps share one look and one set of accessible controls, with
`graphite-core` as the single source of their colors, as it already is for the
terminal chrome. The library follows the stacks the apps already use:

| Stack | What it gets |
| --- | --- |
| Vanilla JS ES modules under a strict CSP (`style-src 'self'`, Trusted Types) | Token sheet, component CSS, ES modules (`web/ui`) |
| Dioxus 0.6 compiled to WASM | Token sheet, component CSS, Dioxus components (`graphite-dioxus`) |

Plain HTML pages can use the token sheet and component CSS alone. There is no
React package.

## Layers

```
graphite-core          tokens, theme_tokens, accent, text_ink, contrast_ratio, motion, scale
      │
graphite-css           role table + theme catalog → stylesheet()
      │
web/tokens/graphite-tokens.css    committed, checked against stylesheet()
web/ui/tokens.css                 identical copy shipped in the JS package
      │
web/ui/components.css             shared component CSS, hand-written, tokens only
      │
      ├── web/ui  (@moonbase2090/graphite-ui)   ES modules for behavior
      └── graphite-dioxus                       Dioxus components
```

Both packages render the same markup with the same class names over the same
CSS, so a fix in `components.css` reaches every app at its next pin.

## Token export: `graphite-css`

A workspace crate on Rust 1.85. Its public API:

```rust
pub fn stylesheet() -> String                                      // the whole token sheet
pub fn themes() -> &'static [ThemeSeed]                            // the theme catalog
pub fn palette(theme: &str, variant: ThemeVariant) -> Option<WebPalette>
```

`cargo run -p graphite-css -- --write` writes `stylesheet()` to
`web/tokens/graphite-tokens.css` and `web/ui/tokens.css`. `--check` fails when
either committed file differs from `stylesheet()`; CI runs it. The generator is
its own crate, so `graphite-core`'s public API and dependencies do not change.

### Roles

`WebPalette` maps `Tokens` plus `accent` and `text_ink` to web roles, each
emitted with a `--gr-` prefix: `--gr-ground`, `--gr-surface`,
`--gr-surface-raised`, `--gr-surface-sunken`, `--gr-line`, `--gr-line-strong`,
`--gr-ink`, `--gr-ink-muted`, `--gr-ink-faint`, `--gr-accent`,
`--gr-accent-ink`, `--gr-on-accent`, `--gr-verified`, `--gr-caution`,
`--gr-fault`, `--gr-caution-tint`, `--gr-fault-tint`, `--gr-shadow-sheet` and
`--gr-backdrop`. The prefix keeps the roles apart from app stylesheets that
already define `--accent`, `--text` or `--border` with other meanings, so an app
can move over one screen at a time.

Two derived roles go beyond the plain mapping:

- On light themes the solid accent fill is anchored to `--gr-accent-ink`, so
  white button text (`--gr-on-accent`) clears 4.5:1 without visibly shifting the
  hue.
- `--gr-control-edge` is mixed from the line color toward ink until it reaches
  3:1 against ground, surface and raised surface (WCAG 1.4.11). Inputs and
  buttons use it for their borders.

Besides colors, the sheet exports `--gr-motion-micro`, `--gr-motion-standard`
and `--gr-motion-emphasis` from the `motion` constants, `--gr-radius`,
`--gr-gap` and `--gr-pad` from `scale.rs`, and the theme picker swatches
(`--gr-swatch-<theme>-a/b`). Spacing, type steps, font stacks and the target
size (`--gr-space-*`, `--gr-target` and so on) live in `components.css`.

### Theme catalog and selection

The catalog has eight themes: `graphite` (Graphite's own `DARK` and `LIGHT`),
`indigo`, `mono-slate`, `forest-mint`, `mono-sand`, `analog-azure`,
`midnight-indigo` and `comp-coral`. Every theme other than `graphite` and
`indigo` is a `ThemeSeed` run through `theme_tokens`. A test keeps the Rust
catalog and `web/ui/theme-catalog.js` in step.

- `data-theme` on `<html>` picks the theme. `theme-bootstrap.js`, an external
  blocking script in `<head>`, sets it before first paint from the saved choice
  or from the page's `data-fallback-theme`. Each app passes its own
  `data-storage-key`.
- A page with no `data-theme` gets the `graphite` theme under every scheme. This
  is a fallback, not a way to pick an app default.
- `data-scheme="light|dark"` forces a scheme. Without it the page follows the
  system.
- Each block sets `color-scheme`, so native controls and scrollbars match.

The generated selectors, for each theme:

```css
:root[data-theme="forest-mint"] { /* dark */ }
@media (prefers-color-scheme: light) {
  :root[data-theme="forest-mint"]:not([data-scheme="dark"]) { /* light */ }
}
:root[data-theme="forest-mint"][data-scheme="light"] { /* light */ }
```

The fallback uses the same three selectors with `:root:not([data-theme])`, so
it never competes with a themed rule.

## Components

### Contract

Each component is one HTML contract (element, classes, `data-` attributes,
ARIA), summarized in `web/ui/README.md`. Both packages implement it.

- Native elements first: `<button>`, `<input>`, `<select>`, `<details>`,
  `<dialog>` with `showModal()`.
- Light DOM, no shadow DOM, so app CSS, Dioxus event handlers and form behavior
  keep working.
- No inline styles and no `innerHTML`; the JS package builds DOM with
  `createElement`.

The seven components that exist:

| Component | Markup | JS (`web/ui`) | Dioxus |
| --- | --- | --- | --- |
| Button | `<button class="gr-button" data-variant="primary\|ghost\|danger">` | `button` | `Button` |
| Field | `.gr-field` with a `<label for>` holding only the label text, the control, and help and error siblings | `field` | `Field` |
| Confirm dialog | `<dialog class="gr-dialog">` opened with `showModal()`, labelled by its title | `confirmDialog` | `ConfirmDialog` |
| Side rail | `<nav aria-label="Primary">` of links, `aria-current="page"` on the current item | `sideRail` | `SideRail` |
| Room list | `<ul>` of links, `aria-current="page"` on the current room | `roomList` | `RoomList` |
| Theme menu | `<details class="gr-menu">` with theme and scheme choices and swatches | `themeMenu` | `ThemeMenu` |
| Icon | Inline SVG, `aria-hidden` | `icon` | `Icon` |

The JS package also exports `initializeTheme` (`theme-init.js`) and ships
`theme-bootstrap.js` and `theme-catalog.js`.

Each component has a reference page in [`web/ui/docs`](../web/ui/docs/index.md):
options, markup, the tokens that paint it, how a person and an agent drive it,
and its edge cases, with the theme catalog and tokens on the theming page. A
test checks every page against the code.

List with listbox selection, Tabs, Panel, a general Menu, and Toast are not
built. They are an optional later feature and are not scheduled.

### Field markup

The label holds only the label text, so the accessible name is the label and
nothing else. Help and error text sit outside it and are linked by ID:

```html
<div class="gr-field">
  <label for="email">Email</label>
  <input id="email" class="gr-input" aria-describedby="email-help">
  <p id="email-help" class="gr-field-help">Enter a work address.</p>
  <p id="email-error" class="gr-field-error" hidden></p>
</div>
```

When the value is invalid, the control gets `aria-invalid="true"`, the error
element is shown with its text, and `aria-describedby` lists both IDs. A field
with no help text omits that element and its ID.

### JS package: `web/ui` (`@moonbase2090/graphite-ui`)

- `tokens.css` and `components.css`, imported from the app stylesheet.
- One ES module per component, each a plain function that returns or binds an
  element.
- Unbundled ES modules and CSS with no build step inside the package; the app's
  bundler takes them as they are.

### Dioxus crate: `graphite-dioxus`

- Components with typed props that render the contract markup, such as
  `Button { variant: ButtonVariant::Primary, onclick, "Save" }`.
- Behavior is in Rust with signals and event handlers. `showModal()` goes
  through `web-sys`.
- `STYLESHEET: &str` holds the token sheet plus `components.css`, embedded with
  `include_str!` from the same revision as the crate.
- The crate does not depend on the JS package.

## Packaging and versioning

- Everything lives in this repository and is versioned with it. A graphite
  release tag pins the tokens, the CSS and both packages together.
- `graphite-css` is a workspace member on Rust 1.85.
- `graphite-dioxus` is excluded from the workspace and builds on Rust 1.88 in
  its own CI job, as `graphite-lunatui` does. This keeps Dioxus and its
  dependency tree out of the core build, the `cargo deny` run and the 1.85 pin.
- Apps depend on a git tag or revision, never a sibling path. The JS package is
  not published to a registry.

## Accessibility

- **Contrast is tested for every theme and scheme** in `graphite-css`:
  - `--gr-ink`, `--gr-ink-muted`, `--gr-accent-ink`, `--gr-verified`,
    `--gr-caution` and `--gr-fault` reach 4.5:1 on `--gr-surface`, and ink
    reaches 4.5:1 on `--gr-surface-raised`.
  - `--gr-on-accent` reaches 4.5:1 on `--gr-accent`.
  - `--gr-accent` reaches 3:1 on ground, surface and raised surface, since a
    focus ring sits on all of them.
  - `--gr-control-edge` reaches 3:1 on the same three surfaces.
- **Focus**: `:focus-visible` gets a 2px `--gr-accent` outline with a 2px
  offset.
- **Reduced motion**: under `prefers-reduced-motion: reduce`, animations and
  transitions run in 0ms.
- **Forced colors**: under `forced-colors: active`, buttons and inputs use
  system colors and keep borders and focus visible.
- **Targets**: interactive controls are at least `--gr-target` tall, which grows
  to 44px on coarse pointers.

## Testing

- **`graphite-css`** unit tests: the committed sheet matches `stylesheet()`, the
  catalog matches `theme-catalog.js`, and every exported theme meets the
  contrast floors above. CLI tests cover printing, `--check` and bad arguments.
- **`web/ui`** (Playwright, Chromium): the computed `--gr-surface` for every
  combination of theme (unset, `graphite`, `indigo`, `forest-mint`),
  `data-scheme` (unset, light, dark) and system scheme (light, dark); field accessible names
  and descriptions in the default and invalid states; the dialog, navigation,
  icon and theme menu behavior; an agent pass that finds and drives each
  component by role and accessible name only; every Quick start snippet of the
  reference pages; and the gallery page.
- **`web/ui` reference pages** (`node --test`): each page in `web/ui/docs` has
  the sections and facts its standard asks for, and names every option,
  default, class and token the code has. A self-test breaks the pages in each
  of those ways and expects the check to fail.
- **`graphite-dioxus`**: `dioxus-ssr` tests check that each component renders
  the contract markup, and a WASM build in Chromium checks dialog reactivity
  and closing the theme menu with Escape.
- **Visual proof**: `web/ui/gallery.html` renders the shared components. The
  reviewed screenshots are in `docs/assets/web-ui/`. Every visual change shows
  before and after screenshots from real output, and the owner sees them
  before it merges.

The `Web UI` workflow runs these on every change under `graphite-css/`,
`graphite-dioxus/` or `web/`.
