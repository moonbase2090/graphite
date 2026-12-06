// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Spaces rail widget: the lunatui rendering of the Ratatui crate's
//! `SideRail`, cell for cell, and the registration of its parts as lunatui
//! named controls.

use crate::cells::{cell_rect, fill, text, CellMetrics, CELL_H, CELL_W, SCALE_MILLI};
use crate::layout::{side_rail_layout, RAIL_CELLS};
use crate::style::{style, text_style};
use graphite_core::{
    rail_controls, rail_walk, RailControl, RailRequest, RailRole, RailState, Rect as PxRect,
    SpaceRef, Tokens,
};
use lunatui_core::{Rect, Size};
use lunatui_runtime::{AccessibilityRole, Action, ControlMetadata, HitId};
use lunatui_widgets::{RenderCx, Widget};

/// One row of space chips followed by the `+ New space` button.
pub struct SideRail<'a> {
    labels: &'a [&'a str],
    current: usize,
    tokens: &'a Tokens,
    controls: Option<(SideRailIds, RailState)>,
}

impl<'a> SideRail<'a> {
    /// Creates the widget; `current` indexes `labels`.
    #[must_use]
    pub fn new(labels: &'a [&'a str], current: usize, tokens: &'a Tokens) -> Self {
        Self {
            labels,
            current,
            tokens,
            controls: None,
        }
    }

    /// Registers every part of the rail as a lunatui named control when the frame's
    /// [`RenderCx`] has a hit map: each space chip, each close mark the rail's edge does not
    /// cut off, and `+ New space` when it fits, with the ids `ids` gives them and the focus in
    /// `state`. The rail is laid out as [`side_rail_layout`] lays it out for the area. Drawing
    /// does not change.
    #[must_use]
    pub fn controls(mut self, ids: SideRailIds, state: RailState) -> Self {
        self.controls = Some((ids, state));
        self
    }

    fn register(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let Some((ids, state)) = self.controls else {
            return;
        };
        let layout = side_rail_layout(area.width, area.height, self.labels, self.current);
        for control in rail_controls(&layout, state) {
            let (Some(id), Some(cells)) = (ids.id(control.control), cell_rect(area, control.rect))
            else {
                continue;
            };
            let role = match control.role {
                RailRole::Tab => AccessibilityRole::Tab,
                RailRole::Button => AccessibilityRole::Button,
            };
            cx.register_control(Some(id), cells, 0, || {
                ControlMetadata::new(control.name, role).selected(control.selected)
            });
        }
    }
}

/// The [`HitId`] of each rail control, counted up from `first`: `+ New space` gets `first`,
/// space `n` gets `first + 1 + 2n` and its close mark the id after that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideRailIds {
    first: HitId,
}

impl SideRailIds {
    /// Ids that start at `first`. Keep the ids after it free for the rail.
    #[must_use]
    pub const fn new(first: HitId) -> Self {
        Self { first }
    }

    /// The id of `control`, or `None` when it would overflow.
    #[must_use]
    pub fn id(&self, control: RailControl) -> Option<HitId> {
        let offset = match control {
            RailControl::NewSpace => 0,
            RailControl::Space(index) => index.checked_mul(2)?.checked_add(1)?,
            RailControl::CloseSpace(index) => index.checked_mul(2)?.checked_add(2)?,
        };
        let offset = u32::try_from(offset).ok()?;
        self.first.0.checked_add(offset).map(HitId)
    }

    /// The control `id` names, or `None` for an id before `first`. It does not check that the
    /// layout shows the control; [`graphite_core::rail_request`] does.
    #[must_use]
    pub fn control(&self, id: HitId) -> Option<RailControl> {
        let offset = usize::try_from(id.0.checked_sub(self.first.0)?).ok()?;
        Some(match offset {
            0 => RailControl::NewSpace,
            n if n % 2 == 1 => RailControl::Space((n - 1) / 2),
            n => RailControl::CloseSpace((n - 2) / 2),
        })
    }
}

/// The core request a lunatui agent's `action` on `control` stands for, so a host passes an
/// agent's request to [`graphite_core::rail_request`] and gets what the same press gives.
///
/// | Control | Action | Request |
/// |---|---|---|
/// | any | `Focus` | [`RailRequest::Focus`] |
/// | a space chip | `Select` | [`RailRequest::SelectSpace`] |
/// | a close mark | `Activate` | [`RailRequest::CloseSpace`] |
/// | `+ New space` | `Activate` | [`RailRequest::NewSpace`] |
///
/// Any other pair returns `None`: the rail does not reorder spaces, so the host handles that.
#[must_use]
pub fn side_rail_request(control: RailControl, action: &Action) -> Option<RailRequest<'static>> {
    match (control, action) {
        (control, Action::Focus) => Some(RailRequest::Focus(control)),
        (RailControl::Space(index), Action::Select) => {
            Some(RailRequest::SelectSpace(SpaceRef::Index(index)))
        }
        (RailControl::CloseSpace(index), Action::Activate) => {
            Some(RailRequest::CloseSpace(SpaceRef::Index(index)))
        }
        (RailControl::NewSpace, Action::Activate) => Some(RailRequest::NewSpace),
        _ => None,
    }
}

impl Widget for SideRail<'_> {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let t = self.tokens;
        if area.width == 0 || area.height == 0 {
            return;
        }
        fill(cx, area, style(t.muted, t.status_bar));
        if area.height > 1 {
            let rule = Rect::new(area.x, area.y, area.width, 1);
            fill(cx, rule, style(t.status_line, t.status_line));
        }
        let y = area.y + area.height / 2;
        let limit = area.x + area.width;
        let rail = PxRect::new(
            0,
            0,
            usize::from(area.width) * CELL_W,
            usize::from(area.height) * CELL_H,
        );
        let col = |px: usize| area.x + (px / CELL_W) as u16;
        let labels = self.labels;
        let plus = rail_walk(
            &CellMetrics,
            SCALE_MILLI,
            RAIL_CELLS,
            rail,
            labels,
            self.current,
            |chip| {
                let (fg, bg) = if chip.current {
                    (t.text_strong, t.chip_active)
                } else {
                    (t.muted, t.status_bar)
                };
                let x = col(chip.slot.x);
                let w = (chip.slot.w / CELL_W) as u16;
                if w > 0 {
                    fill(cx, Rect::new(x, y, w, 1), style(fg, bg));
                }
                let mut tx = x + 1;
                if chip.current {
                    text(cx, tx, y, limit, "●", style(t.working, bg));
                    tx += 2;
                }
                text(cx, tx, y, limit, labels[chip.index], text_style(fg, bg));
                if let Some(close) = chip.close {
                    text(cx, col(close.x), y, limit, "×", text_style(t.muted, bg));
                }
            },
        );
        if let Some(plus) = plus {
            text(
                cx,
                col(plus.x) + 1,
                y,
                limit,
                "+ New space",
                text_style(t.muted, t.status_bar),
            );
        }
        self.register(area, cx);
    }

    fn measure(&self, avail: Size) -> Size {
        Size::new(avail.width, 2.min(avail.height))
    }
}
