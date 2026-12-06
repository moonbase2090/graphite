# Tabs bar

The window's top bar: a space selector, one chip per tab with its status, a new-tab button and a command field, laid out once and hit-tested from the same layout.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::BarLayout`, `graphite_core::TabText`, `graphite_core::TabSlot`, `graphite_core::Dot`, `graphite_core::BarHit`, `graphite_core::DropTarget`, `graphite_core::BarState`, `graphite_core::BarControl`, `graphite_core::NamedBarControl`, `graphite_core::BarRequest`, `graphite_core::BarKey`, `graphite_core::BarOutcome`, `graphite_tui::TabsBar`, `graphite_lunatui::TabsBar`, `graphite_lunatui::TabsBarIds` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/tabs_bar.rs`, `src/tabs_bar_agent.rs`, `graphite-tui/src/tabs_bar.rs`, `graphite-lunatui/src/tabs_bar.rs`, `graphite-tui/src/layout.rs` (`tabs_bar_layout`), `graphite-lunatui/src/layout.rs` (`tabs_bar_layout`) |
| Role | `tab` for each chip, `combo_box` for the space selector, `button` for each close mark and the new-tab button, `text_input` for the command field |
| Agent actions | focus, select, switch tab, expand, read state |
| State | The host keeps the tabs, which one is selected, and the space label, and lays the bar out again when they change. It also keeps a `BarState`: the focused control and whether the space menu is open. |
| Checked at | 0.1.8 |

## When to use

Use it as the first row of a Graphite window, to show and switch the tabs of the current space. For the list of spaces, use the [side rail](side-rail.md); for a tree of spaces and tabs with badges, use the [sidebar](sidebar.md). A single tab-like pill outside the bar is a [chip](chip.md).

## Quick start

```rust
use graphite_core::{bar_hit, BarHit, Dot, TabText, DARK};
use graphite_tui::{tabs_bar_layout, TabsBar, CELL_H, CELL_W};
use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};

let tab = |label: &str, selected| TabText {
    label: label.into(),
    meta: None,
    dot: if selected { Dot::Working } else { Dot::Idle },
    attention: false,
    selected,
};
let tabs = [tab("build", true), tab("logs", false)];
let layout = tabs_bar_layout(100, "release", &tabs, "Ctrl K");
let area = Rect::new(0, 0, 100, 3);
let mut buf = Buffer::empty(area);
TabsBar::new(&layout, &DARK).render(area, &mut buf);

// A click on terminal cell (col, row) is hit-tested at the middle of that cell, in design pixels.
let chip = layout.tabs[1].chip;
let (col, row) = (chip.x / CELL_W + 2, chip.y / CELL_H + 1);
let hit = bar_hit(&layout, col * CELL_W + CELL_W / 2, row * CELL_H + CELL_H / 2, false);
assert_eq!(hit, Some(BarHit::Tab { index: 1, close: false }));

// An agent switches to the same tab by its label and gets what the click gives.
use graphite_core::{bar_click, bar_request, BarIntent, BarRequest, BarState, TabRef};
let by_click = bar_click(&layout, BarState::default(), hit);
let by_name = bar_request(&layout, BarState::default(), BarRequest::SelectTab(TabRef::Label("logs")));
assert_eq!(by_name, Ok(by_click));
assert_eq!(by_click.intent, Some(BarIntent::SelectTab(1)));
```

## Construction

`bar_layout` in `graphite-core` lays the bar out in design pixels for any renderer. `tabs_bar_layout` in each widget crate calls it with cell metrics, a scale of 1000 and a width of `cols` times `CELL_W`, so every part lands on whole cells. `TabsBar::new` takes the layout and the tokens; `render` draws it.

| Item | Default | Effect |
|---|---|---|
| `metrics` | required | `bar_layout` only: measures text in pixels for a face and size. |
| `scale_milli` | required | `bar_layout` only: the scale in thousandths; 2000 doubles every length. |
| `width` | required | `bar_layout` only: the bar width in pixels. `tabs_bar_layout` takes `cols` instead. |
| `y` | required | `bar_layout` only: the bar's top row in pixels. `tabs_bar_layout` uses 0. |
| `space_label` | required | The space selector's label, ellipsized to 180 design pixels. |
| `tabs` | required | One `TabText` per tab, in display order. |
| `chord` | required | The key chord shown at the end of the command field, such as `Ctrl K`. |
| `TabText::label` | required | The tab's label, ellipsized when the bar is short of room. |
| `TabText::meta` | required: `None` hides it | Muted text after the label. |
| `TabText::dot` | required | The status dot. `Dot::for_tab` picks it from attention, activity and unseen output. |
| `TabText::attention` | required | Shows the `needs you` pill. |
| `TabText::selected` | required | Marks the selected tab. |
| `TabsBar::new(layout, tokens)` | required | The widget. It keeps references and draws on `render`. |

