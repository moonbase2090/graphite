# Sidebar

A column listing spaces and their tabs as an indented tree, with status dots, mail and needs-you badges, a scroll thumb and three footer actions.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::SidebarLayout`, `graphite_core::SidebarRow`, `graphite_core::SidebarHit`, `graphite_core::SidebarHeaderLayout`, `graphite_tui::Sidebar`, `graphite_lunatui::Sidebar` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/sidebar.rs`, `graphite-tui/src/sidebar.rs`, `graphite-lunatui/src/sidebar.rs` |
| Role | none |
| Agent actions | none |
| State | The host keeps the rows, which one is selected and hovered, which spaces are open, and the scroll offset. |
| Checked at | 0.1.8 |

## When to use

Use it for a full view of a window's spaces and tabs, with their activity, when there is room for a column. For one row of spaces, use the [side rail](side-rail.md). For the tabs of one space across the top, use the [tabs bar](tabs-bar.md).

## Quick start

```rust
use graphite_core::{
    sidebar_hit, sidebar_layout, sidebar_toggle_rect, Dot, Rect as PxRect, SidebarHit, SidebarRow,
    DARK,
};
use graphite_tui::{Sidebar, CELL_H, CELL_W};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

let row = |label, depth, selected| SidebarRow {
    slot: PxRect::new(0, 0, 0, 0),
    depth,
    chevron: (depth == 0).then_some(true),
    dot: (depth > 0).then_some(Dot::Idle),
    label,
    mail: 0,
    needs_you: 0,
    selected,
    hovered: false,
};
let rows = [row("main", 0, false), row("build", 1, true), row("review", 1, false)];
let layout = sidebar_layout(1000, PxRect::new(0, 0, 32 * CELL_W, 14 * CELL_H), rows.len(), 0);
let area = Rect::new(0, 0, 32, 14);
let mut buf = Buffer::empty(area);
Sidebar::new(&layout, &rows, &DARK).render(area, &mut buf);

// Resolve a click on the third row. This sidebar has no header arrangement buttons on screen.
let toggle = sidebar_toggle_rect(1000, layout.column, layout.head, false);
let none = [PxRect::new(0, 0, 0, 0); 3];
let slot = layout.rows[2];
let hit = sidebar_hit(&layout.rows, &layout.actions, &none, layout.thumb, toggle, slot.x + 8, slot.y + 8);
assert_eq!(hit, Some(SidebarHit::Row(2)));
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `sidebar_layout(scale_milli, column, row_count, scroll)` | required | Lays out the column: head, list, visible row slots, thumb and footer. `scroll` is clamped to the last page. |
| `Sidebar::new(layout, rows, tokens)` | required | The widget. `rows` is the full list; the layout's `first_row` picks the visible slice. |
| `SidebarRow::slot` | required | The row's rectangle, for a host that draws rows itself; the widget uses the layout's slots. |
| `SidebarRow::depth` | required | The tree depth; each level indents two columns. |
| `SidebarRow::chevron` | required: `None` draws none | `Some(true)` draws `▾` for an open space, `Some(false)` draws `▸` for a closed one. |
| `SidebarRow::dot` | required: `None` draws none | The status dot of a tab row. |
| `SidebarRow::label` | required | The row's text. |
| `SidebarRow::mail` | required: 0 hides it | The mail count badge. |
| `SidebarRow::needs_you` | required: 0 hides it | The needs-you count badge, shown instead of mail when both are set. |
| `SidebarRow::selected` | required | Marks the selected row. |
| `SidebarRow::hovered` | required | Marks the row under the pointer. |

The footer actions are fixed, in `SIDEBAR_ACTIONS` order: `+ New tab`, `+ New space` and `Commands`. The arrangement controls are fixed too, in `SIDEBAR_ARRANGE` order: `Single`, `Split` and `Grid`.

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Column | Text on the bar fill. | `bar`, `text` |
| Head | `Workspace` in strong text, over a one-row rule. | `text_strong`, `bar_line` |
| Row | Tab text on the bar fill, indented by depth, with its chevron in muted text and its dot. | `tab_text`, `muted` |
| Selected row | Strong text on the active-tab fill. | `tab_active`, `text_strong` |
| Hovered row | The hover fill, when the row is not selected. | `tab_hover` |
| Status dot | The dot's own color. | `attention`, `working`, `unseen`, `idle` |
| Needs-you badge | `N needs you`, right-aligned, in the attention color. | `attention` |
| Mail badge | `N mail`, right-aligned, in the unseen-text color. | `unseen_text` |
| Scroll thumb | A solid bar at the right edge of the list. | `separator` |
| Footer | A one-row rule, then the three actions in muted text. | `status_line`, `muted` |

Labels and badges use the readable ink for their fill, as `text_ink` picks it. The host sets every row state; the widget keeps none.

## Layout

The head is `TABS_BAR_H` high, so it lines up with the tabs bar. The footer is three 30-pixel action slots with 8 pixels of padding above. The list fills the height between them, in 24-pixel rows. `SidebarLayout::rows` holds only the slots that fit whole; `first_row` is the absolute index of the first one. When the rows overflow the list, `thumb` is a 6-pixel-wide bar at least 24 pixels high, placed by the scroll offset; otherwise it is `None`.

`SidebarLayout` holds the whole `column`, the `head`, the `list` viewport, the visible `rows`, the `thumb`, the `foot` region, the three footer `actions` and `first_row`.

The label is cut before the badge; a long label never covers it. Every length scales with `scale_milli`.

`sidebar_header_layout(scale_milli, span)` lays out the header above the panes when the sidebar is shown: `SidebarHeaderLayout` has the full `span`, the `crumb` region on the left, the arrangement `track` on the right, and its three `buttons` of equal width. `sidebar_toggle_rect(scale_milli, column, head, dock_right)` places the collapse and expand toggle in the head, at its right end, or its left end when the sidebar is docked on the right. The widgets draw neither; the host does.

## Input and state

`sidebar_hit(rows, actions, arrange, thumb, toggle, px, py)` resolves a pixel to a `SidebarHit`, checking in this order:

| `SidebarHit` | Where |
|---|---|
| `SidebarHit::Thumb` | The scroll thumb. |
| `SidebarHit::Toggle` | The collapse and expand toggle. |
| `SidebarHit::Row` | A visible row slot, by its index in `SidebarLayout::rows`. |
| `SidebarHit::Action` | A footer action, by its index in `SIDEBAR_ACTIONS`. |
| `SidebarHit::Arrange` | An arrangement button, by its index in `SIDEBAR_ARRANGE`. |

A `Row` index counts visible slots; add `first_row` for the absolute row. `sidebar_rows_in_view(rows, layout)` pairs each visible row with its absolute index and slot. `sidebar_max_scroll(scale_milli, column_h, row_count)` returns the last scroll offset, for a host clamping a scroll or drag.

The host owns the rows, the selection, which spaces are open and the scroll offset. Each frame it builds the rows, lays the column out with its scroll, and draws.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The sidebar takes no keyboard focus; the host decides where focus goes. | There is no focus state or focus ring for a row. |
| select | The host sets `SidebarRow::selected`; a point on a row resolves to `SidebarHit::Row`. | No select request by label or index; an agent needs the row's slot from the layout. |
| switch tab | A tab row resolves to `SidebarHit::Row`; the host switches to that tab. | Same as select: no switch request, only a point to resolve. |
| expand | The host flips a space row's `chevron`; the toggle resolves to `SidebarHit::Toggle` for the whole sidebar. | No expand request; whether a space is open is only the chevron the host passed in. |
| read state | The host's rows give each label, depth, dot, badge counts and selection; `first_row` and `rows` say which are visible. | The widget does not report rows cut off by the list or labels cut short by a badge. |

The widgets report no accessibility role and register no named control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| The column's parts | It splits into head, list and three footer actions. | `sidebar_panel_splits_title_list_and_three_actions` |
| A scroll past the end, and rows that overflow | The scroll clamps to the last page and the thumb appears, at least its minimum height. | `sidebar_scroll_clamps_and_thumbs_overflow` |
| A scrolled list | `sidebar_rows_in_view` pairs the right absolute rows with the visible slots. | `sidebar_rows_in_view_follow_scrolled_layout_slots` |
| The header | The arrangement buttons sit right of the breadcrumb. | `sidebar_header_puts_buttons_right_of_crumb` |
| The arrangement control | It is a fixed track of three equal segments. | `arrange_control_is_a_fixed_track_of_equal_segments` |
| Overlapping targets | The thumb wins, then the toggle, then rows, then actions and buttons. | `sidebar_hit_prefers_thumb_then_rows_then_buttons` |
| A narrow column or short head | The toggle stays inside both. | `sidebar_toggle_clips_to_header_and_column_bounds` |
| The last scroll offset | It is the offset of the last full page. | `sidebar_max_scroll_is_the_last_page_offset` |
| Rendering | The Ratatui widget matches the committed snapshot, with the selected fill from the tokens. | `sidebar_snapshot_and_colors` |
| The lunatui widget | It draws the same cells and colors as the Ratatui one. | `sidebar_matches_the_ratatui_snapshot` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| A row with both mail and needs-you counts | Only the needs-you badge shows. | no test yet |

## Related

- [Tabs bar](tabs-bar.md)
- [Side rail](side-rail.md)
- [Status dot](status-dot.md) and [badge](badge.md), the same dot and count as separate widgets.
- [Index](README.md)

## Verified by

- `src/sidebar.rs::sidebar_panel_splits_title_list_and_three_actions`
- `src/sidebar.rs::sidebar_scroll_clamps_and_thumbs_overflow`
- `src/sidebar.rs::sidebar_rows_in_view_follow_scrolled_layout_slots`
- `src/sidebar.rs::sidebar_header_puts_buttons_right_of_crumb`
- `src/sidebar.rs::arrange_control_is_a_fixed_track_of_equal_segments`
- `src/sidebar.rs::sidebar_hit_prefers_thumb_then_rows_then_buttons`
- `src/sidebar.rs::sidebar_toggle_clips_to_header_and_column_bounds`
- `src/sidebar.rs::sidebar_max_scroll_is_the_last_page_offset`
- `graphite-tui/tests/widgets.rs::sidebar_snapshot_and_colors`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::sidebar_matches_the_ratatui_snapshot`
