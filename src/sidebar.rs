//! Renderer-independent sidebar layout and hit testing.

use crate::{Dot, Face, Rect, TextMetrics, SIDEBAR_W};

const SIDEBAR_ROW_H: f32 = 24.0;
const SIDEBAR_ACTION_H: f32 = 30.0;
const SIDEBAR_FOOT_PAD: f32 = 8.0;
const SIDEBAR_THUMB_W: f32 = 6.0;
const SIDEBAR_THUMB_MIN: f32 = 24.0;
const ARRANGE_SEG_W: f32 = 32.0;
const ARRANGE_H: f32 = 28.0;
const ARRANGE_INSET: f32 = 2.0;

/// Design text size, in pixels, that [`sidebar_row_parts`] measures labels and badges at.
pub const SIDEBAR_TEXT: f32 = 13.0;

/// Arrangement controls in their fixed display order.
pub const SIDEBAR_ARRANGE: [&str; 3] = ["Single", "Split", "Grid"];
/// Sidebar footer actions in their fixed display order.
pub const SIDEBAR_ACTIONS: [&str; 3] = ["+ New tab", "+ New space", "Commands"];

/// One row of host-provided sidebar content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarRow<'a> {
    /// The physical slot assigned by [`sidebar_layout`].
    pub slot: Rect,
    /// Tree depth used by the host painter for indentation.
    pub depth: usize,
    /// Optional space collapse state.
    pub chevron: Option<bool>,
    /// Optional tab status dot.
    pub dot: Option<Dot>,
    /// Display label supplied by the host.
    pub label: &'a str,
    /// Mail badge count; zero suppresses the badge.
    pub mail: u32,
    /// Needs-you badge count; zero suppresses the badge.
    pub needs_you: usize,
    /// Whether this row is selected.
    pub selected: bool,
    /// Whether this row is hovered.
    pub hovered: bool,
}

/// Fixed sidebar panel geometry and visible row slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarLayout {
    /// Full sidebar column rectangle.
    pub column: Rect,
    /// Title/header band.
    pub head: Rect,
    /// Scrollable row viewport.
    pub list: Rect,
    /// Physical row slots currently visible.
    pub rows: Vec<Rect>,
    /// Scroll thumb, when the rows overflow the viewport.
    pub thumb: Option<Rect>,
    /// Footer action region.
    pub foot: Rect,
    /// Footer action slots in [`SIDEBAR_ACTIONS`] order.
    pub actions: [Rect; 3],
    /// Absolute index of the first visible row.
    pub first_row: usize,
}

/// Sidebar header geometry over the panes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarHeaderLayout {
    /// Full header span.
    pub span: Rect,
    /// Breadcrumb region left of the arrangement controls.
    pub crumb: Rect,
    /// Fixed arrangement-control track.
    pub track: Rect,
    /// Arrangement buttons in [`SIDEBAR_ARRANGE`] order.
    pub buttons: [Rect; 3],
}

/// Index-only sidebar hit targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarHit {
    /// A visible row slot index.
    Row(usize),
    /// A footer action slot index.
    Action(usize),
    /// An arrangement button slot index.
    Arrange(usize),
    /// The sidebar collapse/expand toggle.
    Toggle,
    /// The scrollbar thumb.
    Thumb,
}

