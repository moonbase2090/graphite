# Side rail

A one-row strip of space chips, the current space marked with a dot, followed by a `+ New space` button.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::RailLayout`, `graphite_core::RailChip`, `graphite_core::RailHit`, `graphite_core::RailSpacing`, `graphite_core::RailState`, `graphite_core::RailControl`, `graphite_core::NamedRailControl`, `graphite_core::RailRequest`, `graphite_core::RailKey`, `graphite_core::RailOutcome`, `graphite_tui::SideRail`, `graphite_lunatui::SideRail`, `graphite_lunatui::SideRailIds` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/side_rail.rs`, `src/side_rail_agent.rs`, `graphite-tui/src/side_rail.rs`, `graphite-lunatui/src/side_rail.rs`, `graphite-tui/src/layout.rs` (`side_rail_layout`, `RAIL_CELLS`), `graphite-lunatui/src/layout.rs` (`side_rail_layout`, `RAIL_CELLS`) |
| Role | `tab` for each space chip, `button` for each close mark and `+ New space` |
| Agent actions | focus, select, switch tab, read state |
| State | The host keeps the space labels and the index of the current one, and a `RailState` with the focused control. |
| Checked at | 0.1.8 |

## When to use

Use it to show the spaces of a window and switch between them in one row. For the tabs of the current space, use the [tabs bar](tabs-bar.md). For spaces and tabs together as a tree with badges, use the [sidebar](sidebar.md).

## Quick start

```rust
use graphite_core::{rail_click, rail_hit, rail_request, RailHit, RailIntent, RailRequest, RailState, SpaceRef, DARK};
use graphite_tui::{side_rail_layout, SideRail, CELL_H, CELL_W};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

let labels = ["main", "docs", "notes"];
let area = Rect::new(0, 0, 60, 2);
let mut buf = Buffer::empty(area);
SideRail::new(&labels, 0, &DARK).render(area, &mut buf);

// The same layout the widget draws, for hit tests: a click on cell (12, 1) is on "docs".
let layout = side_rail_layout(60, 2, &labels, 0);
let hit = rail_hit(&layout, 12 * CELL_W + CELL_W / 2, CELL_H + CELL_H / 2);
assert_eq!(hit, Some(RailHit::Chip { index: 1, close: false }));

// An agent switches to the same space by its label and gets what the click gives.
let by_click = rail_click(&layout, RailState::default(), hit);
let by_name = rail_request(&layout, RailRequest::SelectSpace(SpaceRef::Label("docs")));
assert_eq!(by_name, Ok(by_click));
assert_eq!(by_click.intent, Some(RailIntent::SelectSpace(1)));
```

## Construction

| Item | Default | Effect |
|---|---|---|
| `SideRail::new(labels, current, tokens)` | required | The widget. It keeps references and draws on `render`. |
| `labels` | required | The space labels, in display order. |
| `current` | required | The index into `labels` of the current space. An index past the end marks none. |
| `tokens` | required | The colors. |

`rail_layout(metrics, scale_milli, spacing, rail, labels, current)` lays the rail out in pixels for any renderer and returns a `RailLayout`. `rail_walk` takes the same inputs plus a `visit` callback: it calls it with each `RailChip` without allocating and returns the `+ New space` rectangle, and the widgets draw from it. A `RailSpacing` sets the `pad` before the first chip, the `gap` after each chip, and a `snap` that rounds every width down to a multiple of it. `RailSpacing::design` gives a pixel host's 10 and 4 design pixels with no rounding. `RAIL_CELLS` in each widget crate is one cell of each, so every part lands on whole cells. `side_rail_layout(cols, rows, labels, current)` in each widget crate lays the rail out in `cols` by `rows` cells with it, as `SideRail` draws it.

The core functions measure the parts in design pixels:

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

The chips sit on the middle row of the area, one column in from the left, one column apart. A chip is as wide as `rail_chip_width` returns, in whole cells. An empty area draws nothing.

`RailLayout` has the whole `rail`, every label as the host gave it in `labels` (shown or not), and the `chips` that start inside the rail. Each `RailChip` has its `index`, its `slot`, the part of the chip inside the rail at the rail's full height, its `close` target (the last `rail_close_width` pixels, or `None` when the edge cuts it off), whether it is `current`, and whether it is `clipped` by the edge. `dropped` counts the spaces whose chips start past the edge. `plus` is the `+ New space` button, or `None` when it does not fit after every chip. A chip that does not fit still takes its room, so the button shows only when every chip fits.

