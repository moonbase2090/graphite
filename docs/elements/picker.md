# Picker

The theme picker: a centered panel listing theme names, one selected, with a close button and a key hint footer.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::ThemePickerLayout`, `graphite_core::ThemePickerHit`, `graphite_tui::Picker`, `graphite_lunatui::Picker` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/picker.rs`, `graphite-tui/src/picker.rs`, `graphite-lunatui/src/picker.rs`, `graphite-tui/src/layout.rs` (`picker_layout`), `graphite-lunatui/src/layout.rs` (`picker_layout`) |
| Role | none |
| Agent actions | none |
| State | The host keeps whether the picker is open, the theme names, the selected index and the scroll offset. |
| Checked at | 0.1.8 |

## When to use

Use it when a person picks a theme for the window. It is a modal panel the host opens and closes. Web apps use the theme menu of the web package instead.

## Quick start

```rust
use graphite_core::{theme_picker_hit, ThemePickerHit, LIGHT};
use graphite_tui::{picker_layout, Picker, CELL_H, CELL_W, SCALE_MILLI};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

let names = ["Graphite Dark", "Graphite Light", "Nord", "Solarized"];
let (cols, rows) = (60u16, 20u16);
let layout = picker_layout(cols, rows, names.len(), 0).expect("the picker fits");
let area = Rect::new(0, 0, cols, rows);
let mut buf = Buffer::empty(area);
Picker::new(&layout, &names, 1, &LIGHT).render(area, &mut buf);

// A click on the third visible row picks "Nord".
let (w, h) = (usize::from(cols) * CELL_W, usize::from(rows) * CELL_H);
let y = layout.list.y + 2 * layout.row_h + layout.row_h / 2;
let hit = theme_picker_hit(SCALE_MILLI, names.len(), 0, w, h, layout.list.x + 8, y);
assert_eq!(hit, Some(ThemePickerHit::Row(2)));
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `theme_picker_layout(scale_milli, row_count, scroll, window_w, window_h)` | required | Lays out the panel in a window of that size, or returns `None` when it does not fit. `scroll` is clamped. |
| `picker_layout(cols, rows, row_count, scroll)` | required | The widget crates' form, in cells. |
| `Picker::new(layout, names, selected, tokens)` | required | The widget. `selected` is an absolute index into `names`. |
| `theme_picker_visible_rows(scale_milli, theme_count, window_w, window_h)` | required | How many rows show at once, at least 1 when there is any theme and the panel fits. |

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Panel | Text on the panel fill, with a rule along the top and the bottom in the field-line color. | `panel`, `text`, `field_line` |
| Title | ` Themes ` in strong text, set into the top rule. | `text_strong` |
| Close | A muted `×` at the right of the header. | `muted` |
| Row | The theme name in tab text on the panel fill. | `tab_text`, `panel` |
| Selected row | Strong text on the active-tab fill. | `text_strong`, `tab_active` |
| Footer | `↑↓ choose · enter apply · esc close` in muted text. | `muted` |

Text uses the readable ink for its fill, as `text_ink` picks it. The host sets the selection; the widget keeps no state.

## Layout

The panel is 760 by 460 design pixels, centered, and shrinks to keep 16 pixels from the window's edges. A 56-pixel header holds the title and the 24-pixel close button, and a 52-pixel footer holds the key hint. The list between them has 16 pixels of padding at the sides and 38-pixel rows. A window under 320 by 220 pixels, or one with room for no row, gets no layout.

`ThemePickerLayout` holds the `panel`, `close` and `list` rectangles, the `footer_y` row, the `row_h` row height, the number of `visible_rows`, and the clamped `scroll`. The widget draws the names from `scroll` to `scroll + visible_rows`.

## Input and state

`theme_picker_hit(scale_milli, row_count, scroll, window_w, window_h, x, y)` lays the picker out again and resolves a pixel to a `ThemePickerHit`: `ThemePickerHit::Close` on the close button, or `ThemePickerHit::Row` with the absolute row index, scroll included. Anything else, or a row past the last theme, returns `None`.

The keys in the footer are the host's to handle: up and down move the selection, Enter applies it, Escape closes the picker. The host also scrolls so the selection stays in view; the picker draws the rows at `scroll` whether or not the selected one is among them.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The picker is modal while open; the host sends keys to it. | No focus state inside the list apart from the selection. |
| select | The host sets `selected`; a point on a row resolves to `ThemePickerHit::Row` with its absolute index. | No select request by theme name; an agent needs the row's position or the host's keys. |
| switch tab | The picker has no tabs. | none |
| expand | The host opens the picker; `ThemePickerHit::Close` or Escape closes it. | No open state in the layout; whether the picker shows is only the host's. |
| read state | The host's names and selected index; `scroll` and `visible_rows` say which rows show. | The widget does not report the selected name, and a selection scrolled out of view is not flagged. |

The widgets report no accessibility role and register no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Few and many themes, scrolled | The panel is the same size; a hit on a row returns the absolute index. | `theme_picker_geometry_is_fixed_and_scrolled_hits_are_absolute` |
| A window too small, or no themes | No layout, and no visible rows. | `theme_picker_rejects_too_small_windows_and_empty_lists` |
| Rendering | The Ratatui widget matches the committed snapshot, with the panel fill from the tokens. | `picker_snapshot_and_colors` |
| The lunatui widget | It draws the same lines and colors as the Ratatui one. | `picker_snapshot_lines_and_colors` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| A selection outside the visible rows | No row is drawn selected. | no test yet |

## Related

- [Index](README.md)

## Verified by

- `src/picker.rs::theme_picker_geometry_is_fixed_and_scrolled_hits_are_absolute`
- `src/picker.rs::theme_picker_rejects_too_small_windows_and_empty_lists`
- `graphite-tui/tests/widgets.rs::picker_snapshot_and_colors`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::picker_snapshot_lines_and_colors`
