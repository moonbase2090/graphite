# Changelog

## [Unreleased]

- A sidebar scroll request on a list with no room for any row now asks for no scroll, where it moved the offset of a view that shows nothing.
- Add row layout, a full-list hit test, and agent and keyboard access to the sidebar. `sidebar_row_parts` places each row's chevron, dot, label and badge and says when the label is cut short, and both `Sidebar` widgets now draw rows from it, cell for cell as before. `sidebar_view` keeps every row with its full label, counts the rows scrolled out above and below, and lists the footer actions that fit; `sidebar_cell_view` in each widget crate gives the view the widget draws. `sidebar_target` resolves a point to a row by its index in the full list, its chevron, a footer action or the thumb. `sidebar_controls`, `sidebar_click`, `sidebar_key` and `sidebar_request` give named controls, focus, and selecting rows, opening and closing spaces, running footer actions and scrolling by index or label, all reaching the same outcome; acting on a row scrolled out of view returns the scroll that shows it. The lunatui `Sidebar::controls` registers the sidebar as a lunatui tree of list items with buttons, with `SidebarIds` and `sidebar_request` mapping an agent's action to the core request.
- Add a layout, a hit test and agent and keyboard access to the spaces rail. `rail_layout` lays the rail out for any renderer: each chip's slot and close target, which space is current, which chip the edge cuts short, how many spaces did not fit, every label in full, and the `+ New space` button. `rail_walk` gives the same chips without allocating, and `rail_hit` resolves a point. The Ratatui and lunatui `SideRail` widgets now draw from `rail_walk`, cell for cell as before, and `side_rail_layout` in each crate gives hosts the layout they draw. `rail_controls`, `rail_click`, `rail_key` and `rail_request` mirror the tabs bar: named controls with roles and full names, focus, and switching, closing or creating spaces by index or label, all reaching the same outcome. The lunatui `SideRail::controls` registers the rail as lunatui named controls, with `SideRailIds` and `side_rail_request` mapping an agent's action to the core request.
- `graphite-lunatui` now builds against lunatui 0.1.49, and its `TabsBar` can register the bar as lunatui named controls. `TabsBar::controls(ids, state)` registers the space selector, each tab, each close mark, the new-tab button and the command field with their lunatui roles, full names, cells and selected and open state, so `Agent::snapshot` lists them and `Agent::act` reaches them. `TabsBarIds` maps each control to its `HitId` and back, and `tabs_bar_request` turns an agent's action into the core `BarRequest` that gives the same outcome as a click. Drawing is unchanged.
- Add agent and keyboard access to the tabs bar in `graphite-core`. `bar_controls` lists each control the bar shows: its role (`tab`, `combo_box`, `button` or `text_input`), its full name, its rectangle, and whether it is selected, focused or, for the space menu, open. `bar_request` focuses, switches to or closes a tab by index or full label, opens or closes the space menu, and presses the new-tab button or the command field. `bar_key` does the same from the keyboard. `bar_click` turns a `bar_hit` result into the same `BarOutcome`, the bar's next `BarState` and the `BarIntent` for the host, so a click, a key and a request for the same act agree. `BarLayout::dropped` counts the tabs that did not fit, and `BarLayout::full_space_label` and `TabSlot::full_label` keep labels before shortening. Drawing is unchanged.
- Add reference pages for the Graphite chrome elements in `docs/elements`: the tabs bar, side rail, sidebar, pane chrome, legend and picker, each covering its `graphite-core` layout and hit test and its `graphite-tui` and `graphite-lunatui` widgets, and the lunatui `StatusDot`, `Chip` and `Badge`. Each page gives the inputs, the tokens each state uses, what the hit test returns, how an agent focuses, selects, switches tabs, expands and reads state today and what is missing for it, and its edge cases with the test behind each one. `docs/elements/STANDARD.md` sets the page format. `tests/element_pages.rs` checks every page against the code (sections, facts, every public item and token of its sources, the agent table, the tests and paths it cites, links) and fails when an exported widget has no page; it also breaks the pages in 21 ways and expects each to be caught. Each page's Quick start runs as a doctest of `graphite-tui` or `graphite-lunatui`.
- Add reference pages for the web UI package in `web/ui/docs`: one per component (button, field, confirm dialog, side rail, room list, theme menu, icon) and a theming reference for the theme catalog, `themeIds`, the tokens and how a theme is chosen. Each page gives the options with their defaults, the markup, the tokens that paint each state, the events, how an agent finds and drives the component, and its edge cases with the check behind each one. `web/ui/docs/STANDARD.md` sets the page format. A node test checks each page against the code (sections, facts, every JSDoc option and default, every class and token, the Dioxus counterpart, links and the checks it cites), and the browser test now runs every Quick start snippet and drives each component by role and accessible name. A test also keeps the head script's theme list equal to the catalog.
- The web UI workflow fails when an exported symbol of the web UI package has no JSDoc block. `web/ui/tests/check-docs.mjs` reads every module in `web/ui`, checks each declared export and each name in a local export list for a JSDoc block right before its declaration, and follows re-exports to the module that declares them; a block that only declares a type does not count. `themeIds` lists each theme id once: it listed `graphite` twice.
- Document the public items of `graphite-dioxus` (`ButtonVariant`, `NavigationItem`, `Button`, `IconName` and their variants and fields) and turn on the `missing_docs` lint in `graphite-tui`, `graphite-lunatui` and `graphite-dioxus`, as `graphite-core` and `graphite-css` already have. CI runs clippy and rustdoc with `-D warnings` for `graphite-tui` and the root workspace, and the `web-ui` workflow now runs clippy and rustdoc with `-D warnings` for `graphite-dioxus` too, so an undocumented public item fails the build in those crates. `graphite-lunatui` already runs both in its own job. `graphite-tui` and `graphite-lunatui` already documented every public item. Also drop a needless `clone` of a `Copy` callback in the dioxus confirm dialog.
- Document every exported symbol of the Graphite web UI package with JSDoc: parameters, return values, thrown errors, the markup each function builds and an example, for `button`, `confirmDialog`, `field`, `icon`, `sideRail`, `roomList`, `initializeTheme`, `themeMenu`, `themes` and `themeIds`. No behavior changes.

