//! Spaces rail widget.

use crate::cells::{fill, text, CellMetrics, CELL_H, CELL_W, SCALE_MILLI};
use crate::layout::RAIL_CELLS;
use crate::style::{style, text_style};
use graphite_core::{rail_walk, Rect as PxRect, Tokens};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

/// One row of space chips followed by the `+ New space` button.
pub struct SideRail<'a> {
    labels: &'a [&'a str],
    current: usize,
    tokens: &'a Tokens,
}

impl<'a> SideRail<'a> {
    /// Creates the widget; `current` indexes `labels`.
    pub fn new(labels: &'a [&'a str], current: usize, tokens: &'a Tokens) -> Self {
        Self {
            labels,
            current,
            tokens,
        }
    }
}

impl Widget for SideRail<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let t = self.tokens;
        if area.is_empty() {
            return;
        }
        fill(buf, area, style(t.muted, t.status_bar));
        if area.height > 1 {
            let rule = Rect::new(area.x, area.y, area.width, 1);
            fill(buf, rule, style(t.status_line, t.status_line));
        }
        let y = area.y + area.height / 2;
        let limit = area.right();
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
                fill(buf, Rect::new(x, y, w, 1).intersection(area), style(fg, bg));
                let mut tx = x + 1;
                if chip.current {
                    text(buf, tx, y, limit, "●", style(t.working, bg));
                    tx += 2;
                }
                text(buf, tx, y, limit, labels[chip.index], text_style(fg, bg));
                if let Some(close) = chip.close {
                    text(buf, col(close.x), y, limit, "×", text_style(t.muted, bg));
                }
            },
        );
        if let Some(plus) = plus {
            text(
                buf,
                col(plus.x) + 1,
                y,
                limit,
                "+ New space",
                text_style(t.muted, t.status_bar),
            );
        }
    }
}