## Input and state

`rail_hit(layout, px, py)` resolves a point to a `RailHit`: `RailHit::Chip` with the space's `index` and whether the point is on its `close` target, or `RailHit::NewSpace`. The gaps, the padding, the empty end and anything off the rail return `None`.

`rail_click(layout, state, hit)` turns that hit into a `RailOutcome`: its `state`, the rail's next `RailState`, and its `intent`, the `RailIntent` the host carries out.

| Press on | `RailState` after | `RailIntent` |
|---|---|---|
| A space chip | focus on `RailControl::Space` | `RailIntent::SelectSpace` with its index |
| A close mark | focus on that `RailControl::Space` | `RailIntent::CloseSpace` with its index |
| `+ New space` | focus on `RailControl::NewSpace` | `RailIntent::NewSpace` |
| Anywhere else | unchanged | none |

`rail_key(layout, state, key)` does the same from the keyboard. The host maps its own keys to a `RailKey`. `RailKey::Next` and `RailKey::Previous` move focus through the shown chips and `+ New space`, wrapping at either end, and `RailKey::First` and `RailKey::Last` jump to the ends. `RailKey::Activate` presses the focused control as a click does. `RailKey::Close` closes the focused space, even when the edge cuts off its close mark. Moving focus never switches spaces. With nothing shown, every key changes nothing.

`RailState` holds `focus`, a `RailControl`: `RailControl::Space`, `RailControl::CloseSpace` or `RailControl::NewSpace`. `RailState::fit` moves a focus the layout no longer shows onto one it does: a cut-off close mark to its chip, anything else to the last shown chip, or to `+ New space` when no chip is shown. Every function fits the state first, so the host can keep it across a relayout. `RailControl::role` gives a control's `RailRole` and `RailControl::rect` where it is drawn.

The host owns the labels and the current index, and switches spaces on its own.

## Named control and agent

`rail_controls(layout, state)` lists every control the layout shows as a `NamedRailControl`, in reading order: each chip, then its close mark when the edge does not cut it off, then `+ New space` when it fits. Each has its `control`, its `role` (`RailRole::Tab` or `RailRole::Button`; `RailRole::name` gives `tab` or `button`, as lunatui names them), its `name`, its `rect`, and whether it is `selected` (the current space), `focused` and `clipped`. The name is the full label even when the edge cuts the chip short: the space label, `Close` and the label for a close mark, and `New space`.

`rail_request(layout, request)` takes a `RailRequest` and returns the same `RailOutcome` as the press or key that does the same thing, or a `RailRequestError`. It needs no state, because every request either sets the focus or fails. A space is named by a `SpaceRef`: `SpaceRef::Index`, its position, or `SpaceRef::Label`, its full label matched exactly. Labels of dropped spaces are matched too, so `find_space` can tell them apart. A label several spaces share gives `RailRequestError::Ambiguous` with their count, a space whose chip starts past the edge gives `RailRequestError::Dropped`, and anything else not shown gives `RailRequestError::NotFound`.

| Action | How | Gap |
|---|---|---|
| focus | `RailRequest::Focus` with a `RailControl`, or `RailRequest::FocusSpace`; `RailKey::Next`, `RailKey::Previous`, `RailKey::First` and `RailKey::Last` from the keyboard. `focused` in `rail_controls` says which control has it. | The widgets do not draw focus yet, so a person using keys cannot see it. |
| select | `RailRequest::SelectSpace` returns `RailIntent::SelectSpace`, as a click on the chip does; the host passes the new `current`. `selected` in `rail_controls` reads it back. | none |
| switch tab | The rail switches spaces, not tabs: `RailRequest::SelectSpace` by index or label. `RailRequest::CloseSpace` and `RailRequest::NewSpace` press the other controls; the host then shows that space's tabs in the [tabs bar](tabs-bar.md). | A space whose chip starts past the edge answers `RailRequestError::Dropped`; the host's own commands reach it. |
| expand | Nothing in the rail expands. | none |
| read state | `rail_controls` gives each control's role, full name, rectangle, selection, focus and clipping, and `RailLayout::dropped` counts the spaces left out. | none |