`Dot` has four values in priority order: `Attention`, `Working`, `Unseen` and `Idle`. `Dot::for_tab(attention, active, unseen)` returns the first that applies.

## Appearance and states

| Part or state | How it looks | Tokens |
|---|---|---|
| Bar | The bar fill, with text in `text`, and a one-row rule along its bottom. | `bar`, `text`, `bar_line` |
| Space selector | The space label and `▾` on the hover fill, in strong text. | `tab_hover`, `text_strong` |
| Divider | A `│` after the space selector. | `divider` |
| Tab chip | Tab text on the bar fill: `●`, the label, the muted meta, then `×`. | `bar`, `tab_text`, `muted` |
| Selected tab chip | Strong text on the active-tab fill. | `tab_active`, `text_strong` |
| Status dot | The dot's own color: `Attention`, `Working`, `Unseen` or `Idle`. It keeps that color on any fill. | `attention`, `working`, `unseen`, `idle` |
| `needs you` pill | On-attention text on the attention fill. | `attention`, `on_attention` |
| New-tab button | A muted `+` on the bar. | `muted` |
| Command field | ` Commands` in muted text on the field fill, and the chord in key text at its end. | `field`, `muted`, `key_text` |

Every label is drawn with the readable ink for its own fill: when the preferred text color does not meet the contrast floor on that fill, the widget uses `text_ink` to pick one that does. The dot is not adjusted. The host sets every state through `TabText`; the widget keeps none.

## Layout

The bar is `TABS_BAR_H` (44 design pixels) high and as wide as `width`, and chips are 30 pixels high, centered in it. From the left: 10 pixels of padding, the space selector, the divider at `BarLayout::divider_x`, the tab chips with 4 pixels between them, then the new-tab button. The command field is 260 pixels wide at the right end.

When the tabs do not fit, the bar gives up room in this order: it drops the command field (`BarLayout::command` is `None`), then shortens every label to the same cap, down to 36 pixels, then leaves out the tabs that still do not fit, from the end. `BarLayout::tabs` holds only the tabs that fit, in input order, so its indices match the input's for those tabs, and `BarLayout::dropped` counts the tabs left out. Every length scales with `scale_milli`.

`shift_bar(layout, dx)` moves every hit-testable part right by `dx` pixels, for a bar that does not start at the window's left edge.

## Input and state

`bar_hit(layout, px, py, reserve_end)` resolves a pixel to a `BarHit`:

| `BarHit` | Where |
|---|---|
| `BarHit::SpaceMenu` | The space selector. |
| `BarHit::Tab` | A chip, with its `index` into `BarLayout::tabs` and whether the point is on its `close` target. |
| `BarHit::NewTab` | The `+` button. |
| `BarHit::Command` | The command field. |
| `BarHit::EmptyEnd` | Empty bar after the `+` button, only when `reserve_end` is true. |

A point outside `BarLayout::bar`, or on the empty bar when `reserve_end` is false, returns `None`. `bar_click(layout, state, hit)` turns that hit into a `BarOutcome`: its `state`, the bar's next `BarState`, and its `intent`, the `BarIntent` the host carries out. Then the host updates the `TabText` values and lays the bar out again.

| Press on | `BarState` after | `BarIntent` |
|---|---|---|
| A tab chip | focus on `BarControl::Tab`, menu closed | `BarIntent::SelectTab` with its index |
| A close mark | focus on that `BarControl::Tab`, menu closed | `BarIntent::CloseTab` with its index |
| The space selector | focus on `BarControl::SpaceMenu`, menu opened if it was closed and closed if it was open | none |
| The `+` button | focus on `BarControl::NewTab`, menu closed | `BarIntent::NewTab` |
| The command field | focus on `BarControl::Command`, menu closed | `BarIntent::OpenCommand` |
| Anywhere else | focus kept, menu closed | none |

