# Tabs bar

The window's top bar: a space selector, one chip per tab with its status, a new-tab button and a command field, laid out once and hit-tested from the same layout.

## Facts

| Fact | Value |
|---|---|
| Type | `graphite_core::BarLayout`, `graphite_core::TabText`, `graphite_core::TabSlot`, `graphite_core::Dot`, `graphite_core::BarHit`, `graphite_core::DropTarget`, `graphite_tui::TabsBar`, `graphite_lunatui::TabsBar` |
| Crate | `graphite-core`, `graphite-tui`, `graphite-lunatui` |
| Feature | always on |
| Source | `src/tabs_bar.rs`, `graphite-tui/src/tabs_bar.rs`, `graphite-lunatui/src/tabs_bar.rs`, `graphite-tui/src/layout.rs` (`tabs_bar_layout`), `graphite-lunatui/src/layout.rs` (`tabs_bar_layout`) |
| Role | none |
| Agent actions | none |
| State | The host keeps the tabs, which one is selected, and the space label, and lays the bar out again when they change. |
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

When the tabs do not fit, the bar gives up room in this order: it drops the command field (`BarLayout::command` is `None`), then shortens every label to the same cap, down to 36 pixels, then leaves out the tabs that still do not fit, from the end. `BarLayout::tabs` holds only the tabs that fit, in input order, so its indices match the input's for those tabs. Every length scales with `scale_milli`.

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

A point outside `BarLayout::bar`, or on the empty bar when `reserve_end` is false, returns `None`. The host turns the hit into its own action: switch to the tab, close it, open the space menu, add a tab, or focus the command field. Then it updates the `TabText` values and lays the bar out again.

While a pane is dragged over the bar, the host picks a `DropTarget`, `DropTarget::Tab` with an index or `DropTarget::NewTab`, and `drop_target_rect` returns the rectangle to highlight: the chip, or the space from `+` to the bar's right padding. It returns `None` for a tab index that is not laid out, or when that space is narrower than 24 or shorter than 12 pixels.

The layout exposes what it laid out: `BarLayout` has `bar`, `dropdown`, `space_label`, `divider_x`, `tabs`, `plus`, `command`, `chord` and `scale_milli`, and each `TabSlot` has its `chip` and `close` rectangles and the `label`, `meta`, `dot`, `attention` and `selected` it was given, with the label as shown.

## Named control and agent

| Action | How | Gap |
|---|---|---|
| focus | The bar takes no keyboard focus; the host decides where focus goes. | There is no focus state or focus ring for a chip or the space selector. |
| select | The host sets `TabText::selected` and lays the bar out again. | No select request: an agent goes through the host's own command, or a pointer event at a chip that `bar_hit` resolves. |
| switch tab | `bar_hit` returns `BarHit::Tab` with the tab's index for a point on its chip; the host switches. | No switch request by index or label; an agent needs the chip's coordinates from the layout. |
| expand | `bar_hit` returns `BarHit::SpaceMenu` on the space selector; the host opens its own menu. | The layout has no open state for the space menu. |
| read state | `BarLayout::tabs` lists each laid-out tab's label as shown, meta, dot, attention and selected; `space_label` and `command` describe the rest. | Tabs that do not fit are left out with no count, and a shortened label loses the full text. |

The widgets report no accessibility role and register no named control.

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
| More tabs than fit | The rest are left out of the layout, with nothing on screen to show that they exist. | no test yet |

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
- `graphite-tui/tests/widgets.rs::tabs_bar_snapshot`
- `graphite-tui/tests/widgets.rs::tabs_bar_colors_come_from_tokens`
- `graphite-tui/tests/widgets.rs::tabs_bar_resolves_text_per_conflicting_surface_and_keeps_dot_color`
- `graphite-tui/tests/widgets.rs::widgets_clip_to_the_render_area`
- `graphite-tui/tests/alloc.rs::render_allocates_nothing_for_every_widget`
- `graphite-lunatui/tests/widgets.rs::tabs_bar_matches_the_ratatui_snapshot`
- `graphite-lunatui/tests/widgets.rs::tabs_bar_clears_cells_it_no_longer_draws`
