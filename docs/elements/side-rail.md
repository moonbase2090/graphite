# Side rail

A one-row strip of space chips, the current space marked with a dot, followed by a `+ New space` button.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_tui::SideRail`, `graphite_lunatui::SideRail` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/side_rail.rs`, `graphite-tui/src/side_rail.rs`, `graphite-lunatui/src/side_rail.rs` |
| Role | none |
| Agent actions | none |
| State | The host keeps the space labels and the index of the current one. |
| Checked at | 0.1.8 |

## When to use

Use it to show the spaces of a window and switch between them in one row. For the tabs of the current space, use the [tabs bar](tabs-bar.md). For spaces and tabs together as a tree with badges, use the [sidebar](sidebar.md).

## Quick start

```rust
use graphite_core::{rail_chip_width, DARK};
use graphite_tui::{CellMetrics, SideRail, CELL_W, SCALE_MILLI};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

let labels = ["main", "docs", "notes"];
let area = Rect::new(0, 0, 60, 2);
let mut buf = Buffer::empty(area);
SideRail::new(&labels, 0, &DARK).render(area, &mut buf);

// The rail has no hit test: the host walks the chip widths as the widget does.
let chip_at = |col: u16| {
    let mut x = 1;
    for (index, label) in labels.iter().enumerate() {
        let w = (rail_chip_width(&CellMetrics, SCALE_MILLI, label, index == 0) / CELL_W) as u16;
        if (x..x + w).contains(&col) {
            return Some(index);
        }
        x += w + 1;
    }
    None
};
assert_eq!(chip_at(2), Some(0));
assert_eq!(chip_at(12), Some(1));
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `SideRail::new(labels, current, tokens)` | required | The widget. It keeps references and draws on `render`. |
| `labels` | required | The space labels, in display order. |
| `current` | required | The index into `labels` of the current space. An index past the end marks none. |
| `tokens` | required | The colors. |

The core functions measure the parts in design pixels, for a host that draws the rail itself or hit-tests it:

| Function | Returns |
|---|---|
| `rail_chip_width(metrics, scale_milli, label, current)` | A chip's width: `RAIL_CHIP_PAD_X` padding, the dot and a gap when `current`, the label at `RAIL_TEXT` size, a gap, and the `RAIL_CLOSE_W` close target. |
| `rail_close_width(scale_milli)` | The close target's width in physical pixels. |
| `rail_plus_width(metrics, scale_milli)` | The width of the `+ New space` button. |

At 1x, a chip is `RAIL_CHIP_H` (22) pixels high, with `RAIL_CHIP_PAD_X` (9) padding, `RAIL_TEXT` (12) text, a `RAIL_DOT` (6) dot and an 18-pixel close target.

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Rail | Muted text on the status-bar fill. | `status_bar`, `muted` |
| Top rule | A one-row rule along the top, when the area is at least two rows high. | `status_line` |
| Chip | The label in muted text and a `×` close mark on the rail fill. | `muted`, `status_bar` |
| Current chip | Strong text on the active-chip fill, with a `●` in the working color before the label. | `text_strong`, `chip_active`, `working` |
| `+ New space` | Muted text after the last chip. | `muted` |

Labels use the readable ink for their fill, as `text_ink` picks it. The host sets which chip is current; the widget keeps no state.

## Layout

The chips sit on the middle row of the area, one column in from the left, one column apart. A chip is as wide as `rail_chip_width` returns, in whole cells. Chips past the right edge are clipped; the `+ New space` button is drawn only when it fits whole. An empty area draws nothing.

## Input and state

The rail has no layout struct and no hit test. A host that takes clicks walks the chip widths with `rail_chip_width`, as the Quick start does, and takes the last `rail_close_width` pixels of a chip as its close target. The host owns the labels and the current index, and switches spaces on its own.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The rail takes no keyboard focus; the host decides where focus goes. | There is no focus state or focus ring for a chip. |
| select | The host passes the new `current` index to `SideRail::new`. | No select request, and no hit test to turn a point into a chip index. |
| switch tab | The rail switches spaces, not tabs: the host changes `current` and shows that space's tabs in the [tabs bar](tabs-bar.md). | An agent needs the host's own command; the rail reports no chip rectangles to click. |
| expand | Nothing in the rail expands. | none |
| read state | The host's own labels and current index; the widget exposes nothing after it draws. | No layout struct lists the chips, their rectangles or which ones were clipped. |

The widgets report no accessibility role and register no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Chip and button widths at 1x and 2x | They match the source geometry and double at 2x. | `side_column_geometry_matches_source_at_one_and_two_x` |
| A host measure of one pixel per character | The widths follow the injected measure. | `rail_widths_use_the_injected_one_cell_measurement` |
| Rendering | The Ratatui widget matches the committed snapshot, with the rail and current-chip fills from the tokens. | `side_rail_snapshot_and_colors` |
| The lunatui widget | It draws the same cells and colors as the Ratatui one. | `side_rail_matches_the_ratatui_snapshot` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| More spaces than fit | The last chips are cut at the edge and `+ New space` is not drawn. | no test yet |
| The current chip | Its close mark sits right after the label with no space between, as `main×`. | `side_rail_snapshot_and_colors` |

## Related

- [Tabs bar](tabs-bar.md)
- [Sidebar](sidebar.md)
- [Index](README.md)

## Verified by

- `src/side_rail.rs::side_column_geometry_matches_source_at_one_and_two_x`
- `src/side_rail.rs::rail_widths_use_the_injected_one_cell_measurement`
- `graphite-tui/tests/widgets.rs::side_rail_snapshot_and_colors`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::side_rail_matches_the_ratatui_snapshot`