In `graphite-lunatui`, `SideRail::controls(ids, state)` registers these controls with lunatui when the frame's `RenderCx` has a hit map. Each gets its lunatui role, its name, its cells and `selected` for the current space. Drawing does not change. A `SideRailIds` built with `SideRailIds::new(first)` gives each control its `HitId`: `SideRailIds::id` maps a control to its id and `SideRailIds::control` maps it back. To read focus, the host passes the focused control's id to `Agent::snapshot`. When a lunatui agent acts, the host takes the request, finds the control with `SideRailIds::control`, and passes `side_rail_request(control, action)` to `rail_request`. That gives the same outcome as the press:

| Control | Lunatui action | Request |
|---|---|---|
| any | `Focus` | `RailRequest::Focus` |
| a space chip | `Select` | `RailRequest::SelectSpace` |
| a close mark | `Activate` | `RailRequest::CloseSpace` |
| `+ New space` | `Activate` | `RailRequest::NewSpace` |

Moving a space returns `None`; the host handles that. The Ratatui widget has no named-control registry, so its hosts read `rail_controls` directly.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Chip and button widths at 1x and 2x | They match the source geometry and double at 2x. | `side_column_geometry_matches_source_at_one_and_two_x` |
| A host measure of one pixel per character | The widths follow the injected measure. | `rail_widths_use_the_injected_one_cell_measurement` |
| Rendering | The Ratatui widget matches the committed snapshot, with the rail and current-chip fills from the tokens. | `side_rail_snapshot_and_colors` |
| The lunatui widget | It draws the same cells and colors as the Ratatui one. | `side_rail_matches_the_ratatui_snapshot` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| More spaces than fit | A chip that starts inside is cut at the edge and marked `clipped`, with its close mark gone when the edge reaches it; later chips are counted in `dropped`, and `+ New space` is left out. | `rail_layout_clips_and_drops_chips_at_the_edge` |
| The layout | Chips, close marks and `+ New space` land where the source geometry puts them. | `rail_layout_places_chips_close_marks_and_new_space` |
| Cell spacing | Every part lands on whole cells. | `cell_spacing_lands_every_part_on_whole_cells` |
| Walking and collecting | `rail_walk` visits the chips `rail_layout` collects, at every width. | `rail_walk_visits_what_rail_layout_collects` |
| The hit test | Chips, close marks and `+ New space` are found; gaps, padding and a cut-off close mark are not. | `rail_hit_finds_chips_close_marks_and_new_space` |
| The layout and the drawing | At many widths, each chip's cells, label, dot and `×`, and `+ New space`, are where the layout says. | `side_rail_layout_matches_what_the_widget_draws` |
| The named controls | Every shown part is listed with its role, its full label, its rectangle and its state. | `controls_name_every_shown_part_with_its_role_and_full_label` |
| A clipped chip | It keeps its full name; dropped spaces answer `RailRequestError::Dropped` by index and by label. | `a_clipped_chip_keeps_its_full_name_and_dropped_spaces_are_counted` |
| Switching spaces | A click, the keys and a request by index or label give the same state and intent. | `switching_spaces_by_click_key_and_request_reach_the_same_state` |
| Closing a space | A click on the close mark, `RailKey::Close` and a request give the same state and intent. | `closing_a_space_by_click_key_and_request_reach_the_same_state` |
| A clipped space's close mark is cut off | The key and the request still close it; the mark itself cannot be focused. | `a_clipped_space_closes_by_key_and_request_though_its_close_mark_is_cut_off` |
| `+ New space` | A click, the keys and a request agree; when it does not fit, a request answers `RailRequestError::NotFound`. | `new_space_by_click_key_and_request_reach_the_same_state` |
| Moving focus | The keys wrap at both ends and a request focuses by control or by label; moving focus never switches spaces. | `keys_and_focus_requests_move_focus_and_wrap` |
| Two spaces with one label | A request by that label answers `RailRequestError::Ambiguous`; the index still works. | `requests_name_missing_and_ambiguous_spaces` |
| A space closes under the focus | The next layout moves focus to the last chip, to `+ New space` when no chip is left, or clears it. | `focus_follows_the_layout_after_a_space_closes` |
| A lunatui agent reads the rail | `Agent::snapshot` lists every shown control with its role, full name, the current space and the focused control, in the core's order. | `snapshot_lists_every_rail_control_with_its_role_name_and_state` |
| Registering controls | The drawn cells are the same with and without registration, and nothing registers unless asked. | `registering_rail_controls_does_not_change_the_drawing` |
| A lunatui agent acts | Selecting, closing and creating spaces give what a press on the middle cell gives; the hit map picks the same id there. | `an_agent_switches_closes_and_creates_spaces_as_presses_do` |
| A lunatui agent moves focus | `Focus` on a chip moves focus there, and the next snapshot shows it focused. | `an_agent_moves_focus_and_reads_it_back` |
| Clipped and dropped spaces, through lunatui | A clipped chip registers under its full name; a dropped one is not registered and lunatui answers `NotFound`. | `a_clipped_space_keeps_its_full_name_and_dropped_ones_are_not_registered` |
| Actions the rail does not take | Lunatui refuses `Activate` on a chip; moving a space maps to no request. | `rail_actions_the_rail_does_not_take_are_refused_or_left_to_the_host` |
| Hit ids | Every control maps to its id and back; an id that would overflow is `None`. | `rail_ids_map_to_controls_and_back` |
| Every chip fits but `+ New space` does not | It is neither drawn nor registered. | `new_space_is_registered_only_when_it_fits_after_every_chip` |
| The current chip | Its close mark sits right after the label with no space between, as `main×`. | `side_rail_snapshot_and_colors` |

