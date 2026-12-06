# Status dot

One `●` cell in the color of a tab or pane status, for use outside the tabs bar.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_lunatui::StatusDot`, `graphite_core::Dot` |
| Crate | `graphite-lunatui` |
| Feature | always on |
| Source | `graphite-lunatui/src/chrome.rs` (`StatusDot`) |
| Role | none |
| Agent actions | none |
| State | The host keeps the status and passes its `Dot`. |
| Checked at | 0.1.8 |

## When to use

Use it to show a status next to text the host draws itself, such as a row in a list. Inside the [tabs bar](tabs-bar.md), the [sidebar](sidebar.md) and the [pane chrome](pane-chrome.md) the dot is already drawn. For a status with a label, use a [chip](chip.md); for a count, a [badge](badge.md). Only `graphite-lunatui` has it.

## Quick start

```rust
use graphite_core::{Dot, DARK};
use graphite_lunatui::StatusDot;
use lunatui_core::{ClusterTable, Grid, Rect, Size};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{RenderCx, Widget};

let dot = StatusDot::new(Dot::Working, &DARK);
assert_eq!(dot.measure(Size::new(10, 1)), Size::new(1, 1));

let theme = Theme::builtin(Variant::Dark);
let mut grid = Grid::new(4, 1);
let mut clusters = ClusterTable::new();
dot.render(Rect::new(0, 0, 1, 1), &mut RenderCx::new(&mut grid, &mut clusters, &theme));
assert_eq!(grid.row_display(0, &clusters), "●   ");
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `StatusDot::new(dot, tokens)` | required | The widget. |
| `dot` | required | The status: `Dot::Attention`, `Dot::Working`, `Dot::Unseen` or `Dot::Idle`. `Dot::for_tab` picks one from a tab's state. |
| `tokens` | required | The colors. |

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Dot | `●` in the status color, on the bar fill. | `bar` |
| Each status | `Attention`, `Working`, `Unseen` and `Idle` each have their own color. | `attention`, `working`, `unseen`, `idle` |

The dot color is not adjusted for contrast, and the cell's background is always the bar fill.

## Layout

`measure` asks for one cell, clamped to the space offered. `render` draws in the area's top-left cell and nothing else. An empty area draws nothing.

## Input and state

The dot takes no input. The host passes the current `Dot` each frame.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The dot takes no focus. | none |
| select | Nothing in the dot is selected. | none |
| switch tab | The dot switches nothing. | none |
| expand | Nothing in the dot expands. | none |
| read state | The host's `Dot` value. | The status exists only as a color: the widget reports no text or value an agent can read from the screen. |

The widget reports no accessibility role and registers no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Each status | The dot is drawn in that status's token color and measures one cell. | `status_dot_draws_the_dot_token_color` |
| A dot drawn on a fill other than the bar | Its cell keeps the bar fill, so it shows as a bar-colored square on that fill. | no test yet |
| A status shown by color alone | A person who cannot tell the colors apart cannot tell the status; pair the dot with text. | no test yet |

## Related

- [Chip](chip.md)
- [Badge](badge.md)
- [Tabs bar](tabs-bar.md), where `Dot` comes from.
- [Index](README.md)

## Verified by

- `graphite-lunatui/tests/widgets.rs::status_dot_draws_the_dot_token_color`
