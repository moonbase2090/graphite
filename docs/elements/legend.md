# Legend

A row of key hints, keycaps with a caption and plain text runs, packed into the space at the bottom of a window and drawn in order until one does not fit.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::LegendRun`, `graphite_core::LegendPaint`, `graphite_core::LegendChip`, `graphite_core::LegendText`, `graphite_tui::Legend`, `graphite_lunatui::Legend` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/legend.rs`, `graphite-tui/src/legend.rs`, `graphite-lunatui/src/legend.rs`, `graphite-tui/src/layout.rs` (`legend_layout`), `graphite-lunatui/src/layout.rs` (`legend_layout`) |
| Role | none |
| Agent actions | none |
| State | The host keeps the runs for the current mode and packs them again when the mode or the width changes. |
| Checked at | 0.1.8 |

## When to use

Use it to show the keys that work right now, such as `Ctrl K commands`, and short status text, along the bottom edge. It is read-only: for a control a person clicks, use the [tabs bar](tabs-bar.md) or the [sidebar](sidebar.md) footer actions.

## Quick start

```rust
use graphite_core::{LegendRun, DARK};
use graphite_tui::{legend_layout, Legend, CELL_H, CELL_W};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

let runs = [
    LegendRun::Keys { caps: vec!["Ctrl".into(), "K".into()], caption: "commands".into() },
    LegendRun::Text("3 panes".into()),
];
let paint = legend_layout(50, 2, 1, &runs);
let area = Rect::new(0, 0, 50, 2);
let mut buf = Buffer::empty(area);
Legend::new(&paint, &DARK).render(area, &mut buf);

// Both runs fit: two keycaps, one caption and one text run.
assert_eq!(paint.chips.len(), 2);
assert_eq!(paint.captions, ["commands"]);
let cap = paint.chips[1].rect;
let cell = ((cap.x + CELL_W / 2) / CELL_W, (cap.y + CELL_H / 2) / CELL_H);
assert_eq!(buf[(cell.0 as u16 + 1, cell.1 as u16)].symbol(), "K");
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `legend_keys(metrics, scale_milli, runs, width, bottom, rows)` | required | Packs the runs into a bar `rows` rows high ending at pixel row `bottom`, `width` pixels wide. |
| `legend_layout(cols, height, rows, runs)` | required | The widget crates' form: `cols` columns, ending at the bottom of a `height`-row area, with cell metrics. |
| `Legend::new(paint, tokens)` | required | The widget. It keeps references and draws on `render`. |
| `LegendRun::Text` | required | A plain text run. |
| `LegendRun::Keys` | required | Keycaps, `caps`, in display order, then an optional `caption`; an empty caption draws none. |

The host resolves key names before packing: `caps` holds the labels as shown, such as `Ctrl`.

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Keycap | The key label in key text on the key fill. | `key`, `key_text` |
| Caption and text run | Muted text on the ground. | `muted`, `ground` |

Text uses the readable ink for its fill, as `text_ink` picks it. The legend has no states; the host changes the runs.

## Layout

Rows are 22 design pixels high, at least 16, and the bar ends at `bottom`. Keycaps are 18 pixels high, centered in the bar, with 6 pixels of padding around a monospace label. Runs start 12 pixels in, 12 pixels apart; keycaps in a run are 4 pixels apart, and a caption follows its last keycap after 6 pixels. A run is placed whole or not at all: packing stops at the first run that does not fit, 8 pixels short of the right edge, and every later run is dropped too. An empty text run, or a keys run with no keycaps, takes no space. A zero width, bottom or row count gives an empty `LegendPaint`.

`LegendPaint` holds what fits: `chips` (each a `LegendChip` with its `rect` and `label`), `texts` (each a `LegendText` with its `rect` and `text`), and `captions` with their `caption_rects`.

## Input and state

The legend takes no input and has no hit test. The host keeps the runs and packs them again when the keys change or the window resizes.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The legend takes no focus. | none |
| select | Nothing in the legend is selected. | none |
| switch tab | The legend switches nothing; it names the keys that do. | none |
| expand | Nothing in the legend expands. | none |
| read state | `LegendPaint` lists the keycap labels, captions and text runs that fit, in order. | Runs that did not fit are dropped with no count, so an agent reading the paint cannot tell a key hint was hidden. |

The widgets report no accessibility role and register no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Text runs and captions | They keep their packed positions. | `legend_text_runs_and_captions_keep_their_positions` |
| Runs that fit | Every group is kept. | `legend_run_that_fits_keeps_every_group` |
| A group that does not fit | It is dropped whole, with the groups after it. | `legend_packer_drops_a_shortcut_group_that_does_not_fit` |
| Rendering | The Ratatui widget matches the committed snapshot, with the keycap fill from the tokens. | `legend_snapshot_and_colors` |
| The lunatui widget | It draws the same cells and colors as the Ratatui one. | `legend_matches_the_ratatui_snapshot` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| A short run after one that did not fit | It is dropped too, even if it would fit. | no test yet |

## Related

- [Tabs bar](tabs-bar.md), whose command field shows the command chord.
- [Index](README.md)

## Verified by

- `src/legend.rs::legend_text_runs_and_captions_keep_their_positions`
- `src/legend.rs::legend_run_that_fits_keeps_every_group`
- `src/legend.rs::legend_packer_drops_a_shortcut_group_that_does_not_fit`
- `graphite-tui/tests/widgets.rs::legend_snapshot_and_colors`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::legend_matches_the_ratatui_snapshot`
