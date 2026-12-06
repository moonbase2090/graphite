// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Core layouts computed with cell metrics so widgets land on whole cells.

use crate::cells::{CellMetrics, CELL_H, CELL_W, SCALE_MILLI};
use graphite_core::{
    bar_layout, legend_keys, rail_layout, sidebar_view, theme_picker_layout, BarLayout,
    LegendPaint, LegendRun, RailLayout, RailSpacing, Rect, SidebarLayout, SidebarRow,
    SidebarRowSpacing, SidebarView, TabText, ThemePickerLayout,
};

/// The rail spacing that lands every chip on whole cells: one cell before the first chip and
/// after each one, and widths rounded down to whole cells.
pub const RAIL_CELLS: RailSpacing = RailSpacing {
    pad: CELL_W,
    gap: CELL_W,
    snap: CELL_W,
};

/// Lays out the spaces rail across `cols` columns and `rows` rows, as [`crate::SideRail`] draws
/// it; `current` indexes `labels`.
pub fn side_rail_layout(cols: u16, rows: u16, labels: &[&str], current: usize) -> RailLayout {
    let rail = Rect::new(0, 0, usize::from(cols) * CELL_W, usize::from(rows) * CELL_H);
    rail_layout(&CellMetrics, SCALE_MILLI, RAIL_CELLS, rail, labels, current)
}

/// The sidebar row spacing the cell widgets draw with: one cell of padding at each end, two cells
/// of indent for each level of depth, two cells each for the chevron and the dot, and one cell
/// between the label and the badge.
pub const SIDEBAR_CELLS: SidebarRowSpacing = SidebarRowSpacing {
    pad: CELL_W,
    indent: 2 * CELL_W,
    mark: 2 * CELL_W,
    gap: CELL_W,
};

/// The [`SidebarView`] of `layout` with the host's full list of `rows`, measured as
/// [`crate::Sidebar`] draws them when the column sits on whole cells.
pub fn sidebar_cell_view<'a>(layout: &SidebarLayout, rows: &[SidebarRow<'a>]) -> SidebarView<'a> {
    sidebar_view(&CellMetrics, SCALE_MILLI, SIDEBAR_CELLS, layout, rows)
}

/// Lays out the tabs bar across `cols` columns.
pub fn tabs_bar_layout(cols: u16, space: &str, tabs: &[TabText], chord: &str) -> BarLayout {
    bar_layout(
        &CellMetrics,
        SCALE_MILLI,
        usize::from(cols) * CELL_W,
        0,
        space,
        tabs,
        chord,
    )
}

/// Packs legend runs into `cols` columns and `rows` rows ending at the bottom of a `height`-row area.
pub fn legend_layout(cols: u16, height: u16, rows: usize, runs: &[LegendRun]) -> LegendPaint {
    legend_keys(
        &CellMetrics,
        SCALE_MILLI,
        runs,
        usize::from(cols) * CELL_W,
        usize::from(height) * CELL_H,
        rows,
    )
}

/// Lays out the theme picker in a `cols` by `rows` window, if it fits.
pub fn picker_layout(
    cols: u16,
    rows: u16,
    row_count: usize,
    scroll: usize,
) -> Option<ThemePickerLayout> {
    theme_picker_layout(
        SCALE_MILLI,
        row_count,
        scroll,
        usize::from(cols) * CELL_W,
        usize::from(rows) * CELL_H,
    )
}
