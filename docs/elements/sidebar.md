# Sidebar

A column listing spaces and their tabs as an indented tree, with status dots, mail and needs-you badges, a scroll thumb and three footer actions.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::SidebarLayout`, `graphite_core::SidebarRow`, `graphite_core::SidebarHit`, `graphite_core::SidebarHeaderLayout`, `graphite_core::SidebarView`, `graphite_core::SidebarItem`, `graphite_core::SidebarRowParts`, `graphite_core::SidebarRowSpacing`, `graphite_core::SidebarBadge`, `graphite_core::SidebarTarget`, `graphite_core::SidebarState`, `graphite_core::SidebarControl`, `graphite_core::NamedSidebarControl`, `graphite_core::SidebarRequest`, `graphite_core::SidebarKey`, `graphite_core::SidebarOutcome`, `graphite_tui::Sidebar`, `graphite_lunatui::Sidebar`, `graphite_lunatui::SidebarIds` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/sidebar.rs`, `src/sidebar_agent.rs`, `graphite-tui/src/sidebar.rs`, `graphite-lunatui/src/sidebar.rs`, `graphite-tui/src/layout.rs` (`sidebar_cell_view`, `SIDEBAR_CELLS`), `graphite-lunatui/src/layout.rs` (`sidebar_cell_view`, `SIDEBAR_CELLS`) |
| Role | `tree` for the list, `list_item` for each row, `button` for each footer action |
| Agent actions | focus, select, switch tab, expand, read state |
| State | The host keeps the rows, which one is selected and hovered, which spaces are open, and the scroll offset, and a `SidebarState` with the focused control. |
| Checked at | 0.1.8 |

## When to use

Use it for a full view of a window's spaces and tabs, with their activity, when there is room for a column. For one row of spaces, use the [side rail](side-rail.md). For the tabs of one space across the top, use the [tabs bar](tabs-bar.md).

## Quick start