`bar_key(layout, state, key)` does the same from the keyboard. The host maps its own keys to a `BarKey`. `BarKey::Next` and `BarKey::Previous` move focus through the space selector, each tab, the `+` button and the command field, wrapping at either end; `BarKey::First` and `BarKey::Last` jump to the ends. `BarKey::Activate` presses the focused control as a click does, `BarKey::Close` closes the focused tab, and `BarKey::Escape` closes the space menu. Moving focus never switches tabs or closes the menu.

`BarState` holds `focus`, a `BarControl` (`BarControl::SpaceMenu`, `BarControl::Tab`, `BarControl::CloseTab`, `BarControl::NewTab` or `BarControl::Command`), and `space_menu_open`. `BarState::fit` moves a focus the layout no longer shows onto one it does: the last tab, or the `+` button when there is no tab or no command field. Every function fits the state first, so the host can keep it across a relayout. `BarControl::role` gives a control's `BarRole` and `BarControl::rect` where it is drawn.

While a pane is dragged over the bar, the host picks a `DropTarget`, `DropTarget::Tab` with an index or `DropTarget::NewTab`, and `drop_target_rect` returns the rectangle to highlight: the chip, or the space from `+` to the bar's right padding. It returns `None` for a tab index that is not laid out, or when that space is narrower than 24 or shorter than 12 pixels.

The layout exposes what it laid out: `BarLayout` has `bar`, `dropdown`, `space_label` as shown and `full_space_label` as given, `divider_x`, `tabs`, `dropped`, `plus`, `command`, `chord` and `scale_milli`. Each `TabSlot` has its `chip` and `close` rectangles and the `label` as shown, the `full_label` as given, and the `meta`, `dot`, `attention` and `selected` it was given.

## Named control and agent

`bar_controls(layout, state)` lists every control the layout shows as a `NamedBarControl`, in reading order: the space selector, each tab followed by its close mark, the `+` button, and the command field when there is one. Each has its `control`, its `role` (`BarRole::Tab`, `BarRole::ComboBox`, `BarRole::Button` or `BarRole::TextInput`; `BarRole::name` gives `tab`, `combo_box`, `button` or `text_input`, as lunatui names them), its `name`, its `rect`, and whether it is `selected`, `focused` and, for the space selector only, `expanded`. The name is the full label even when the drawn one is shortened: the space label, the tab label, `Close` and the tab label for a close mark, `New tab`, and `Command`.

`bar_request(layout, state, request)` takes a `BarRequest` and returns the same `BarOutcome` as the click or key that does the same thing, or a `BarRequestError`. A tab is named by a `TabRef`: `TabRef::Index`, its position, or `TabRef::Label`, its full label matched exactly. `find_tab` resolves one. A label several shown tabs share gives `BarRequestError::Ambiguous` with their count, the index of a tab that did not fit gives `BarRequestError::Dropped`, and anything else not shown gives `BarRequestError::NotFound`.

| Action | How | Gap |
|---|---|---|
| focus | `BarRequest::Focus` with a `BarControl`, or `BarRequest::FocusTab`; `BarKey::Next`, `BarKey::Previous`, `BarKey::First` and `BarKey::Last` from the keyboard. `focused` in `bar_controls` says which control has it. | The widgets do not draw focus yet, so a person using keys cannot see it. |
| select | `BarRequest::SelectTab` returns `BarIntent::SelectTab`, as a click on the chip does; the host sets `TabText::selected`. `selected` in `bar_controls` reads it back. | none |
| switch tab | `BarRequest::SelectTab` by index or label; `BarRequest::CloseTab`, `BarRequest::NewTab` and `BarRequest::OpenCommand` press the other controls. | A tab that did not fit answers `BarRequestError::Dropped`; the host's own commands reach it. |
| expand | `BarRequest::SetSpaceMenu` opens or closes the space menu, as a click on the selector does; `BarKey::Escape` closes it. `expanded` in `bar_controls` reads it. | The bar keeps only the open state; the host draws the menu and its spaces. |
| read state | `bar_controls` gives each control's role, full name, rectangle, selection, focus and open state, and `BarLayout::dropped` counts the tabs left out. | none |

In `graphite-lunatui`, `TabsBar::controls(ids, state)` registers these controls with lunatui when the frame's `RenderCx` has a hit map: each gets its lunatui role, its name, its cells, `selected` for the selected tab, and, for the space selector, `checked` for whether the menu is open. Drawing does not change. A `TabsBarIds` built with `TabsBarIds::new(first)` gives each control its `HitId`: `TabsBarIds::id` maps a control to its id and `TabsBarIds::control` maps it back. To read focus, the host passes the focused control's id to `Agent::snapshot`. When a lunatui agent acts, the host takes the request, finds the control with `TabsBarIds::control`, and passes `tabs_bar_request(control, action, state)` to `bar_request`. That gives the same outcome as the click:

