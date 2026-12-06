# Chip

A tab-like pill: an optional status dot and a label on a fill that marks it selected or not.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_lunatui::Chip` |
| Crate | `graphite-lunatui` |
| Feature | always on |
| Source | `graphite-lunatui/src/chrome.rs` (`Chip`) |
| Role | none |
| Agent actions | none |
| State | The host keeps the label, the status and whether the chip is selected. |
| Checked at | 0.1.8 |

## When to use

Use it for one item that looks like a tab outside the [tabs bar](tabs-bar.md), such as a filter or a picked target in a list the host lays out. For the tabs of a window, use the tabs bar, which lays the chips out and hit-tests them. For a count, use a [badge](badge.md). Only `graphite-lunatui` has it.

## Quick start

```rust
use graphite_core::{Dot, DARK};
use graphite_lunatui::Chip;
use lunatui_core::{ClusterTable, Grid, Rect, Size};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{RenderCx, Widget};

let chip = Chip::new("build", Some(Dot::Working), true, &DARK);
let size = chip.measure(Size::new(80, 1));
assert_eq!(size, Size::new(9, 1));

let theme = Theme::builtin(Variant::Dark);
let mut grid = Grid::new(10, 1);
let mut clusters = ClusterTable::new();
chip.render(Rect::new(0, 0, size.width, 1), &mut RenderCx::new(&mut grid, &mut clusters, &theme));
assert_eq!(grid.row_display(0, &clusters), " ● build  ");
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `Chip::new(label, dot, selected, tokens)` | required | The widget. |
| `label` | required | The text. |
| `dot` | required: `None` draws none | The status dot before the label. |
| `selected` | required | Draws the selected fill and strong text. |
| `tokens` | required | The colors. |

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Chip | Tab text on the bar fill, one space in, then the dot and the label. | `bar`, `tab_text` |
| Selected chip | Strong text on the active-tab fill. | `tab_active`, `text_strong` |
| Dot | `●` in the status color. | `attention`, `working`, `unseen`, `idle` |

The label uses the readable ink for its fill, as `text_ink` picks it; the dot is not adjusted.

## Layout

`measure` asks for one row as wide as a space, the dot and a space when there is a dot, the label, and a trailing space, clamped to the space offered. `render` fills the whole width of the area's first row, so a wider area gives a wider pill. A label wider than the area is clipped at its edge, never wrapped. An empty area draws nothing.

## Input and state

The chip takes no input and has no hit test; the host knows where it drew it. The host owns the selection.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The chip takes no focus. | No focus state or focus ring. |
| select | The host passes `selected`. | No select request; the host's own command or a click it resolves. |
| switch tab | A chip is not a tab of the window; the [tabs bar](tabs-bar.md) switches tabs. | none |
| expand | Nothing in the chip expands. | none |
| read state | The host's label, status and selection. | The widget reports nothing back. |

The widget reports no accessibility role and registers no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Selected with a dot, and plain with none | The fill, dot color and label follow the state, and `measure` counts the dot. | `chip_draws_dot_label_and_selection_fill` |
| A label wider than the area | It is clipped, never wrapped or spilled. | `chip_draws_dot_label_and_selection_fill` |
| Dark and light tokens | The selected fill comes from each token set. | `tokens_drive_dark_and_light_chips` |

## Related

- [Tabs bar](tabs-bar.md)
- [Status dot](status-dot.md)
- [Badge](badge.md)
- [Index](README.md)

## Verified by

- `graphite-lunatui/tests/widgets.rs::chip_draws_dot_label_and_selection_fill`
- `graphite-lunatui/tests/widgets.rs::tokens_drive_dark_and_light_chips`
