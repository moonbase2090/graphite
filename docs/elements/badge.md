# Badge

A count in a pill of a status color, such as unread mail; a count of zero draws nothing.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_lunatui::Badge` |
| Crate | `graphite-lunatui` |
| Feature | always on |
| Source | `graphite-lunatui/src/chrome.rs` (`Badge`) |
| Role | none |
| Agent actions | none |
| State | The host keeps the count. |
| Checked at | 0.1.8 |

## When to use

Use it for a count next to something the host draws, such as unread mail on a list row. The [sidebar](sidebar.md) and [pane chrome](pane-chrome.md) draw their own counts as text. For a status with no count, use a [status dot](status-dot.md). Only `graphite-lunatui` has it.

## Quick start

```rust
use graphite_core::{Dot, DARK};
use graphite_lunatui::Badge;
use lunatui_core::{ClusterTable, Grid, Rect, Size};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{RenderCx, Widget};

let badge = Badge::new(3, Dot::Attention, &DARK);
let size = badge.measure(Size::new(80, 1));
assert_eq!(size, Size::new(3, 1));
assert_eq!(Badge::new(0, Dot::Attention, &DARK).measure(Size::new(80, 1)), Size::new(0, 0));

let theme = Theme::builtin(Variant::Dark);
let mut grid = Grid::new(3, 1);
let mut clusters = ClusterTable::new();
badge.render(Rect::new(0, 0, size.width, 1), &mut RenderCx::new(&mut grid, &mut clusters, &theme));
assert_eq!(grid.row_display(0, &clusters), " 3 ");
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `Badge::new(count, dot, tokens)` | required | The widget. |
| `count` | required | The number shown. Zero hides the badge. |
| `dot` | required | The status whose color fills the pill: `Dot::Attention`, `Dot::Working`, `Dot::Unseen` or `Dot::Idle`. |
| `tokens` | required | The colors. |

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Pill | Filled with the status color. | `attention`, `working`, `unseen`, `idle` |
| Count | The number in the on-attention color, or the readable ink for the fill that `text_ink` picks when that color does not meet the contrast floor. | `on_attention` |

## Layout

`measure` asks for one row as wide as the count plus a space on each side, clamped to the space offered, or nothing for a count of zero. `render` fills the whole width of the area's first row, so give it the measured width.

## Input and state

The badge takes no input. The host passes the current count each frame.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The badge takes no focus. | none |
| select | Nothing in the badge is selected. | none |
| switch tab | The badge switches nothing. | none |
| expand | Nothing in the badge expands. | none |
| read state | The host's count; the number is drawn as text. | The badge does not say what it counts; the host's label next to it does. |

The widget reports no accessibility role and registers no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| A count of 3, of 128, and of zero | The pill is three and five cells wide; zero measures and draws nothing. | `badge_draws_a_count_pill_and_hides_at_zero` |
| An area wider than the measured size | The fill runs to the area's edge. | `badge_draws_a_count_pill_and_hides_at_zero` |
| A very large count | Every digit is shown; there is no cap such as `99+`. | no test yet |

## Related

- [Status dot](status-dot.md)
- [Chip](chip.md)
- [Index](README.md)

## Verified by

- `graphite-lunatui/tests/widgets.rs::badge_draws_a_count_pill_and_hides_at_zero`