/// Computes sidebar panel, row, thumb, and action geometry.
pub fn sidebar_layout(
    scale_milli: u32,
    column: Rect,
    row_count: usize,
    scroll: usize,
) -> SidebarLayout {
    let p = |design: f32| crate::scale_px(design, scale_milli);
    let head_h = crate::TABS_BAR_H.px(scale_milli);
    let action_h = p(SIDEBAR_ACTION_H);
    let foot_h = action_h
        .saturating_mul(SIDEBAR_ACTIONS.len())
        .saturating_add(p(SIDEBAR_FOOT_PAD));
    let head = Rect::new(column.x, column.y, column.w, head_h.min(column.h));
    let foot_h = foot_h.min(column.h.saturating_sub(head.h));
    let foot = Rect::new(
        column.x,
        column.y.saturating_add(column.h).saturating_sub(foot_h),
        column.w,
        foot_h,
    );
    let list_y = head.y.saturating_add(head.h);
    let list = Rect::new(column.x, list_y, column.w, foot.y.saturating_sub(list_y));
    let row_h = p(SIDEBAR_ROW_H).max(1);
    let visible = list.h / row_h;
    let max_scroll = row_count.saturating_sub(visible.max(1));
    let first_row = scroll.min(max_scroll).min(row_count);
    let mut rows = Vec::new();
    for index in 0..row_count.saturating_sub(first_row) {
        let y = list.y.saturating_add(index.saturating_mul(row_h));
        if y.saturating_add(row_h) > list.y.saturating_add(list.h) {
            break;
        }
        rows.push(Rect::new(list.x, y, list.w, row_h));
    }
    let total_h = row_count.saturating_mul(row_h);
    let thumb = if total_h > list.h && list.h > 0 {
        let thumb_h = ((list.h as f32 * list.h as f32) / total_h as f32)
            .ceil()
            .max(p(SIDEBAR_THUMB_MIN) as f32) as usize;
        let thumb_h = thumb_h.min(list.h);
        let travel = list.h.saturating_sub(thumb_h);
        let thumb_y = if max_scroll == 0 {
            list.y
        } else {
            list.y.saturating_add(
                travel
                    .saturating_mul(first_row)
                    .checked_div(max_scroll)
                    .unwrap_or(0),
            )
        };
        let thumb_w = p(SIDEBAR_THUMB_W).min(list.w);
        Some(Rect::new(
            list.x.saturating_add(list.w).saturating_sub(thumb_w),
            thumb_y,
            thumb_w,
            thumb_h,
        ))
    } else {
        None
    };
    let mut actions = [Rect::new(0, 0, 0, 0); 3];
    for (index, slot) in actions.iter_mut().enumerate() {
        *slot = Rect::new(
            foot.x,
            foot.y
                .saturating_add(p(SIDEBAR_FOOT_PAD))
                .saturating_add(index.saturating_mul(action_h)),
            foot.w,
            action_h.min(foot.h.saturating_sub(p(SIDEBAR_FOOT_PAD))),
        );
    }
    SidebarLayout {
        column,
        head,
        list,
        rows,
        thumb,
        foot,
        actions,
        first_row,
    }
}

/// Pairs absolute input rows with their visible physical slots.
pub fn sidebar_rows_in_view<'a, T>(
    rows: &'a [T],
    layout: &SidebarLayout,
) -> Vec<(usize, &'a T, Rect)> {
    rows.iter()
        .enumerate()
        .skip(layout.first_row)
        .take(layout.rows.len())
        .zip(layout.rows.iter().copied())
        .map(|((index, row), slot)| (index, row, slot))
        .collect()
}

/// Computes the sidebar header breadcrumb and fixed arrangement track.
pub fn sidebar_header_layout(scale_milli: u32, span: Rect) -> SidebarHeaderLayout {
    let p = |design: f32| crate::scale_px(design, scale_milli);
    let inset = p(ARRANGE_INSET);
    let seg_w = p(ARRANGE_SEG_W);
    let track_h = p(ARRANGE_H);
    let track_w = seg_w
        .saturating_mul(SIDEBAR_ARRANGE.len())
        .saturating_add(inset.saturating_mul(2));
    let track = Rect::new(
        span.right().saturating_sub(p(12.0)).saturating_sub(track_w),
        span.y.saturating_add(span.h.saturating_sub(track_h) / 2),
        track_w,
        track_h,
    );
    let mut buttons = [Rect::new(0, 0, 0, 0); 3];
    for (index, slot) in buttons.iter_mut().enumerate() {
        *slot = Rect::new(
            track
                .x
                .saturating_add(inset)
                .saturating_add(index.saturating_mul(seg_w)),
            track.y.saturating_add(inset),
            seg_w,
            track_h.saturating_sub(inset.saturating_mul(2)),
        );
    }
    let crumb_x = span.x.saturating_add(p(12.0));
    let crumb = Rect::new(
        crumb_x,
        span.y,
        track.x.saturating_sub(p(8.0)).saturating_sub(crumb_x),
        span.h,
    );
    SidebarHeaderLayout {
        span,
        crumb,
        track,
        buttons,
    }
}

