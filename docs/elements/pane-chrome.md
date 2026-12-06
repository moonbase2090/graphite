# Pane chrome

A pane's rounded border and title row: a status dot, the pane name and its most urgent status, with the focused pane drawn brighter.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::PaneStatus`, `graphite_core::RingSweep`, `graphite_tui::PaneChrome`, `graphite_lunatui::PaneChrome` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on; `RingSweep::traced_at` needs `motion` |
| Source | `src/pane.rs`, `src/ring.rs`, `graphite-tui/src/pane.rs`, `graphite-lunatui/src/pane.rs` |
| Role | none |
| Agent actions | none |
| State | The host keeps each pane's name, attention, mail count, unseen output, whether it runs, and which pane has focus. |
| Checked at | 0.1.8 |

## When to use

Use it around every pane of a Graphite window, so each shows its name and its state and the focused one stands out. The pane's content is drawn by the host inside the border; the chrome leaves it untouched.

## Quick start

```rust
use graphite_core::{pane_handle_rect, PaneStatus, Rect as PxRect, DARK};
use graphite_tui::{CellMetrics, PaneChrome, CELL_H, CELL_W, SCALE_MILLI};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

// Attention, then mail, unseen output, running and focus: the first that applies wins.
let status = PaneStatus::decide(false, 2, false, true, true);
assert_eq!(status, PaneStatus::Mail(2));

let slot = PxRect::new(0, 0, 40 * CELL_W, 6 * CELL_H);
let area = Rect::new(0, 0, 40, 6);
let mut buf = Buffer::empty(area);
PaneChrome::new(slot, "agent-1", status, true, &DARK).render(area, &mut buf);
assert_eq!(buf[(0, 0)].symbol(), "╭");

// The dot and the name are the handle a host drags the pane by; it stops before the status.
let handle = pane_handle_rect(&CellMetrics, SCALE_MILLI, slot, "agent-1", status, true).unwrap();
assert!(handle.right() < slot.right() - 6 * CELL_W);
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `PaneChrome::new(slot, name, status, focused, tokens)` | required | The widget. It keeps references and draws on `render`. |
| `slot` | required | The pane's rectangle in design pixels, relative to the render area. |
| `name` | required | The pane name in the title row. |
| `status` | required | The `PaneStatus` to show. |
| `focused` | required | Draws the focused border and title row. |
| `PaneStatus::decide(attention, mail, unseen, running, focused)` | required | Picks the status: the first of attention, mail, unseen output, running and focus that applies, else quiet. |

`PaneStatus` has six values, most urgent first: `Attention`, `Mail` with its count, `Unseen`, `Running`, `Focused` and `Quiet`.

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Border | Rounded `╭─╮│╰╯` in the hairline color on the ground. | `hairline`, `ground` |
| Focused border | The same border in the focused title-line color. | `title_focus_line` |
| Title row | The row under the top border: `●`, the name in text, and the status label right-aligned, on the ground. | `text`, `ground` |
| Focused title row | Strong text on the focused title fill. | `text_strong`, `title_focus` |
| `Attention` | `needs you`, with the dot, in the attention color. | `attention` |
| `Mail` | `N mail`, with the dot, in the unseen-text color. | `unseen_text` |
| `Unseen` | `new output` in the unseen-text color. | `unseen_text` |
| `Running` | `running` in the working color. | `working` |
| `Focused` | `focused` in the focused muted color. | `muted_focus` |
| `Quiet` | No label; the dot in the idle color. | `idle` |

The name and the label use the readable ink for the title fill, as `text_ink` picks it; the dot is not adjusted. The host decides the status and the focus each frame.

## Layout

The border fills the slot's cells. The title row is the row under the top border, inside it. The name starts after the dot and is cut where the status label begins. A slot under two cells in either direction draws nothing; one under three rows draws the border with no title row. The body inside the border is not drawn.

For a host that draws in pixels, the core gives the header geometry. The header is the slot's top 28 pixels. `pane_handle_rect(metrics, scale_milli, slot, name, status, focus_row)` returns the drag handle over the dot and the ellipsized name, leaving room for the status label first; it returns `None` for a slot under 40 pixels wide. `status_width(metrics, scale_milli, status)` measures the label. `activity_header_rects(scale_milli, slot)` returns the two rectangles that change with activity, the dot and the status area, for damage tracking.

`RingSweep::for_slot(slot, radius)` samples the slot's rounded outline about once per pixel, clockwise from the top-left arc, into `samples`; `len` and `is_empty` count them. With `motion`, `traced_at(progress, curve)` says how many samples a light cycle has traced at `progress`, for a host that animates the outline.

## Input and state

The chrome takes no input. A host that lets a person drag panes tests the pointer against `pane_handle_rect`. The host keeps the per-pane state, calls `PaneStatus::decide` each frame, and passes `focused` for the pane with focus.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The host passes `focused` for the pane with focus; the border and title change, and a pane with nothing more urgent shows `focused`. | No focus request for a pane; an agent goes through the host. |
| select | Selecting a pane is focusing it. | Same as focus. |
| switch tab | A pane is not a tab; the [tabs bar](tabs-bar.md) switches tabs. | none |
| expand | Nothing in the chrome expands. | none |
| read state | The host's name, status and focus for each pane; `PaneStatus::decide` gives the status a person sees. | The widget reports nothing back; the status text exists only in the drawn cells. |

The widgets report no accessibility role and register no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Several states at once | `decide` picks attention, then mail, unseen output, running, focus, then quiet. | `pane_status_decide_uses_the_priority_table` |
| A long name with a mail status | The handle keeps room for the status and the name is shortened. | `pane_handle_reserves_mail_status_space_before_clipping_name` |
| The drag handle | It covers the dot and the name, not the status. | `pane_handle_zone_covers_dot_and_name_only` |
| Activity damage | The two rectangles cover the dot and the status label. | `activity_header_rects_cover_dot_and_status_label` |
| The outline sweep | It starts at the top-left arc, runs clockwise, and steps evenly around the arcs. | `ring_sweep_starts_top_left_runs_clockwise_with_even_arc_steps` |
| A traced light cycle | The traced count follows linear progress on a real outline. | `traced_at_matches_linear_progress_on_a_real_sweep` |
| Rendering, focused and quiet | The Ratatui widget matches both committed snapshots, with the focused and the hairline border colors. | `pane_chrome_snapshot_and_colors` |
| The lunatui widget | It draws the same cells and colors as the Ratatui one. | `pane_chrome_matches_the_ratatui_snapshots` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| A slot under 2 by 2 cells | Nothing is drawn. | no test yet |

## Related

- [Tabs bar](tabs-bar.md)
- [Status dot](status-dot.md), the same dot colors outside a pane.
- [Index](README.md)

## Verified by

- `src/pane.rs::pane_status_decide_uses_the_priority_table`
- `src/pane.rs::pane_handle_reserves_mail_status_space_before_clipping_name`
- `src/pane.rs::pane_handle_zone_covers_dot_and_name_only`
- `src/pane.rs::activity_header_rects_cover_dot_and_status_label`
- `src/ring.rs::ring_sweep_starts_top_left_runs_clockwise_with_even_arc_steps`
- `src/ring.rs::traced_at_matches_linear_progress_on_a_real_sweep`
- `graphite-tui/tests/widgets.rs::pane_chrome_snapshot_and_colors`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::pane_chrome_matches_the_ratatui_snapshots`
