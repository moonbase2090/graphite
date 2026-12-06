// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Sidebar widget: the lunatui rendering of the Ratatui crate's `Sidebar`,
//! cell for cell, and the registration of its parts as lunatui named controls.

use crate::cells::{cell_rect, fill, mid_row, text, CellMetrics, CELL_H, CELL_W, SCALE_MILLI};
use crate::layout::{sidebar_cell_view, SIDEBAR_CELLS};
use crate::style::{dot_color, style, text_style};
use graphite_core::{
    sidebar_controls, sidebar_row_parts, Rect as PxRect, RowRef, SidebarBadge, SidebarControl,
    SidebarLayout, SidebarRequest, SidebarRole, SidebarRow, SidebarState, Tokens, SIDEBAR_ACTIONS,
};
use lunatui_core::{Rect, Size};
use lunatui_runtime::{AccessibilityRole, Action, ControlMetadata, HitId, ScrollPosition};
use lunatui_widgets::{RenderCx, Widget};

/// Draws a [`SidebarLayout`] with its visible rows.
pub struct Sidebar<'a> {
    layout: &'a SidebarLayout,
    rows: &'a [SidebarRow<'a>],
    tokens: &'a Tokens,
    controls: Option<(SidebarIds, SidebarState)>,
}

impl<'a> Sidebar<'a> {
    /// Creates the widget. `rows` is the full list; the layout's `first_row` picks the visible slice.
    #[must_use]
    pub fn new(layout: &'a SidebarLayout, rows: &'a [SidebarRow<'a>], tokens: &'a Tokens) -> Self {
        Self {
            layout,
            rows,
            tokens,
            controls: None,
        }
    }

    /// Registers the sidebar's parts as lunatui named controls when the frame's [`RenderCx`] has
    /// a hit map: the list as a tree with its scroll position, each visible row as a list item,
    /// and each footer action with room as a button, with the ids `ids` gives them and the focus
    /// in `state`. The rows are measured as [`sidebar_cell_view`] measures them. Drawing does not
    /// change.
    #[must_use]
    pub fn controls(mut self, ids: SidebarIds, state: SidebarState) -> Self {
        self.controls = Some((ids, state));
        self
    }

    fn register(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let Some((ids, state)) = self.controls else {
            return;
        };
        let view = sidebar_cell_view(self.layout, self.rows);
        for control in sidebar_controls(&view, state) {
            let (Some(id), Some(cells)) = (ids.id(control.control), cell_rect(area, control.rect))
            else {
                continue;
            };
            let (role, z) = match control.role {
                SidebarRole::Tree => (AccessibilityRole::Tree, 0),
                SidebarRole::ListItem => (AccessibilityRole::ListItem, 1),
                SidebarRole::Button => (AccessibilityRole::Button, 1),
            };
            cx.register_control(Some(id), cells, z, || {
                let mut meta = ControlMetadata::new(control.name, role)
                    .selected(control.selected)
                    .checked(control.open);
                if control.control == SidebarControl::List {
                    meta = meta.scroll(ScrollPosition::new(
                        view.above,
                        view.items.len(),
                        view.rows.len(),
                    ));
                }
                if let Some(badge) = control.badge {
                    meta = meta.value(badge.text().as_str());
                }
                meta
            });
        }
    }
}

/// The [`HitId`] of each sidebar control, counted up from `first`: the list gets `first`, the
/// footer actions the next three, and row `n` gets `first + 4 + n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidebarIds {
    first: HitId,
}

impl SidebarIds {
    /// Ids that start at `first`. Keep the ids after it free for the sidebar's rows.
    #[must_use]
    pub const fn new(first: HitId) -> Self {
        Self { first }
    }

    /// The id of `control`, or `None` for an action past the third or an id that would overflow.
    #[must_use]
    pub fn id(&self, control: SidebarControl) -> Option<HitId> {
        let offset = match control {
            SidebarControl::List => 0,
            SidebarControl::Action(index) if index < SIDEBAR_ACTIONS.len() => index + 1,
            SidebarControl::Action(_) => return None,
            SidebarControl::Row(index) => index.checked_add(1 + SIDEBAR_ACTIONS.len())?,
        };
        let offset = u32::try_from(offset).ok()?;
        self.first.0.checked_add(offset).map(HitId)
    }

    /// The control `id` names, or `None` for an id before `first`. It does not check that the
    /// view has the control; [`graphite_core::sidebar_request`] does.
    #[must_use]
    pub fn control(&self, id: HitId) -> Option<SidebarControl> {
        let offset = usize::try_from(id.0.checked_sub(self.first.0)?).ok()?;
        Some(match offset {
            0 => SidebarControl::List,
            n if n <= SIDEBAR_ACTIONS.len() => SidebarControl::Action(n - 1),
            n => SidebarControl::Row(n - 1 - SIDEBAR_ACTIONS.len()),
        })
    }
}