/// Computes the sidebar collapse/expand toggle rectangle.
pub fn sidebar_toggle_rect(scale_milli: u32, column: Rect, head: Rect, dock_right: bool) -> Rect {
    let p = |design: f32| crate::scale_px(design, scale_milli);
    let size = p(18.0).clamp(12, column.w.max(12));
    let inset = p(10.0);
    let y = head.y + head.h.saturating_sub(size) / 2;
    let x = if dock_right {
        column.x.saturating_add(inset)
    } else {
        column.right().saturating_sub(inset.saturating_add(size))
    };
    Rect::new(x, y, size.min(column.w), size.min(head.h.max(1)))
}

/// Resolves a physical point with thumb-first sidebar hit precedence.
pub fn sidebar_hit(
    rows: &[Rect],
    actions: &[Rect; 3],
    arrange: &[Rect; 3],
    thumb: Option<Rect>,
    toggle: Rect,
    px: usize,
    py: usize,
) -> Option<SidebarHit> {
    if thumb.is_some_and(|rect| rect.contains(px, py)) {
        return Some(SidebarHit::Thumb);
    }
    if toggle.contains(px, py) {
        return Some(SidebarHit::Toggle);
    }
    if let Some(index) = rows.iter().position(|rect| rect.contains(px, py)) {
        return Some(SidebarHit::Row(index));
    }
    if let Some(index) = actions.iter().position(|rect| rect.contains(px, py)) {
        return Some(SidebarHit::Action(index));
    }
    arrange
        .iter()
        .position(|rect| rect.contains(px, py))
        .map(SidebarHit::Arrange)
}

/// Returns the final scroll offset for the given sidebar height and row count.
pub fn sidebar_max_scroll(scale_milli: u32, column_h: usize, row_count: usize) -> usize {
    sidebar_layout(
        scale_milli,
        Rect::new(0, 0, SIDEBAR_W.px(scale_milli), column_h),
        row_count,
        usize::MAX,
    )
    .first_row
}

/// Spacing of the parts inside a sidebar row, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidebarRowSpacing {
    /// Room before the chevron of a row at depth zero, and after the badge.
    pub pad: usize,
    /// Extra room before the chevron for each level of depth.
    pub indent: usize,
    /// Room for the chevron, and again for the dot, before the label.
    pub mark: usize,
    /// Room between the label and the badge.
    pub gap: usize,
}

/// The count badge a sidebar row shows at its right end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarBadge {
    /// How many panes in the row need the user; shown instead of mail.
    NeedsYou(usize),
    /// How many unread messages the row has.
    Mail(u32),
}

impl SidebarBadge {
    /// The badge `row` shows: needs-you when its count is set, else mail when that is, else none.
    #[must_use]
    pub fn of(row: &SidebarRow<'_>) -> Option<Self> {
        if row.needs_you > 0 {
            Some(Self::NeedsYou(row.needs_you))
        } else if row.mail > 0 {
            Some(Self::Mail(row.mail))
        } else {
            None
        }
    }

    /// The badge text, such as `2 needs you` or `3 mail`, built without allocating.
    #[must_use]
    pub fn text(self) -> BadgeText {
        use std::fmt::Write;
        let mut text = BadgeText {
            bytes: [0; 32],
            len: 0,
        };
        let _ = match self {
            Self::NeedsYou(count) => write!(text, "{count} needs you"),
            Self::Mail(count) => write!(text, "{count} mail"),
        };
        text
    }
}

/// The text of a [`SidebarBadge`], held on the stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadgeText {
    bytes: [u8; 32],
    len: usize,
}