| Control | Lunatui action | Request |
|---|---|---|
| any but the command field | `Focus` | `BarRequest::Focus` |
| a tab | `Select` | `BarRequest::SelectTab` |
| a close mark | `Activate` | `BarRequest::CloseTab` |
| the space selector | `Activate` | `BarRequest::SetSpaceMenu`, opening it when closed and closing it when open |
| the new-tab button | `Activate` | `BarRequest::NewTab` |
| the command field | `Focus` | `BarRequest::OpenCommand` |

Moving a tab, choosing a space and typing a command return `None`; the host handles those. The Ratatui widget has no named-control registry, so its hosts read `bar_controls` directly.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| A point on each part of the bar | `bar_hit` returns the part the layout placed there, and `None` outside the bar. | `layout_and_hit_test_agree` |
| A narrow bar | The command field goes first, then the labels shorten together; the `+` button still fits. | `narrow_bar_drops_the_command_field_then_shortens_labels` |
| A scale of 2000 | Every rectangle doubles. | `retina_layout_doubles_the_bar` |
| A shifted bar | Hits land on the moved chips. | `shift_bar_keeps_hits_on_the_moved_chips` |
| Drop targets | A tab target is its chip; the new-tab target runs from `+` to the bar's end. | `drop_target_resolves_tab_and_new_tab_geometry` |
| `Dot::for_tab` | Attention wins over activity, activity over unseen output. | `dot_for_tab_uses_the_priority_table` |
| Rendering | The Ratatui widget matches the committed snapshot. | `tabs_bar_snapshot` |
| Colors | Fills and dots come from the tokens, for the dark and light sets. | `graphite-tui/tests/widgets.rs::tabs_bar_colors_come_from_tokens` |
| A preferred text color that is unreadable on its fill | The text is drawn in a readable ink; the dot keeps its color. | `tabs_bar_resolves_text_per_conflicting_surface_and_keeps_dot_color` |
| A render area smaller than the layout | Nothing is drawn outside the area. | `widgets_clip_to_the_render_area` |
| The lunatui widget | It draws the same cells and colors as the Ratatui one. | `tabs_bar_matches_the_ratatui_snapshot` |
| Drawing over old content | The lunatui widget clears every cell of the bar. | `tabs_bar_clears_cells_it_no_longer_draws` |
| Rendering cost | The Ratatui widget allocates nothing while it renders. | `render_allocates_nothing_for_every_widget` |
| More tabs than fit | The rest are left out; `dropped` counts them and a request for one answers `BarRequestError::Dropped`. Nothing on screen shows them yet. | `dropped_counts_the_tabs_that_did_not_fit` |
| The named controls | Every shown part is listed with its role, its full label, its rectangle and its state. | `controls_name_every_shown_part_with_its_role_and_full_label` |
| Switching tabs | A click, the keys and a request by index or by full label give the same state and intent; the shortened label is not a name. | `switching_tabs_by_click_key_and_request_reach_the_same_state` |
| Closing a tab | A click on the close mark, `BarKey::Close` and a request give the same state and intent. | `closing_a_tab_by_click_key_and_request_reach_the_same_state` |
| The space menu | A click, `BarKey::Activate` and a request open it and close it alike; `BarKey::Escape` and a press elsewhere close it. | `the_space_menu_opens_and_closes_the_same_way_by_click_key_and_request` |
| The `+` button and the command field | A click, the keys and a request agree; with no command field, a request for it answers `BarRequestError::NotFound`. | `new_tab_and_command_by_click_key_and_request_reach_the_same_state` |
| Moving focus | The keys wrap at both ends and a request focuses by control or by label; moving focus neither switches tabs nor closes the menu. | `keys_and_focus_requests_move_focus_and_wrap` |
| Two tabs with one label | A request by that label answers `BarRequestError::Ambiguous`; the index still works. | `requests_name_missing_and_ambiguous_tabs` |
| A lunatui agent reads the bar | `Agent::snapshot` lists every shown control with its role, its full name, the selected tab, the focused control and whether the space menu is open, in the core's order. | `snapshot_lists_every_control_with_its_role_name_and_state` |
| Registering controls | The drawn cells are the same with and without registration. | `registering_controls_does_not_change_the_drawing` |
| A lunatui agent switches tabs | `Select` on a tab, by its full name, gives what a click on its middle cell gives; the hit map picks the same id there. | `an_agent_switches_tabs_as_a_click_does` |
| A lunatui agent presses the other controls | Closing a tab, opening and closing the space menu, the `+` button and focusing the command field each match the click. | `an_agent_closes_a_tab_opens_the_menu_and_presses_the_buttons_as_clicks_do` |
| A lunatui agent moves focus | `Focus` on a tab moves focus there, and the next snapshot shows it focused. | `an_agent_moves_focus_and_reads_it_back` |
| Actions the bar does not take | Lunatui refuses `Activate` on a tab; moving a tab, choosing a space and setting command text map to no request. | `actions_the_bar_does_not_take_are_refused_or_left_to_the_host` |
| Hit ids | Every control maps to its id and back; an id that would overflow is `None`. | `ids_map_to_controls_and_back` |
| Tabs that did not fit, through lunatui | They are not registered, and lunatui answers `NotFound` for them. | `tabs_that_did_not_fit_are_not_registered` |
| A tab closes under the focus | The next layout moves focus to the last tab, or to `+` when none is left. | `focus_follows_the_layout_after_a_tab_closes` |