## Related

- [Tabs bar](tabs-bar.md)
- [Sidebar](sidebar.md)
- [Index](README.md)

## Verified by

- `src/side_rail.rs::side_column_geometry_matches_source_at_one_and_two_x`
- `src/side_rail.rs::rail_widths_use_the_injected_one_cell_measurement`
- `src/side_rail.rs::rail_layout_places_chips_close_marks_and_new_space`
- `src/side_rail.rs::rail_layout_clips_and_drops_chips_at_the_edge`
- `src/side_rail.rs::cell_spacing_lands_every_part_on_whole_cells`
- `src/side_rail.rs::rail_walk_visits_what_rail_layout_collects`
- `src/side_rail.rs::rail_hit_finds_chips_close_marks_and_new_space`
- `src/side_rail_agent.rs::controls_name_every_shown_part_with_its_role_and_full_label`
- `src/side_rail_agent.rs::a_clipped_chip_keeps_its_full_name_and_dropped_spaces_are_counted`
- `src/side_rail_agent.rs::switching_spaces_by_click_key_and_request_reach_the_same_state`
- `src/side_rail_agent.rs::closing_a_space_by_click_key_and_request_reach_the_same_state`
- `src/side_rail_agent.rs::a_clipped_space_closes_by_key_and_request_though_its_close_mark_is_cut_off`
- `src/side_rail_agent.rs::new_space_by_click_key_and_request_reach_the_same_state`
- `src/side_rail_agent.rs::keys_and_focus_requests_move_focus_and_wrap`
- `src/side_rail_agent.rs::requests_name_missing_and_ambiguous_spaces`
- `src/side_rail_agent.rs::focus_follows_the_layout_after_a_space_closes`
- `graphite-tui/tests/widgets.rs::side_rail_snapshot_and_colors`
- `graphite-tui/tests/widgets.rs::side_rail_layout_matches_what_the_widget_draws`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::side_rail_matches_the_ratatui_snapshot`
- `graphite-lunatui/tests/rail_agent.rs::snapshot_lists_every_rail_control_with_its_role_name_and_state`
- `graphite-lunatui/tests/rail_agent.rs::registering_rail_controls_does_not_change_the_drawing`
- `graphite-lunatui/tests/rail_agent.rs::an_agent_switches_closes_and_creates_spaces_as_presses_do`
- `graphite-lunatui/tests/rail_agent.rs::an_agent_moves_focus_and_reads_it_back`
- `graphite-lunatui/tests/rail_agent.rs::a_clipped_space_keeps_its_full_name_and_dropped_ones_are_not_registered`
- `graphite-lunatui/tests/rail_agent.rs::rail_actions_the_rail_does_not_take_are_refused_or_left_to_the_host`
- `graphite-lunatui/tests/rail_agent.rs::rail_ids_map_to_controls_and_back`
- `graphite-lunatui/tests/rail_agent.rs::new_space_is_registered_only_when_it_fits_after_every_chip`