impl BadgeText {
    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl std::fmt::Write for BadgeText {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        let slot = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        slot.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Where the parts of one sidebar row go, from [`sidebar_row_parts`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidebarRowParts {
    /// The chevron of a space row, cut at the row's end; `None` for a tab row or when it starts past the end.
    pub chevron: Option<Rect>,
    /// The status dot of a tab row, cut at the row's end; `None` when there is none or it starts past the end.
    pub dot: Option<Rect>,
    /// The room the label gets: from after the marks to the badge, or to the end padding.
    pub label: Rect,
    /// The part of the badge that shows; `None` when the row has no badge or none of it fits.
    pub badge: Option<Rect>,
    /// Whether the label is wider than its room, so it is drawn cut short.
    pub clipped: bool,
}

/// Places the chevron, dot, label and badge of `row` in `slot`, measuring text with `metrics` at
/// [`SIDEBAR_TEXT`] scaled by `scale_milli`.
///
/// The chevron starts after the padding and the indent for the row's depth; the dot follows one
/// mark later, and the label one more. The badge is right-aligned before the end padding and never
/// starts before the label; the label stops `gap` before the badge's full width.
pub fn sidebar_row_parts(
    metrics: &impl TextMetrics,
    scale_milli: u32,
    spacing: SidebarRowSpacing,
    slot: Rect,
    row: &SidebarRow<'_>,
) -> SidebarRowParts {
    let size = SIDEBAR_TEXT * scale_milli as f32 / 1000.0;
    let width = |text: &str| metrics.width(Face::Regular, size, text).ceil().max(0.0) as usize;
    let right = slot.right();
    let mark =
        |x: usize| (x < right).then(|| Rect::new(x, slot.y, spacing.mark.min(right - x), slot.h));
    let chevron_x = slot
        .x
        .saturating_add(spacing.pad)
        .saturating_add(spacing.indent.saturating_mul(row.depth));
    let dot_x = chevron_x.saturating_add(spacing.mark);
    let label_x = dot_x.saturating_add(spacing.mark);
    let mut end = right.saturating_sub(spacing.pad);
    let mut badge = None;
    if let Some(kind) = SidebarBadge::of(row) {
        let w = width(kind.text().as_str());
        let x = end.saturating_sub(w).max(label_x);
        if x < end {
            badge = Some(Rect::new(x, slot.y, end - x, slot.h));
        }
        end = end.saturating_sub(w.saturating_add(spacing.gap));
    }
    let label = Rect::new(label_x, slot.y, end.saturating_sub(label_x), slot.h);
    SidebarRowParts {
        chevron: row.chevron.and_then(|_| mark(chevron_x)),
        dot: row.dot.and_then(|_| mark(dot_x)),
        label,
        badge,
        clipped: width(row.label) > label.w,
    }
}

/// One visible row of a [`SidebarView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidebarItem {
    /// The row's index in the host's full list.
    pub index: usize,
    /// The row's slot in the list.
    pub slot: Rect,
    /// Where its parts go.
    pub parts: SidebarRowParts,
}

/// The sidebar as laid out for one frame: the panel, every host row with its full label, and the
/// parts of the rows that show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidebarView<'a> {
    /// The panel layout the view was built from.
    pub layout: SidebarLayout,
    /// Every row the host passed, shown or not, with its full label.
    pub rows: Vec<SidebarRow<'a>>,
    /// The rows that show, top to bottom.
    pub items: Vec<SidebarItem>,
    /// How many rows are scrolled out above the list.
    pub above: usize,
    /// How many rows are scrolled out below the list.
    pub below: usize,
}

impl SidebarView<'_> {
    /// The footer action slots that show, as `(index in SIDEBAR_ACTIONS, slot)`: those with room
    /// that start inside the column. A short column leaves the later ones below its end.
    pub fn actions(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        let bottom = self.layout.column.y.saturating_add(self.layout.column.h);
        self.layout
            .actions
            .iter()
            .copied()
            .enumerate()
            .filter(move |(_, slot)| slot.w > 0 && slot.h > 0 && slot.y < bottom)
    }

    /// The visible item of the row at `index`, if it shows.
    #[must_use]
    pub fn item(&self, index: usize) -> Option<&SidebarItem> {
        self.items.iter().find(|item| item.index == index)
    }
}

/// Builds the [`SidebarView`] of `layout` with the host's full list of `rows`, placing each
/// visible row's parts with [`sidebar_row_parts`].
pub fn sidebar_view<'a>(
    metrics: &impl TextMetrics,
    scale_milli: u32,
    spacing: SidebarRowSpacing,
    layout: &SidebarLayout,
    rows: &[SidebarRow<'a>],
) -> SidebarView<'a> {
    let items: Vec<SidebarItem> = sidebar_rows_in_view(rows, layout)
        .into_iter()
        .map(|(index, row, slot)| SidebarItem {
            index,
            slot,
            parts: sidebar_row_parts(metrics, scale_milli, spacing, slot, row),
        })
        .collect();
    let above = layout.first_row.min(rows.len());
    SidebarView {
        layout: layout.clone(),
        rows: rows.to_vec(),
        above,
        below: rows.len() - above - items.len(),
        items,
    }
}

