// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Tabs bar widget: the lunatui rendering of the same [`BarLayout`] the
//! Ratatui crate draws, cell for cell, and the registration of its parts as
//! lunatui named controls.

use crate::cells::{cell_rect, display_width, fill, mid_row, text, CELL_W};
use crate::style::{dot_color, style, text_style};
use graphite_core::{
    bar_controls, BarControl, BarLayout, BarRequest, BarRole, BarState, TabRef, Tokens,
};
use lunatui_core::{Rect, Size};
use lunatui_runtime::{AccessibilityRole, Action, ControlMetadata, HitId};
use lunatui_widgets::{RenderCx, Widget};

/// Draws a [`BarLayout`] computed by [`crate::tabs_bar_layout`].
pub struct TabsBar<'a> {
    layout: &'a BarLayout,
    tokens: &'a Tokens,
    controls: Option<(TabsBarIds, BarState)>,
}

impl<'a> TabsBar<'a> {
    /// Creates the widget.
    #[must_use]
    pub fn new(layout: &'a BarLayout, tokens: &'a Tokens) -> Self {
        Self {
            layout,
            tokens,
            controls: None,
        }
    }

    /// Registers every part of the bar as a lunatui named control when the frame's
    /// [`RenderCx`] has a hit map: the space selector, each tab, each close mark, the new-tab
    /// button and the command field, with the ids `ids` gives them and the focus and open
    /// state in `state`. Drawing does not change.
    #[must_use]
    pub fn controls(mut self, ids: TabsBarIds, state: BarState) -> Self {
        self.controls = Some((ids, state));
        self
    }

    fn register(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let Some((ids, state)) = self.controls else {
            return;
        };
        for control in bar_controls(self.layout, state) {
            let (Some(id), Some(cells)) = (ids.id(control.control), cell_rect(area, control.rect))
            else {
                continue;
            };
            cx.register_control(Some(id), cells, 0, || {
                ControlMetadata::new(control.name, role(control.role))
                    .selected(control.selected)
                    .checked(control.expanded)
            });
        }
    }
}

/// The lunatui role for a tabs-bar role.
fn role(role: BarRole) -> AccessibilityRole {
    match role {
        BarRole::Tab => AccessibilityRole::Tab,
        BarRole::ComboBox => AccessibilityRole::ComboBox,
        BarRole::Button => AccessibilityRole::Button,
        BarRole::TextInput => AccessibilityRole::TextInput,
    }
}

/// The [`HitId`] of each tabs-bar control, counted up from `first`: the space selector gets
/// `first`, the new-tab button `first + 1`, the command field `first + 2`, tab `n` gets
/// `first + 3 + 2n` and its close mark the id after that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabsBarIds {
    first: HitId,
}

impl TabsBarIds {
    /// Ids that start at `first`. Keep the ids after it free for the bar.
    #[must_use]
    pub const fn new(first: HitId) -> Self {
        Self { first }
    }

    /// The id of `control`, or `None` when it would overflow.
    #[must_use]
    pub fn id(&self, control: BarControl) -> Option<HitId> {
        let offset = match control {
            BarControl::SpaceMenu => 0,
            BarControl::NewTab => 1,
            BarControl::Command => 2,
            BarControl::Tab(index) => index.checked_mul(2)?.checked_add(3)?,
            BarControl::CloseTab(index) => index.checked_mul(2)?.checked_add(4)?,
        };
        let offset = u32::try_from(offset).ok()?;
        self.first.0.checked_add(offset).map(HitId)
    }

    /// The control `id` names, or `None` for an id before `first`. It does not check that the
    /// layout shows the control; [`graphite_core::bar_request`] does.
    #[must_use]
    pub fn control(&self, id: HitId) -> Option<BarControl> {
        let offset = usize::try_from(id.0.checked_sub(self.first.0)?).ok()?;
        Some(match offset {
            0 => BarControl::SpaceMenu,
            1 => BarControl::NewTab,
            2 => BarControl::Command,
            n if n % 2 == 1 => BarControl::Tab((n - 3) / 2),
            n => BarControl::CloseTab((n - 4) / 2),
        })
    }
}