## [0.1.8] - 2026-11-29

- Add the `graphite-css` token generator, prefixed web roles, shared JavaScript controls and navigation, and the excluded `graphite-dioxus` components for web apps. The generated theme sheet follows app theme/scheme choices and derives control borders to meet 3:1 contrast.
- Document every public item in `graphite-core` and `graphite-css` and turn on the `missing_docs` lint in both crates. CI runs clippy and rustdoc with `-D warnings`, so an undocumented public item now fails the build (#75).
- Run CI clippy, tests and rustdoc with every feature enabled, so code behind `cell-design`, `states`, `series` and `serde` is now checked (#77).

## [0.1.7] - 2026-11-04

- Add `graphite-lunatui`: the Graphite chrome (tabs bar, side rail, sidebar, pane, legend, theme picker) as lunatui widgets, rendering the same graphite-core layouts cell for cell with the Ratatui crate, plus `StatusDot`, `Chip`, and count-pill `Badge` widgets. The crate is excluded from the Rust 1.85 workspace and builds on Rust 1.88 against a pinned lunatui revision; `graphite-core` and `graphite-tui` are unchanged (#68).

## [0.1.6] - 2026-11-02

- Add `text_ink_for_surface` and use per-surface text ink in TUI widgets and state styles. Resolved ink meets 4.5:1 contrast against the exact sRGB fill before palette quantization, transparency, or later blending (#65).
- Check Markdown and site links in CI, including rejecting links to unpublished packages (#66).

## [0.1.5] - 2026-10-28

- Add the opt-in `cell-design` feature: cell spacing scale, block-title inset, Rounded, Plain and Thick border glyphs with an ASCII fallback, and sub-cell glyph preference order. Off by default.

## [0.1.4] - 2026-10-28

- Adjust derived text and accent colors so host-theme tokens meet the readability floors more reliably. Derived token values can change for some host themes.
- Add `crossfade_tokens` and `THEME_CROSSFADE_DURATION` behind the opt-in `motion` feature: an OKLab interpolation between two token sets.

## [0.1.3] - 2026-10-28

- Add motion duration tokens and CSS easing curves to the opt-in `motion` feature.

## [0.1.2] - 2026-10-28

- Add the opt-in `pixel-buffer` feature: CPU RGBA pixel-buffer primitives (#57).

## [0.1.1] - 2026-10-27

- Fix `ellipsize` so a narrow budget returns a lone ellipsis when it fits, and an empty string when even the ellipsis does not fit. Grapheme clusters stay whole.
- Document the opt-in features in the README feature table: `series`, `states`, `serde`, and `terminal-palette`.

## [0.1.0] - 2026-10-26

- Share renderer-independent Graphite tokens, theme derivation, chrome layouts, and text measurement seams.
- Add the `graphite-tui` crate: ratatui widgets for the tabs bar, side rail, sidebar, pane chrome, legend, and theme picker, colored only from `Tokens`.
- Add `DEFAULT_ACCENT` and document the `accent()` 3:1 contract against the bar.
- Add the opt-in `motion` feature: light-cycle easing and progress helpers.
- Add the opt-in `series` feature: six categorical chart colors in `Tokens`.
- Add the opt-in `states` feature: focus, selection, disabled, and error styles at truecolor, 256-color, and 16-color depth.
- Add the opt-in `serde` feature: read and write `Tokens` as TOML theme files.
- Add the opt-in `terminal-palette` feature: deterministic 256-color and ANSI-16 fallbacks for every token.
- Add a widget gallery example for `graphite-tui`, rendering every chrome widget in dark and light themes at truecolor, 256-color, and 16-color depth.
- Add the opt-in `motion` spring and frame-rate governor: a damped spring that settles within an eighth of a cell, bounded per-call work, reduced-motion snapping, and a 60-to-30 frames-per-second governor.
