//! Sidebar widget.

use crate::cells::{cell_rect, fill, mid_row, text, CellMetrics, CELL_H, CELL_W, SCALE_MILLI};
use crate::layout::SIDEBAR_CELLS;
use crate::style::{dot_color, style, text_style};
use graphite_core::{
    sidebar_row_parts, Rect as PxRect, SidebarBadge, SidebarLayout, SidebarRow, Tokens,
    SIDEBAR_ACTIONS,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

/// Draws a [`SidebarLayout`] with its visible rows.
pub struct Sidebar<'a> {
    layout: &'a SidebarLayout,
    rows: &'a [SidebarRow<'a>],
    tokens: &'a Tokens,
}

impl<'a> Sidebar<'a> {
    /// Creates the widget. `rows` is the full list; the layout's `first_row` picks the visible slice.
    pub fn new(layout: &'a SidebarLayout, rows: &'a [SidebarRow<'a>], tokens: &'a Tokens) -> Self {
        Self {
            layout,
            rows,
            tokens,
        }
    }
}

impl Widget for Sidebar<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (t, l) = (self.tokens, self.layout);
        let Some(column) = cell_rect(area, l.column) else {
            return;
        };
        fill(buf, column, style(t.text, t.bar));
        if let Some(head) = cell_rect(area, l.head) {
            let rule = Rect::new(head.x, head.bottom() - 1, head.width, 1);
            fill(buf, rule, style(t.bar_line, t.bar_line));
            text(
                buf,
                head.x + 1,
                mid_row(head),
                head.right(),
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
            fill(buf, r, style(fg, bg));
            let y = mid_row(r);
            let px = PxRect::new(
                usize::from(r.x) * CELL_W,
                usize::from(r.y) * CELL_H,
                usize::from(r.width) * CELL_W,
                usize::from(r.height) * CELL_H,
            );
            let parts = sidebar_row_parts(&CellMetrics, SCALE_MILLI, SIDEBAR_CELLS, px, row);
            let col = |px: usize| u16::try_from(px / CELL_W).unwrap_or(u16::MAX);
            let end = r.right();
            if let (Some(open), Some(at)) = (row.chevron, parts.chevron) {
                let mark = if open { "▾" } else { "▸" };
                text(buf, col(at.x), y, end, mark, text_style(t.muted, bg));
            }
            if let (Some(dot), Some(at)) = (row.dot, parts.dot) {
                text(buf, col(at.x), y, end, "●", style(dot_color(t, dot), bg));
            }
            if let (Some(badge), Some(at)) = (SidebarBadge::of(row), parts.badge) {
                let tone = match badge {
                    SidebarBadge::NeedsYou(_) => t.attention,
                    SidebarBadge::Mail(_) => t.unseen_text,
                };
                let label = badge.text();
                let (from, to) = (col(at.x), col(at.right()));
                text(buf, from, y, to, label.as_str(), text_style(tone, bg));
            }
            let (from, to) = (col(parts.label.x), col(parts.label.right()));
            text(buf, from, y, to, row.label, text_style(fg, bg));
        }
        if let Some(thumb) = l.thumb.and_then(|th| cell_rect(area, th)) {
            fill(buf, thumb, style(t.separator, t.separator));
        }
        if let Some(foot) = cell_rect(area, l.foot) {
            let rule = Rect::new(foot.x, foot.y, foot.width, 1);
            fill(buf, rule, style(t.status_line, t.status_line));
        }
        for (slot, label) in l.actions.iter().zip(SIDEBAR_ACTIONS) {
            if let Some(r) = cell_rect(area, *slot) {
                text(
                    buf,
                    r.x + 1,
                    mid_row(r),
                    r.right(),
                    label,
                    text_style(t.muted, t.bar),
                );
            }
        }
    }
}