## Related

- [Side rail](side-rail.md), the row of spaces.
- [Sidebar](sidebar.md), the tree of spaces and tabs.
- [Chip](chip.md) and [status dot](status-dot.md), the same chip and dot outside the bar.
- [Index](README.md)

## Verified by

- `src/tabs_bar.rs::layout_and_hit_test_agree`
- `src/tabs_bar.rs::narrow_bar_drops_the_command_field_then_shortens_labels`
- `src/tabs_bar.rs::retina_layout_doubles_the_bar`
- `src/tabs_bar.rs::shift_bar_keeps_hits_on_the_moved_chips`
- `src/tabs_bar.rs::drop_target_resolves_tab_and_new_tab_geometry`
- `src/pane.rs::dot_for_tab_uses_the_priority_table`
- `src/tabs_bar_agent.rs::controls_name_every_shown_part_with_its_role_and_full_label`
- `src/tabs_bar_agent.rs::dropped_counts_the_tabs_that_did_not_fit`
- `src/tabs_bar_agent.rs::switching_tabs_by_click_key_and_request_reach_the_same_state`
- `src/tabs_bar_agent.rs::closing_a_tab_by_click_key_and_request_reach_the_same_state`
- `src/tabs_bar_agent.rs::the_space_menu_opens_and_closes_the_same_way_by_click_key_and_request`
- `src/tabs_bar_agent.rs::new_tab_and_command_by_click_key_and_request_reach_the_same_state`
- `src/tabs_bar_agent.rs::keys_and_focus_requests_move_focus_and_wrap`
- `src/tabs_bar_agent.rs::requests_name_missing_and_ambiguous_tabs`
- `src/tabs_bar_agent.rs::focus_follows_the_layout_after_a_tab_closes`
- `graphite-tui/tests/widgets.rs::tabs_bar_snapshot`
- `graphite-tui/tests/widgets.rs::tabs_bar_colors_come_from_tokens`
- `graphite-tui/tests/widgets.rs::tabs_bar_resolves_text_per_conflicting_surface_and_keeps_dot_color`
- `graphite-tui/tests/widgets.rs::widgets_clip_to_the_render_area`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::tabs_bar_matches_the_ratatui_snapshot`
- `graphite-lunatui/tests/agent.rs::snapshot_lists_every_control_with_its_role_name_and_state`
- `graphite-lunatui/tests/agent.rs::registering_controls_does_not_change_the_drawing`
- `graphite-lunatui/tests/agent.rs::an_agent_switches_tabs_as_a_click_does`
- `graphite-lunatui/tests/agent.rs::an_agent_closes_a_tab_opens_the_menu_and_presses_the_buttons_as_clicks_do`
- `graphite-lunatui/tests/agent.rs::an_agent_moves_focus_and_reads_it_back`
- `graphite-lunatui/tests/agent.rs::actions_the_bar_does_not_take_are_refused_or_left_to_the_host`
- `graphite-lunatui/tests/agent.rs::ids_map_to_controls_and_back`
- `graphite-lunatui/tests/agent.rs::tabs_that_did_not_fit_are_not_registered`
- `graphite-lunatui/tests/widgets.rs::tabs_bar_clears_cells_it_no_longer_draws`