```rust
use graphite_core::{
    sidebar_click, sidebar_layout, sidebar_request, sidebar_target, Dot, Rect as PxRect, RowRef,
    SidebarIntent, SidebarRequest, SidebarRow, SidebarState, SidebarTarget, DARK,
};
use graphite_tui::{sidebar_cell_view, Sidebar, CELL_H, CELL_W};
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

// The rows as the widget draws them, for hit tests: a click on the third row is on "review".
let view = sidebar_cell_view(&layout, &rows);
let slot = view.items[2].slot;
let target = sidebar_target(&view, slot.x + slot.w / 2, slot.y + slot.h / 2);
assert_eq!(target, Some(SidebarTarget::Row { index: 2, chevron: false }));

// An agent selects the same row by its label and gets what the click gives.
let state = SidebarState::default();
let by_click = sidebar_click(&view, state, target);
let by_name = sidebar_request(&view, state, SidebarRequest::SelectRow(RowRef::Label("review")));
assert_eq!(by_name, Ok(by_click));
assert_eq!(by_click.intent, Some(SidebarIntent::Select(2)));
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

`sidebar_view(metrics, scale_milli, spacing, layout, rows)` builds a `SidebarView` from a layout and the host's full list of rows, for hit tests and agents. `sidebar_cell_view(layout, rows)` in each widget crate builds it as `Sidebar` draws it, with `CellMetrics` and `SIDEBAR_CELLS`. A `SidebarRowSpacing` sets the `pad` before the chevron and after the badge, the `indent` for each level of depth, the `mark` room for the chevron and again for the dot, and the `gap` between the label and the badge. `SIDEBAR_CELLS` is one cell of padding and gap and two cells of indent and mark. Text is measured at `SIDEBAR_TEXT` pixels, scaled.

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

`sidebar_row_parts(metrics, scale_milli, spacing, slot, row)` places the parts of one row and returns a `SidebarRowParts`. The `chevron` of a space row and the `dot` of a tab row each start at their mark and are cut at the row's end, or `None` when they start past it. The `label` is the room from after the marks to the badge. The `badge` is the part of the badge that shows, right-aligned before the end padding and never starting before the label. `clipped` says the label is wider than its room, so it is drawn cut short. Both widgets draw each row from these parts.

`SidebarBadge::of` gives a row's badge: `SidebarBadge::NeedsYou` when its needs-you count is set, else `SidebarBadge::Mail`. `SidebarBadge::text` writes it as a `BadgeText` without allocating, and `BadgeText::as_str` reads it.

`SidebarView` keeps the `layout`, every row the host passed in `rows` with its full label, and the `items` that show. Each `SidebarItem` has the row's `index` in the full list, its `slot` and its `parts`. `above` and `below` count the rows scrolled out of the list. `SidebarView::item` finds the item of a row by index, and `SidebarView::actions` gives the footer actions that show: those with room that start inside the column.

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

`sidebar_target(view, px, py)` resolves a point to a `SidebarTarget` with the row's index in the full list, so the host does not add `first_row`: `SidebarTarget::Thumb` first, then `SidebarTarget::Row` with its `index` and whether the point is on its `chevron`, then `SidebarTarget::Action`. The head, the footer padding, the list below the last row and anything off the column return `None`.

`sidebar_click(view, state, target)` turns that target into a `SidebarOutcome`: its `state`, the sidebar's next `SidebarState`, its `intent`, the `SidebarIntent` the host carries out, and its `scroll`, the offset to lay the next frame out with when the view should move.

| Press on | Focus after | `SidebarIntent` |
|---|---|---|
| A space row's chevron | that `SidebarControl::Row` | `SidebarIntent::SetOpen` with its index, flipped |
| The rest of a row | that `SidebarControl::Row` | `SidebarIntent::Select` with its index |
| A footer action | that `SidebarControl::Action` | `SidebarIntent::Press` with its index |
| The thumb or anywhere else | unchanged | none; the host drags the thumb |

`sidebar_key(view, state, key)` does the same from the keyboard. The host maps its own keys to a `SidebarKey`. `SidebarKey::Next` and `SidebarKey::Previous` move focus through every row, shown or scrolled out, then the footer actions, wrapping at either end. `SidebarKey::First` and `SidebarKey::Last` jump to the ends. Moving focus onto a row scrolled out asks for the `scroll` that shows it, and never selects. `SidebarKey::Open` and `SidebarKey::Close` open or close the focused space row, and do nothing on a tab row or a space already that way. `SidebarKey::Activate` selects the focused row or runs the focused action. With nothing to focus, every key changes nothing.

`SidebarState` holds `focus`, a `SidebarControl`: `SidebarControl::List`, `SidebarControl::Row` or `SidebarControl::Action`. `SidebarControl::role` gives its `SidebarRole`, `SidebarControl::rect` where it is drawn, and `SidebarControl::exists` whether it can take focus: the list, any row, and an action that shows. `SidebarState::fit` moves a focus the view no longer has onto the last row, or clears it when there are none; a row scrolled out keeps its focus. Every function fits the state first, so the host can keep it across frames.

The host owns the rows, the selection, which spaces are open and the scroll offset. Each frame it builds the rows, lays the column out with its scroll, and draws. It carries out the intent, and lays the next frame out with `scroll` when an outcome has one.

## Named control and agent

`sidebar_controls(view, state)` lists every control the view shows as a `NamedSidebarControl`, in reading order: the list when it has room, each visible row, then each footer action that shows. Each has its `control`, its `role` (`SidebarRole::Tree`, `SidebarRole::ListItem` or `SidebarRole::Button`; `SidebarRole::name` gives `tree`, `list_item` or `button`, as lunatui names them), its `name`, its `rect`, a row's `depth`, whether a space row is `open`, a row's `badge`, and whether it is `selected`, `focused` and `clipped`. The list is named `SIDEBAR_LIST_NAME`, `Workspace`; a row by its full label even when it is drawn cut short; and an action by `SIDEBAR_ACTION_NAMES`: `New tab`, `New space` and `Commands`.

`sidebar_request(view, state, request)` takes a `SidebarRequest` and returns the same `SidebarOutcome` as the press or key that does the same thing, or a `SidebarRequestError`. A row is named by a `RowRef`: `RowRef::Index`, its index in the full list, or `RowRef::Label`, its full label matched exactly. `find_row` resolves it, and reaches rows scrolled out of view too: a request on one asks for the scroll that shows it. A label several rows share gives `SidebarRequestError::Ambiguous` with their count, opening or closing a tab row gives `SidebarRequestError::NoChildren`, and anything else not there gives `SidebarRequestError::NotFound`.

| Action | How | Gap |
|---|---|---|
| focus | `SidebarRequest::Focus` with a `SidebarControl`, or `SidebarRequest::FocusRow`; `SidebarKey::Next`, `SidebarKey::Previous`, `SidebarKey::First` and `SidebarKey::Last` from the keyboard. `focused` in `sidebar_controls` says which control has it. | The widgets do not draw focus yet, so a person using keys cannot see it. |
| select | `SidebarRequest::SelectRow` returns `SidebarIntent::Select`, as a press on the row does; the host sets `SidebarRow::selected`. `selected` in `sidebar_controls` reads it back. | none |
| switch tab | Selecting a tab row: `SidebarRequest::SelectRow` by index or label, even for a row scrolled out of view. `SidebarRequest::Press` runs a footer action, such as `+ New tab`. | none |
| expand | `SidebarRequest::Toggle` flips a space row, as a press on its chevron does, and `SidebarRequest::SetOpen` sets it; both return `SidebarIntent::SetOpen`. `open` in `sidebar_controls` reads it back. `SidebarRequest::Scroll` scrolls the list, stopping at either end, and does nothing when no row fits. | The collapse toggle and the arrangement buttons are drawn by the host, which names them itself; `sidebar_hit` still resolves them. |
| read state | `sidebar_controls` gives each control's role, full name, rectangle, depth, open state, badge, selection, focus and clipping, and `SidebarView::above` and `SidebarView::below` count the rows scrolled out. | none |

In `graphite-lunatui`, `Sidebar::controls(ids, state)` registers these controls with lunatui when the frame's `RenderCx` has a hit map. The list is a lunatui tree with its scroll position. Each visible row is a list item with `selected`, a space row's open state as its checked state, and its badge text as its value. Each footer action is a button. Drawing does not change. A `SidebarIds` built with `SidebarIds::new(first)` gives each control its `HitId`: `SidebarIds::id` maps a control to its id and `SidebarIds::control` maps it back. To read focus, the host passes the focused control's id to `Agent::snapshot`. When a lunatui agent acts, the host takes the request, finds the control with `SidebarIds::control`, and passes `sidebar_request(control, action)` from `graphite_lunatui` to the core `sidebar_request`. That gives the same outcome as the press:

| Control | Lunatui action | Request |
|---|---|---|
| any | `Focus` | `SidebarRequest::Focus` |
| a row | `Select` or `Activate` | `SidebarRequest::SelectRow` |
| a space row | `Toggle` | `SidebarRequest::Toggle` |
| a footer action | `Activate` | `SidebarRequest::Press` |
| the list | `Scroll` | `SidebarRequest::Scroll` |

Lunatui refuses `Toggle` on a tab row. `Toggle` on the tree and moving a row return `None`; the host handles those. The Ratatui widget has no named-control registry, so its hosts read `sidebar_controls` directly.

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
| A row with both mail and needs-you counts | Only the needs-you badge shows, and any count fits its text. | `badges_prefer_needs_you_and_fit_any_count` |
| The parts of a row | The chevron, dot, label and badge land where the spacing puts them, and a label too wide for its room is `clipped`. | `row_parts_place_the_marks_label_and_badge` |
| A row narrower than its parts | The badge is cut at the end padding, then left out; a mark that starts at or past the end is `None`; an absurd depth does not panic. | `row_parts_cut_the_label_and_badge_at_the_row_end` |
| Rows scrolled out | The view keeps every row and counts those above and below the list, at every scroll and with no room for rows. | `sidebar_view_keeps_every_row_and_counts_rows_scrolled_out` |
| A short column | Only the footer actions that start inside it show. | `sidebar_view_shows_only_the_actions_that_start_in_the_column` |
| The target hit test | The thumb wins, then rows with their chevrons, then actions; the head, padding and empty list hit nothing. | `sidebar_target_finds_the_thumb_rows_chevrons_and_actions` |
| The parts and the drawing | At many widths and scrolls, each row's chevron, dot, badge and label are where the parts say, and a clipped label is drawn cut. | `sidebar_cell_view_matches_what_the_widget_draws` |
| The named controls | The list, every shown row and the actions are listed with their role, full name, rectangle and state. | `controls_name_the_list_every_shown_row_and_the_actions` |
| A clipped row | It keeps its full name; rows scrolled out are counted and not listed. | `a_clipped_row_keeps_its_full_name_and_scrolled_out_rows_are_counted` |
| Selecting a row | A press, the keys and a request by index or label give the same state and intent. | `selecting_a_row_by_click_key_and_request_reach_the_same_state` |
| Opening and closing a space | A press on the chevron, the keys and both requests agree; a tab row has no children. | `opening_and_closing_a_space_by_chevron_key_and_request_reach_the_same_state` |
| A footer action | A press, the keys and a request agree; an action with no room is not there. | `pressing_a_footer_action_by_click_key_and_request_reach_the_same_state` |
| Moving focus | The keys walk every row and the actions, wrap at both ends, and ask for the scroll that shows a row. | `keys_walk_every_row_and_scroll_the_focus_into_view` |
| Requests on rows scrolled out | They work and ask for the scroll; once the host scrolls, a press gives the same state; missing and shared labels are refused. | `requests_reach_rows_scrolled_out_and_name_missing_and_ambiguous_rows` |
| Scroll requests | They move the view and stop at either end, where the layout stops. | `scroll_requests_move_the_view_and_stop_at_the_ends` |
| A list with no room for a row | Scroll requests ask for no scroll and keep the focus. | `scroll_requests_do_nothing_when_no_row_fits` |
| Rows go away under the focus | Focus moves to the last row, or clears; a row scrolled out keeps it. | `focus_follows_the_view_when_rows_go_away` |
| A lunatui agent reads the sidebar | `Agent::snapshot` lists the tree, rows and actions with their roles, names, open state, badges and the scroll position, in the core's order. | `snapshot_lists_the_tree_rows_and_actions_with_their_roles_names_and_state` |
| Registering controls | The drawn cells are the same with and without registration, and nothing registers unless asked. | `registering_sidebar_controls_does_not_change_the_drawing` |
| A lunatui agent acts | Selecting, toggling and pressing give what a press on the same cell gives; the hit map picks the same id there. | `an_agent_selects_toggles_and_presses_as_presses_do` |
| A lunatui agent moves focus | `Focus` on a row moves focus there, and the next snapshot shows it. | `an_agent_moves_focus_and_reads_it_back` |
| A lunatui agent scrolls | `Scroll` on the tree moves the view so a row scrolled out can be selected by name. | `an_agent_scrolls_the_tree_to_reach_rows_scrolled_out` |
| A clipped row, through lunatui | It registers under its full name. | `a_clipped_row_keeps_its_full_name` |
| Actions the sidebar does not take | Lunatui refuses `Toggle` on a tab row; `Toggle` on the tree and moving a row map to no request. | `sidebar_actions_the_sidebar_does_not_take_are_refused_or_left_to_the_host` |
| Hit ids | Every control maps to its id and back; an id that would overflow is `None`. | `sidebar_ids_map_to_controls_and_back` |
| A short column, through lunatui | Only the actions inside it register, as the core lists them. | `only_the_actions_inside_the_column_are_registered` |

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
- `src/sidebar.rs::row_parts_place_the_marks_label_and_badge`
- `src/sidebar.rs::row_parts_cut_the_label_and_badge_at_the_row_end`
- `src/sidebar.rs::badges_prefer_needs_you_and_fit_any_count`
- `src/sidebar.rs::sidebar_view_keeps_every_row_and_counts_rows_scrolled_out`
- `src/sidebar.rs::sidebar_view_shows_only_the_actions_that_start_in_the_column`
- `src/sidebar.rs::sidebar_target_finds_the_thumb_rows_chevrons_and_actions`
- `src/sidebar_agent.rs::controls_name_the_list_every_shown_row_and_the_actions`
- `src/sidebar_agent.rs::a_clipped_row_keeps_its_full_name_and_scrolled_out_rows_are_counted`
- `src/sidebar_agent.rs::selecting_a_row_by_click_key_and_request_reach_the_same_state`
- `src/sidebar_agent.rs::opening_and_closing_a_space_by_chevron_key_and_request_reach_the_same_state`
- `src/sidebar_agent.rs::pressing_a_footer_action_by_click_key_and_request_reach_the_same_state`
- `src/sidebar_agent.rs::keys_walk_every_row_and_scroll_the_focus_into_view`
- `src/sidebar_agent.rs::requests_reach_rows_scrolled_out_and_name_missing_and_ambiguous_rows`
- `src/sidebar_agent.rs::scroll_requests_move_the_view_and_stop_at_the_ends`
- `src/sidebar_agent.rs::scroll_requests_do_nothing_when_no_row_fits`
- `src/sidebar_agent.rs::focus_follows_the_view_when_rows_go_away`
- `graphite-tui/tests/widgets.rs::sidebar_snapshot_and_colors`
- `graphite-tui/tests/widgets.rs::sidebar_cell_view_matches_what_the_widget_draws`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::sidebar_matches_the_ratatui_snapshot`
- `graphite-lunatui/tests/sidebar_agent.rs::snapshot_lists_the_tree_rows_and_actions_with_their_roles_names_and_state`
- `graphite-lunatui/tests/sidebar_agent.rs::registering_sidebar_controls_does_not_change_the_drawing`
- `graphite-lunatui/tests/sidebar_agent.rs::an_agent_selects_toggles_and_presses_as_presses_do`
- `graphite-lunatui/tests/sidebar_agent.rs::an_agent_moves_focus_and_reads_it_back`
- `graphite-lunatui/tests/sidebar_agent.rs::an_agent_scrolls_the_tree_to_reach_rows_scrolled_out`
- `graphite-lunatui/tests/sidebar_agent.rs::a_clipped_row_keeps_its_full_name`
- `graphite-lunatui/tests/sidebar_agent.rs::sidebar_actions_the_sidebar_does_not_take_are_refused_or_left_to_the_host`
- `graphite-lunatui/tests/sidebar_agent.rs::sidebar_ids_map_to_controls_and_back`
- `graphite-lunatui/tests/sidebar_agent.rs::only_the_actions_inside_the_column_are_registered`
