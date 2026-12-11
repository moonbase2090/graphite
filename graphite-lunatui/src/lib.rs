// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Lunatui widgets for Graphite chrome, colored only from [`graphite_core::Tokens`].
//!
//! Graphite core lays chrome out in design pixels. This crate fixes a
//! cell-to-pixel ratio ([`CELL_W`] by [`CELL_H`]), measures text with
//! [`CellMetrics`], and draws the resulting layouts as lunatui widgets. It is
//! the lunatui counterpart of the `graphite-tui` Ratatui crate and renders
//! the same layouts cell for cell.
//!
//! ```
//! use graphite_core::{Dot, TabText, DARK};
//! use graphite_lunatui::{tabs_bar_layout, TabsBar};
//! use lunatui_core::{ClusterTable, Grid, Rect};
//! use lunatui_theme::{Theme, Variant};
//! use lunatui_widgets::{RenderCx, Widget};
//!
//! let tab = TabText {
//!     label: "build".into(),
//!     meta: None,
//!     dot: Dot::Working,
//!     attention: false,
//!     selected: true,
//! };
//! let layout = tabs_bar_layout(60, "Graphite", &[tab], "Ctrl K");
//! let theme = Theme::builtin(Variant::Dark);
//! let mut grid = Grid::new(60, 3);
//! let mut clusters = ClusterTable::new();
//! let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
//! TabsBar::new(&layout, &DARK).render(Rect::new(0, 0, 60, 3), &mut cx);
//! ```

#![warn(missing_docs, clippy::missing_errors_doc, clippy::missing_panics_doc)]

mod cells;
mod chrome;
mod layout;
mod legend;
mod pane;
mod picker;
mod side_rail;
mod sidebar;
mod style;
mod tabs_bar;

pub use cells::{CellMetrics, CELL_H, CELL_W, SCALE_MILLI};
pub use chrome::{Badge, Chip, StatusDot};
pub use layout::{
    legend_layout, picker_layout, side_rail_layout, sidebar_cell_view, tabs_bar_layout, RAIL_CELLS,
    SIDEBAR_CELLS,
};
pub use legend::Legend;
pub use pane::PaneChrome;
pub use picker::Picker;
pub use side_rail::{side_rail_request, SideRail, SideRailIds};
pub use sidebar::{sidebar_request, Sidebar, SidebarIds};
pub use tabs_bar::{tabs_bar_request, TabsBar, TabsBarIds};

/// The Quick start of each element page in `docs/elements` that only this crate has, compiled
/// and run as a doctest.
#[cfg(doctest)]
pub mod element_pages {
    /// The status dot page.
    #[doc = include_str!("../../docs/elements/status-dot.md")]
    pub struct StatusDotPage;
    /// The chip page.
    #[doc = include_str!("../../docs/elements/chip.md")]
    pub struct ChipPage;
    /// The badge page.
    #[doc = include_str!("../../docs/elements/badge.md")]
    pub struct BadgePage;
}