/// The core request for a lunatui agent's `action` on `control`, or `None` for one the sidebar
/// leaves to the host, such as opening every space from the tree. Pass it to
/// [`graphite_core::sidebar_request`] for the same outcome a press or key gives.
#[must_use]
pub fn sidebar_request(
    control: SidebarControl,
    action: &Action,
) -> Option<SidebarRequest<'static>> {
    match (control, action) {
        (control, Action::Focus) => Some(SidebarRequest::Focus(control)),
        (SidebarControl::Row(index), Action::Select | Action::Activate) => {
            Some(SidebarRequest::SelectRow(RowRef::Index(index)))
        }
        (SidebarControl::Row(index), Action::Toggle) => {
            Some(SidebarRequest::Toggle(RowRef::Index(index)))
        }
        (SidebarControl::Action(index), Action::Activate) => Some(SidebarRequest::Press(index)),
        (SidebarControl::List, Action::Scroll(rows)) => Some(SidebarRequest::Scroll(*rows)),
        _ => None,
    }
}

impl Widget for Sidebar<'_> {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let (t, l) = (self.tokens, self.layout);
        let Some(column) = cell_rect(area, l.column) else {
            return;
        };
        fill(cx, column, style(t.text, t.bar));
        if let Some(head) = cell_rect(area, l.head) {
            let rule = Rect::new(head.x, head.y + head.height - 1, head.width, 1);
            fill(cx, rule, style(t.bar_line, t.bar_line));
            text(
                cx,
                head.x + 1,
                mid_row(head),
                head.x + head.width,
                "Workspace",
                text_style(t.text_strong, t.bar),
            );
        }
        for (slot, row) in l.rows.iter().zip(self.rows.iter().skip(l.first_row)) {
            let Some(r) = cell_rect(area, *slot) else {
                continue;
            };
            let bg = if row.selected {
                t.tab_active
            } else if row.hovered {
                t.tab_hover
            } else {
                t.bar
            };
            let fg = if row.selected {
                t.text_strong
            } else {
                t.tab_text
            };
            fill(cx, r, style(fg, bg));
            let y = mid_row(r);
            let px = PxRect::new(
                usize::from(r.x) * CELL_W,
                usize::from(r.y) * CELL_H,
                usize::from(r.width) * CELL_W,
                usize::from(r.height) * CELL_H,
            );
            let parts = sidebar_row_parts(&CellMetrics, SCALE_MILLI, SIDEBAR_CELLS, px, row);
            let col = |px: usize| u16::try_from(px / CELL_W).unwrap_or(u16::MAX);
            let end = r.x + r.width;
            if let (Some(open), Some(at)) = (row.chevron, parts.chevron) {
                let mark = if open { "▾" } else { "▸" };
                text(cx, col(at.x), y, end, mark, text_style(t.muted, bg));
            }
            if let (Some(dot), Some(at)) = (row.dot, parts.dot) {
                text(cx, col(at.x), y, end, "●", style(dot_color(t, dot), bg));
            }
            if let (Some(badge), Some(at)) = (SidebarBadge::of(row), parts.badge) {
                let tone = match badge {
                    SidebarBadge::NeedsYou(_) => t.attention,
                    SidebarBadge::Mail(_) => t.unseen_text,
                };
                let label = badge.text();
                let (from, to) = (col(at.x), col(at.right()));
                text(cx, from, y, to, label.as_str(), text_style(tone, bg));
            }
            let (from, to) = (col(parts.label.x), col(parts.label.right()));
            text(cx, from, y, to, row.label, text_style(fg, bg));
        }
        if let Some(thumb) = l.thumb.and_then(|th| cell_rect(area, th)) {
            fill(cx, thumb, style(t.separator, t.separator));
        }
        if let Some(foot) = cell_rect(area, l.foot) {
            let rule = Rect::new(foot.x, foot.y, foot.width, 1);
            fill(cx, rule, style(t.status_line, t.status_line));
        }
        for (slot, label) in l.actions.iter().zip(SIDEBAR_ACTIONS) {
            if let Some(r) = cell_rect(area, *slot) {
                text(
                    cx,
                    r.x + 1,
                    mid_row(r),
                    r.x + r.width,
                    label,
                    text_style(t.muted, t.bar),
                );
            }
        }
        self.register(area, cx);
    }

    fn measure(&self, avail: Size) -> Size {
        avail
    }
}