/// The core request a lunatui agent's `action` on `control` stands for, so a host passes an
/// agent's request to [`graphite_core::bar_request`] and gets what the same click gives.
///
/// | Control | Action | Request |
/// |---|---|---|
/// | any but the command field | `Focus` | [`BarRequest::Focus`] |
/// | a tab | `Select` | [`BarRequest::SelectTab`] |
/// | a close mark | `Activate` | [`BarRequest::CloseTab`] |
/// | the space selector | `Activate` | [`BarRequest::SetSpaceMenu`], opening it when closed and closing it when open |
/// | the new-tab button | `Activate` | [`BarRequest::NewTab`] |
/// | the command field | `Focus` | [`BarRequest::OpenCommand`], as a click on it does |
///
/// Any other pair returns `None`: the bar does not reorder tabs, choose a space or take
/// command text, so the host handles those.
#[must_use]
pub fn tabs_bar_request(
    control: BarControl,
    action: &Action,
    state: BarState,
) -> Option<BarRequest<'static>> {
    match (control, action) {
        (BarControl::Command, Action::Focus) => Some(BarRequest::OpenCommand),
        (control, Action::Focus) => Some(BarRequest::Focus(control)),
        (BarControl::Tab(index), Action::Select) => {
            Some(BarRequest::SelectTab(TabRef::Index(index)))
        }
        (BarControl::CloseTab(index), Action::Activate) => {
            Some(BarRequest::CloseTab(TabRef::Index(index)))
        }
        (BarControl::SpaceMenu, Action::Activate) => {
            Some(BarRequest::SetSpaceMenu(!state.space_menu_open))
        }
        (BarControl::NewTab, Action::Activate) => Some(BarRequest::NewTab),
        _ => None,
    }
}

impl Widget for TabsBar<'_> {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let (t, l) = (self.tokens, self.layout);
        let Some(bar) = cell_rect(area, l.bar) else {
            return;
        };
        fill(cx, bar, style(t.text, t.bar));
        let rule = Rect::new(bar.x, bar.y + bar.height - 1, bar.width, 1);
        fill(cx, rule, style(t.bar_line, t.bar_line));
        let limit = bar.x + bar.width;

        if let Some(r) = cell_rect(area, l.dropdown) {
            fill(cx, r, style(t.text_strong, t.tab_hover));
            let (y, s) = (mid_row(r), text_style(t.text_strong, t.tab_hover));
            text(cx, r.x + 1, y, r.x + r.width, &l.space_label, s);
            let end = r.x + 1 + display_width(&l.space_label);
            text(cx, end, y, r.x + r.width, " ▾", s);
        }
        let div_x = area.x + (l.divider_x / CELL_W) as u16;
        if div_x < limit {
            text(cx, div_x, mid_row(bar), limit, "│", style(t.divider, t.bar));
        }

        for tab in &l.tabs {
            let Some(chip) = cell_rect(area, tab.chip) else {
                continue;
            };
            let bg = if tab.selected { t.tab_active } else { t.bar };
            let fg = if tab.selected {
                t.text_strong
            } else {
                t.tab_text
            };
            fill(cx, chip, style(fg, bg));
            let y = mid_row(chip);
            let end = chip.x + chip.width;
            text(cx, chip.x, y, end, " ●", style(dot_color(t, tab.dot), bg));
            let mut x = chip.x + 3;
            text(cx, x, y, end, &tab.label, text_style(fg, bg));
            x += display_width(&tab.label);
            if let Some(meta) = &tab.meta {
                text(cx, x + 1, y, end, meta, text_style(t.muted, bg));
                x += 1 + display_width(meta);
            }
            if tab.attention {
                text(
                    cx,
                    x + 1,
                    y,
                    end,
                    " needs you ",
                    text_style(t.on_attention, t.attention),
                );
            }
            if let Some(close) = cell_rect(area, tab.close) {
                text(cx, close.x, y, end, "×", text_style(t.muted, bg));
            }
        }
        if let Some(r) = cell_rect(area, l.plus) {
            text(
                cx,
                r.x,
                mid_row(r),
                r.x + r.width,
                "+",
                text_style(t.muted, t.bar),
            );
        }
        if let Some(r) = l.command.and_then(|c| cell_rect(area, c)) {
            fill(cx, r, style(t.muted, t.field));
            let y = mid_row(r);
            text(
                cx,
                r.x,
                y,
                r.x + r.width,
                " Commands",
                text_style(t.muted, t.field),
            );
            let chord_w = display_width(&l.chord) + 1;
            if r.width > chord_w + 10 {
                text(
                    cx,
                    r.x + r.width - chord_w,
                    y,
                    r.x + r.width,
                    &l.chord,
                    text_style(t.key_text, t.field),
                );
            }
        }
        self.register(area, cx);
    }

    fn measure(&self, avail: Size) -> Size {
        Size::new(avail.width, 3.min(avail.height))
    }
}