/// What a point on the sidebar column is over, from [`sidebar_target`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarTarget {
    /// The scroll thumb.
    Thumb,
    /// A visible row, by its index in the host's full list, and whether the point is on its chevron.
    Row {
        /// The row's index in the host's full list.
        index: usize,
        /// Whether the point is on the row's chevron.
        chevron: bool,
    },
    /// A footer action, by its index in [`SIDEBAR_ACTIONS`].
    Action(usize),
}

/// Resolves a point on the sidebar column: the thumb first, then a row (and its chevron), then a
/// footer action. The head, the empty list below the rows and anything off the column give `None`.
#[must_use]
pub fn sidebar_target(view: &SidebarView<'_>, px: usize, py: usize) -> Option<SidebarTarget> {
    if view.layout.thumb.is_some_and(|rect| rect.contains(px, py)) {
        return Some(SidebarTarget::Thumb);
    }
    if let Some(item) = view.items.iter().find(|item| item.slot.contains(px, py)) {
        return Some(SidebarTarget::Row {
            index: item.index,
            chevron: item.parts.chevron.is_some_and(|rect| rect.contains(px, py)),
        });
    }
    view.actions()
        .find(|(_, slot)| slot.contains(px, py))
        .map(|(index, _)| SidebarTarget::Action(index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_panel_splits_title_list_and_three_actions() {
        let layout = sidebar_layout(1000, Rect::new(0, 0, 256, 600), 4, 0);
        assert_eq!(layout.head, Rect::new(0, 0, 256, 44));
        assert_eq!(layout.foot, Rect::new(0, 502, 256, 98));
        assert_eq!(layout.list, Rect::new(0, 44, 256, 458));
        assert_eq!(
            layout.rows,
            vec![
                Rect::new(0, 44, 256, 24),
                Rect::new(0, 68, 256, 24),
                Rect::new(0, 92, 256, 24),
                Rect::new(0, 116, 256, 24),
            ]
        );
        assert_eq!(layout.thumb, None);
        assert_eq!(
            layout.actions,
            [
                Rect::new(0, 510, 256, 30),
                Rect::new(0, 540, 256, 30),
                Rect::new(0, 570, 256, 30),
            ]
        );
        assert_eq!(layout.first_row, 0);
        assert_eq!(SIDEBAR_ACTIONS, ["+ New tab", "+ New space", "Commands"]);
    }

    #[test]
    fn sidebar_scroll_clamps_and_thumbs_overflow() {
        let top = sidebar_layout(1000, Rect::new(0, 0, 256, 600), 60, 0);
        assert_eq!(top.rows.len(), 19);
        assert_eq!(top.thumb, Some(Rect::new(250, 44, 6, 146)));
        assert_eq!(top.first_row, 0);

        let bottom = sidebar_layout(1000, Rect::new(0, 0, 256, 600), 60, usize::MAX);
        assert_eq!(bottom.rows.len(), 19);
        assert_eq!(bottom.thumb, Some(Rect::new(250, 356, 6, 146)));
        assert_eq!(bottom.first_row, 41);
    }

    #[test]
    fn sidebar_rows_in_view_follow_scrolled_layout_slots() {
        let rows: Vec<usize> = (0..60).collect();
        let layout = sidebar_layout(1000, Rect::new(0, 0, 256, 600), rows.len(), usize::MAX);
        let visible = sidebar_rows_in_view(&rows, &layout);
        assert_eq!(visible.len(), 19);
        assert_eq!(
            (visible[0].0, *visible[0].1, visible[0].2),
            (41, 41, Rect::new(0, 44, 256, 24))
        );
        assert_eq!(
            (visible[18].0, *visible[18].1, visible[18].2),
            (59, 59, Rect::new(0, 476, 256, 24))
        );
    }

    #[test]
    fn sidebar_header_puts_buttons_right_of_crumb() {
        let header = sidebar_header_layout(1000, Rect::new(256, 0, 1024, 44));
        assert_eq!(header.track, Rect::new(1168, 8, 100, 28));
        assert_eq!(
            header.buttons,
            [
                Rect::new(1170, 10, 32, 24),
                Rect::new(1202, 10, 32, 24),
                Rect::new(1234, 10, 32, 24),
            ]
        );
        assert_eq!(header.crumb, Rect::new(268, 0, 892, 44));
        assert!(header.crumb.right() + 8 <= header.track.x);
    }

    #[test]
    fn arrange_control_is_a_fixed_track_of_equal_segments() {
        let one = sidebar_header_layout(1000, Rect::new(256, 0, 1024, 44));
        assert_eq!(one.track, Rect::new(1168, 8, 100, 28));

        let one_half = sidebar_header_layout(1500, Rect::new(256, 0, 1024, 66));
        assert_eq!(one_half.track, Rect::new(1112, 12, 150, 42));
        assert_eq!(
            one_half.buttons,
            [
                Rect::new(1115, 15, 48, 36),
                Rect::new(1163, 15, 48, 36),
                Rect::new(1211, 15, 48, 36),
            ]
        );

        let two = sidebar_header_layout(2000, Rect::new(256, 0, 1024, 88));
        assert_eq!(two.track, Rect::new(1056, 16, 200, 56));
        assert_eq!(
            two.buttons,
            [
                Rect::new(1060, 20, 64, 48),
                Rect::new(1124, 20, 64, 48),
                Rect::new(1188, 20, 64, 48),
            ]
        );
    }

    #[test]
    fn sidebar_hit_prefers_thumb_then_rows_then_buttons() {
        let rows = [
            Rect::new(0, 44, 256, 24),
            Rect::new(0, 68, 256, 24),
            Rect::new(0, 92, 256, 24),
            Rect::new(0, 116, 256, 24),
        ];
        let actions = [
            Rect::new(0, 510, 256, 30),
            Rect::new(0, 540, 256, 30),
            Rect::new(0, 570, 256, 30),
        ];
        let arrange = [
            Rect::new(1170, 10, 32, 24),
            Rect::new(1202, 10, 32, 24),
            Rect::new(1234, 10, 32, 24),
        ];
        let thumb = Some(Rect::new(250, 44, 6, 146));
        let toggle = Rect::new(228, 13, 18, 18);
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 251, 46),
            Some(SidebarHit::Thumb)
        );
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 4, 128),
            Some(SidebarHit::Row(3))
        );
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 4, 544),
            Some(SidebarHit::Action(1))
        );
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 1174, 14),
            Some(SidebarHit::Arrange(0))
        );
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 900, 500),
            None
        );
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 0, 0),
            None
        );
        assert_eq!(
            sidebar_hit(&rows, &actions, &arrange, thumb, toggle, 230, 22),
            Some(SidebarHit::Toggle)
        );
    }

    #[test]
    fn sidebar_toggle_clips_to_header_and_column_bounds() {
        let short_column = Rect::new(0, 0, 256, 10);
        let short_toggle = sidebar_toggle_rect(1000, short_column, short_column, false);
        assert_eq!(short_toggle, Rect::new(228, 0, 18, 10));
        assert_eq!(
            sidebar_hit(
                &[],
                &[Rect::default(); 3],
                &[Rect::default(); 3],
                None,
                short_toggle,
                230,
                15,
            ),
            None
        );

        let narrow = Rect::new(0, 0, 5, 44);
        let narrow_toggle = sidebar_toggle_rect(1000, narrow, narrow, false);
        assert_eq!(narrow_toggle, Rect::new(0, 16, 5, 12));
        assert_eq!(
            sidebar_hit(
                &[],
                &[Rect::default(); 3],
                &[Rect::default(); 3],
                None,
                narrow_toggle,
                2,
                20,
            ),
            Some(SidebarHit::Toggle)
        );
    }

    #[test]
    fn sidebar_max_scroll_is_the_last_page_offset() {
        assert_eq!(sidebar_max_scroll(1000, 600, 4), 0);
        assert_eq!(sidebar_max_scroll(1000, 600, 60), 41);
        assert_eq!(sidebar_max_scroll(2000, 600, 60), 54);
    }

    struct Mono;

    impl TextMetrics for Mono {
        fn width(&self, _face: Face, _px: f32, text: &str) -> f32 {
            (text.chars().count() * 8) as f32
        }
    }

    const CELLS: SidebarRowSpacing = SidebarRowSpacing {
        pad: 8,
        indent: 16,
        mark: 16,
        gap: 8,
    };

    fn entry(label: &str, depth: usize, chevron: Option<bool>) -> SidebarRow<'_> {
        SidebarRow {
            slot: Rect::new(0, 0, 0, 0),
            depth,
            chevron,
            dot: chevron.is_none().then_some(Dot::Idle),
            label,
            mail: 0,
            needs_you: 0,
            selected: false,
            hovered: false,
        }
    }

    fn seven() -> Vec<SidebarRow<'static>> {
        (0..7)
            .map(|i| {
                entry(
                    ["r0", "r1", "r2", "r3", "r4", "r5", "r6"][i],
                    i % 2,
                    (i % 2 == 0).then_some(i % 4 == 0),
                )
            })
            .collect()
    }

    // 44 px head, four 24 px rows, then three 30 px actions under 8 px of padding.
    fn view_of<'a>(rows: &[SidebarRow<'a>], scroll: usize, h: usize) -> SidebarView<'a> {
        let layout = sidebar_layout(1000, Rect::new(0, 0, 256, h), rows.len(), scroll);
        sidebar_view(&Mono, 1000, CELLS, &layout, rows)
    }

    #[test]
    fn row_parts_place_the_marks_label_and_badge() {
        let slot = Rect::new(0, 30, 200, 24);
        let space = SidebarRow {
            mail: 3,
            ..entry("build", 1, Some(true))
        };
        let parts = sidebar_row_parts(&Mono, 1000, CELLS, slot, &space);
        assert_eq!(parts.chevron, Some(Rect::new(24, 30, 16, 24)));
        assert_eq!(parts.dot, None);
        // "3 mail" is 48 px, right-aligned before the 8 px end padding; the label stops 8 px before it.
        assert_eq!(parts.badge, Some(Rect::new(144, 30, 48, 24)));
        assert_eq!(parts.label, Rect::new(56, 30, 80, 24));
        assert!(!parts.clipped);

        let tab = SidebarRow {
            mail: 3,
            needs_you: 2,
            ..entry("builds", 1, None)
        };
        let parts = sidebar_row_parts(&Mono, 1000, CELLS, slot, &tab);
        assert_eq!(parts.chevron, None);
        assert_eq!(parts.dot, Some(Rect::new(40, 30, 16, 24)));
        // "2 needs you" (88 px) wins over mail, leaving the six-letter label 40 px.
        assert_eq!(parts.badge, Some(Rect::new(104, 30, 88, 24)));
        assert_eq!(parts.label, Rect::new(56, 30, 40, 24));
        assert!(parts.clipped);
        let fits = sidebar_row_parts(
            &Mono,
            1000,
            CELLS,
            slot,
            &SidebarRow {
                label: "build",
                ..tab
            },
        );
        assert!(!fits.clipped);

        let top = sidebar_row_parts(&Mono, 1000, CELLS, slot, &entry("main", 0, Some(false)));
        assert_eq!(top.chevron, Some(Rect::new(8, 30, 16, 24)));
        assert_eq!(top.label, Rect::new(40, 30, 152, 24));
        assert_eq!(top.badge, None);
    }

    #[test]
    fn row_parts_cut_the_label_and_badge_at_the_row_end() {
        let row = SidebarRow {
            mail: 3,
            ..entry("build", 1, None)
        };
        let at = |w| sidebar_row_parts(&Mono, 1000, CELLS, Rect::new(0, 0, w, 24), &row);
        // The badge may not start before the label, so it is cut at the end padding.
        let narrow = at(100);
        assert_eq!(narrow.badge, Some(Rect::new(56, 0, 36, 24)));
        assert_eq!(narrow.label.w, 0);
        assert!(narrow.clipped);
        // No badge fits and the dot is the last part that starts inside.
        let tight = at(60);
        assert_eq!(tight.badge, None);
        assert_eq!(tight.dot, Some(Rect::new(40, 0, 16, 24)));
        // The dot starts right at the end, then past it; nothing panics at an absurd depth.
        assert_eq!(
            (at(41).dot, at(40).dot),
            (Some(Rect::new(40, 0, 1, 24)), None)
        );
        assert_eq!(at(30).dot, None);
        let deep = SidebarRow {
            depth: usize::MAX,
            ..entry("x", 0, Some(true))
        };
        let parts = sidebar_row_parts(&Mono, 1000, CELLS, Rect::new(0, 0, 100, 24), &deep);
        assert_eq!((parts.chevron, parts.label.w), (None, 0));
        assert!(parts.clipped);
    }

    #[test]
    fn badges_prefer_needs_you_and_fit_any_count() {
        let row = |mail, needs_you| SidebarRow {
            mail,
            needs_you,
            ..entry("x", 0, None)
        };
        assert_eq!(SidebarBadge::of(&row(0, 0)), None);
        assert_eq!(SidebarBadge::of(&row(3, 0)), Some(SidebarBadge::Mail(3)));
        assert_eq!(
            SidebarBadge::of(&row(3, 2)),
            Some(SidebarBadge::NeedsYou(2))
        );
        assert_eq!(SidebarBadge::Mail(3).text().as_str(), "3 mail");
        assert_eq!(SidebarBadge::NeedsYou(2).text().as_str(), "2 needs you");
        assert_eq!(
            SidebarBadge::NeedsYou(usize::MAX).text().as_str(),
            format!("{} needs you", usize::MAX)
        );
        assert_eq!(
            SidebarBadge::Mail(u32::MAX).text().as_str(),
            format!("{} mail", u32::MAX)
        );
    }

    #[test]
    fn sidebar_view_keeps_every_row_and_counts_rows_scrolled_out() {
        let rows = seven();
        let view = view_of(&rows, 2, 238);
        assert_eq!(view.rows, rows);
        assert_eq!((view.above, view.below), (2, 1));
        let shown: Vec<_> = view
            .items
            .iter()
            .map(|item| (item.index, item.slot.y))
            .collect();
        assert_eq!(shown, [(2, 44), (3, 68), (4, 92), (5, 116)]);
        assert_eq!(
            view.item(3).map(|item| item.slot),
            Some(Rect::new(0, 68, 256, 24))
        );
        assert_eq!(view.item(1), None);
        // A scroll past the end stops at the last page.
        let end = view_of(&rows, 99, 238);
        assert_eq!((end.above, end.below, end.items.len()), (3, 0, 4));
        // Fewer rows than room, and no room for any row.
        let few = view_of(&rows[..2], 0, 238);
        assert_eq!((few.above, few.below, few.items.len()), (0, 0, 2));
        let none = view_of(&rows, 0, 150);
        assert_eq!((none.above, none.below, none.items.len()), (0, 7, 0));
    }

    #[test]
    fn sidebar_view_shows_only_the_actions_that_start_in_the_column() {
        let rows = seven();
        let shown = |h| view_of(&rows, 0, h).actions().collect::<Vec<_>>();
        assert_eq!(
            shown(238),
            [
                (0, Rect::new(0, 148, 256, 30)),
                (1, Rect::new(0, 178, 256, 30)),
                (2, Rect::new(0, 208, 256, 30)),
            ]
        );
        // A 16 px footer leaves 8 px for the first action; the others start past the column.
        assert_eq!(shown(60), [(0, Rect::new(0, 52, 256, 8))]);
        assert_eq!(shown(44), []);
    }

    #[test]
    fn sidebar_target_finds_the_thumb_rows_chevrons_and_actions() {
        let rows = seven();
        let view = view_of(&rows, 2, 238);
        let thumb = view.layout.thumb.expect("seven rows overflow four");
        assert_eq!(
            sidebar_target(&view, 252, thumb.y + 1),
            Some(SidebarTarget::Thumb)
        );
        // Rows answer with their index in the full list.
        let row = |index, chevron| Some(SidebarTarget::Row { index, chevron });
        assert_eq!(sidebar_target(&view, 128, 44 + 12), row(2, false));
        assert_eq!(sidebar_target(&view, 128, 68 + 12), row(3, false));
        // Row 2 is a space at depth 0: its chevron is at 8..24. Row 3 is a tab: no chevron.
        assert_eq!(sidebar_target(&view, 12, 44 + 12), row(2, true));
        assert_eq!(sidebar_target(&view, 23, 44 + 12), row(2, true));
        assert_eq!(sidebar_target(&view, 24, 44 + 12), row(2, false));
        assert_eq!(sidebar_target(&view, 30, 68 + 12), row(3, false));
        assert_eq!(
            sidebar_target(&view, 20, 178 + 15),
            Some(SidebarTarget::Action(1))
        );
        // The head, the footer's padding and points off the column hit nothing.
        assert_eq!(sidebar_target(&view, 10, 10), None);
        assert_eq!(sidebar_target(&view, 10, 143), None);
        assert_eq!(sidebar_target(&view, 300, 100), None);
        // A list shorter than its room leaves empty space below the last row.
        let two = view_of(&rows[..2], 0, 238);
        assert_eq!(sidebar_target(&two, 128, 44 + 48 + 4), None);
    }
}
