//! Rail and side-column geometry shared by Graphite hosts, and the layout and hit test of the
//! spaces rail.

use crate::{scale_px, Face, Rect, TextMetrics};

/// Rail chip height at 1× scale.
pub const RAIL_CHIP_H: f32 = 22.0;
/// Horizontal padding around rail chip labels at 1× scale.
pub const RAIL_CHIP_PAD_X: f32 = 9.0;
/// Rail chip text size at 1× scale.
pub const RAIL_TEXT: f32 = 12.0;
/// Rail status-dot diameter at 1× scale.
pub const RAIL_DOT: f32 = 6.0;
/// Rail chip close target width at 1× scale.
pub const RAIL_CLOSE_W: f32 = 18.0;
const RAIL_PLUS_LABEL: &str = "+ New space";

/// Returns the width of a spaces-rail chip, including its close target.
pub fn rail_chip_width<M: TextMetrics + ?Sized>(
    metrics: &M,
    scale_milli: u32,
    label: &str,
    current: bool,
) -> usize {
    let s = |design: f32| design * scale_milli as f32 / 1000.0;
    let dot = if current { s(RAIL_DOT) + s(7.0) } else { 0.0 };
    (s(RAIL_CHIP_PAD_X)
        + dot
        + metrics.width(Face::Regular, s(RAIL_TEXT), label)
        + s(6.0)
        + s(RAIL_CLOSE_W))
    .ceil() as usize
}

/// Returns the physical width of a rail chip's close target.
pub fn rail_close_width(scale_milli: u32) -> usize {
    crate::scale_px(RAIL_CLOSE_W, scale_milli)
}

/// Returns the width of the fixed `+ New space` rail button.
pub fn rail_plus_width<M: TextMetrics + ?Sized>(metrics: &M, scale_milli: u32) -> usize {
    let s = |design: f32| design * scale_milli as f32 / 1000.0;
    (2.0 * s(RAIL_CHIP_PAD_X) + metrics.width(Face::Regular, s(RAIL_TEXT), RAIL_PLUS_LABEL)).ceil()
        as usize
}

/// The spacing of a rail layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RailSpacing {
    /// Space before the first chip.
    pub pad: usize,
    /// Space after each chip.
    pub gap: usize,
    /// Every chip, close target and `+ New space` width is rounded down to a multiple of this:
    /// 1 for a pixel host, the cell width for a cell renderer.
    pub snap: usize,
}

impl RailSpacing {
    /// The spacing of a pixel host at `scale_milli`: 10 design pixels before the first chip, 4
    /// between chips, and no rounding.
    #[must_use]
    pub fn design(scale_milli: u32) -> Self {
        Self {
            pad: scale_px(10.0, scale_milli),
            gap: scale_px(4.0, scale_milli),
            snap: 1,
        }
    }

    fn snapped(self, width: usize) -> usize {
        match self.snap {
            0 | 1 => width,
            snap => width / snap * snap,
        }
    }
}

/// One space chip as laid out on the rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RailChip {
    /// The space's position in the host's list, from zero.
    pub index: usize,
    /// The part of the chip inside the rail, the rail's full height. The widgets draw the
    /// chip on its middle row.
    pub slot: Rect,
    /// The close target at the chip's end, or `None` when the rail's edge cuts it off.
    pub close: Option<Rect>,
    /// Whether this is the current space.
    pub current: bool,
    /// Whether the rail's edge cuts the chip short.
    pub clipped: bool,
}

/// The spaces rail as laid out for one width.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailLayout {
    /// The whole rail.
    pub rail: Rect,
    /// Every space label as the host gave it, shown or not, by index.
    pub labels: Vec<String>,
    /// The chips that start inside the rail, in order.
    pub chips: Vec<RailChip>,
    /// How many spaces, from the end, start past the rail's edge and have no chip.
    pub dropped: usize,
    /// The `+ New space` button, or `None` when it does not fit after every chip.
    pub plus: Option<Rect>,
}

/// Walks the rail's chips without allocating: calls `visit` for each chip that starts inside
/// `rail`, in order, and returns the `+ New space` button when it fits after every chip. A
/// chip that does not fit still takes its room, so the button shows only when every chip fits.
/// [`rail_layout`] collects the same walk; renderers that must not allocate call this.
pub fn rail_walk<M: TextMetrics + ?Sized>(
    metrics: &M,
    scale_milli: u32,
    spacing: RailSpacing,
    rail: Rect,
    labels: &[&str],
    current: usize,
    mut visit: impl FnMut(RailChip),
) -> Option<Rect> {
    let limit = rail.right();
    let close_w = spacing.snapped(rail_close_width(scale_milli));
    let mut x = rail.x.saturating_add(spacing.pad);
    for (index, label) in labels.iter().enumerate() {
        let is_current = index == current;
        let width = spacing.snapped(rail_chip_width(metrics, scale_milli, label, is_current));
        if x < limit && width > 0 {
            let shown = width.min(limit - x);
            let close_x = x + width - close_w.min(width);
            visit(RailChip {
                index,
                slot: Rect::new(x, rail.y, shown, rail.h),
                close: (close_x < limit)
                    .then(|| Rect::new(close_x, rail.y, (x + width).min(limit) - close_x, rail.h)),
                current: is_current,
                clipped: shown < width,
            });
        }
        x = x.saturating_add(width).saturating_add(spacing.gap);
    }
    let width = spacing.snapped(rail_plus_width(metrics, scale_milli));
    (x.saturating_add(width) <= limit).then(|| Rect::new(x, rail.y, width, rail.h))
}

/// Lays the spaces rail out in `rail`: a chip per label, the current one with its dot, then
/// `+ New space`.
pub fn rail_layout<M: TextMetrics + ?Sized>(
    metrics: &M,
    scale_milli: u32,
    spacing: RailSpacing,
    rail: Rect,
    labels: &[&str],
    current: usize,
) -> RailLayout {
    let mut chips = Vec::with_capacity(labels.len());
    let plus = rail_walk(
        metrics,
        scale_milli,
        spacing,
        rail,
        labels,
        current,
        |chip| chips.push(chip),
    );
    RailLayout {
        rail,
        labels: labels.iter().map(|label| (*label).to_owned()).collect(),
        dropped: labels.len() - chips.len(),
        chips,
        plus,
    }
}

/// What a point on the rail lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailHit {
    /// A space chip, and whether the point is on its close target.
    Chip {
        /// The space's position in the host's list.
        index: usize,
        /// Whether the point is on the chip's close target.
        close: bool,
    },
    /// The `+ New space` button.
    NewSpace,
}

/// Returns what the point (`px`, `py`) lands on, or `None` for the rail's empty space and
/// anything outside it.
#[must_use]
pub fn rail_hit(layout: &RailLayout, px: usize, py: usize) -> Option<RailHit> {
    if !layout.rail.contains(px, py) {
        return None;
    }
    for chip in &layout.chips {
        if chip.slot.contains(px, py) {
            return Some(RailHit::Chip {
                index: chip.index,
                close: chip.close.is_some_and(|close| close.contains(px, py)),
            });
        }
    }
    layout
        .plus
        .is_some_and(|plus| plus.contains(px, py))
        .then_some(RailHit::NewSpace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scale_px, side_chip_px, side_cols_for_px, side_footer_px, side_gap_px, side_header_px,
        side_pad_px, side_rail_px, side_thumb_min_px, side_thumb_px, RAIL_H,
    };

    struct OneCell;

    impl TextMetrics for OneCell {
        fn width(&self, _face: Face, _px: f32, text: &str) -> f32 {
            text.chars().count() as f32
        }
    }

    #[test]
    fn side_column_geometry_matches_source_at_one_and_two_x() {
        assert_eq!(RAIL_H.px(1000), 30);
        assert_eq!(RAIL_H.px(2000), 60);
        assert_eq!(side_rail_px(1000, 18), 220);
        assert_eq!(side_rail_px(2000, 18), 440);
        assert_eq!(side_rail_px(1000, 36), 440);
        assert_eq!(side_cols_for_px(220.0, 1000, 60), 18);
        assert_eq!(side_cols_for_px(440.0, 2000, 60), 18);
        assert_eq!(side_header_px(1000), 44);
        assert_eq!(side_header_px(2000), 88);
        assert_eq!(side_footer_px(1000), 56);
        assert_eq!(side_footer_px(2000), 112);
        assert_eq!(side_chip_px(1000, true), 44);
        assert_eq!(side_chip_px(2000, true), 88);
        assert_eq!(side_chip_px(1000, false), 28);
        assert_eq!(side_chip_px(2000, false), 56);
        assert_eq!(side_gap_px(1000), 4);
        assert_eq!(side_gap_px(2000), 8);
        assert_eq!(side_pad_px(1000), 8);
        assert_eq!(side_pad_px(2000), 16);
        assert_eq!(side_thumb_px(1000), 8);
        assert_eq!(side_thumb_px(2000), 16);
        assert_eq!(side_thumb_min_px(1000), 18);
        assert_eq!(side_thumb_min_px(2000), 36);
        assert_eq!(scale_px(RAIL_CHIP_H, 1000), 22);
        assert_eq!(scale_px(RAIL_CHIP_H, 2000), 44);
        assert_eq!(scale_px(RAIL_CHIP_PAD_X, 1000), 9);
        assert_eq!(scale_px(RAIL_CHIP_PAD_X, 2000), 18);
    }

    /// Six pixels per character at the rail's 12-pixel text.
    struct Half;

    impl TextMetrics for Half {
        fn width(&self, _face: Face, px: f32, text: &str) -> f32 {
            text.chars().count() as f32 * px / 2.0
        }
    }

    fn design(width: usize, labels: &[&str], current: usize) -> RailLayout {
        let rail = Rect::new(0, 100, width, 30);
        rail_layout(
            &Half,
            1000,
            RailSpacing::design(1000),
            rail,
            labels,
            current,
        )
    }

    #[test]
    fn rail_layout_places_chips_close_marks_and_new_space() {
        // main: 9 pad + 13 dot + 24 label + 6 + 18 close = 70; docs: 57; `+ New space`: 84.
        let layout = design(400, &["main", "docs"], 0);
        assert_eq!(layout.rail, Rect::new(0, 100, 400, 30));
        assert_eq!(layout.labels, ["main", "docs"]);
        assert_eq!(
            layout.chips,
            [
                RailChip {
                    index: 0,
                    slot: Rect::new(10, 100, 70, 30),
                    close: Some(Rect::new(62, 100, 18, 30)),
                    current: true,
                    clipped: false,
                },
                RailChip {
                    index: 1,
                    slot: Rect::new(84, 100, 57, 30),
                    close: Some(Rect::new(123, 100, 18, 30)),
                    current: false,
                    clipped: false,
                },
            ]
        );
        assert_eq!(layout.dropped, 0);
        assert_eq!(layout.plus, Some(Rect::new(145, 100, 84, 30)));
        assert_eq!(
            RailSpacing::design(2000),
            RailSpacing {
                pad: 20,
                gap: 8,
                snap: 1
            }
        );
    }

    #[test]
    fn rail_layout_clips_and_drops_chips_at_the_edge() {
        let labels = ["main", "docs", "ops"];
        // docs starts at 84 and needs 57: at 120 it is cut to 36 and its close mark is gone,
        // ops starts past the edge, and `+ New space` cannot fit after every chip.
        let narrow = design(120, &labels, 0);
        assert_eq!(narrow.chips.len(), 2);
        let docs = narrow.chips[1];
        assert_eq!(docs.slot, Rect::new(84, 100, 36, 30));
        assert!(docs.clipped);
        assert_eq!(docs.close, None);
        assert!(!narrow.chips[0].clipped);
        assert_eq!(narrow.dropped, 1);
        assert_eq!(narrow.plus, None);
        assert_eq!(narrow.labels, labels, "every label is kept, shown or not");
        // At 130 the first 7 pixels of docs' close mark are inside.
        let wider = design(130, &labels, 0);
        assert_eq!(wider.chips[1].close, Some(Rect::new(123, 100, 7, 30)));
        // Nothing fits in a rail no wider than the padding.
        let none = design(10, &labels, 0);
        assert!(none.chips.is_empty());
        assert_eq!(none.dropped, 3);
    }

    #[test]
    fn cell_spacing_lands_every_part_on_whole_cells() {
        let cells = RailSpacing {
            pad: 8,
            gap: 8,
            snap: 8,
        };
        let rail = Rect::new(0, 0, 400, 32);
        let layout = rail_layout(&Half, 1000, cells, rail, &["main", "docs"], 1);
        for chip in &layout.chips {
            let close = chip.close.expect("fits");
            for value in [chip.slot.x, chip.slot.w, close.x, close.w] {
                assert_eq!(value % 8, 0, "{chip:?}");
            }
        }
        // main 57 rounds down to 56; docs with its dot 70 rounds down to 64.
        assert_eq!(layout.chips[0].slot, Rect::new(8, 0, 56, 32));
        assert_eq!(layout.chips[1].slot, Rect::new(72, 0, 64, 32));
        assert_eq!(layout.chips[1].close, Some(Rect::new(120, 0, 16, 32)));
        assert_eq!(layout.plus, Some(Rect::new(144, 0, 80, 32)));
    }

    #[test]
    fn rail_walk_visits_what_rail_layout_collects() {
        let labels = ["main", "a-much-longer-space", "docs", "ops"];
        for width in [0, 10, 60, 100, 150, 200, 300, 500] {
            let rail = Rect::new(5, 0, width, 30);
            let spacing = RailSpacing::design(1000);
            let mut walked = Vec::new();
            let plus = rail_walk(&Half, 1000, spacing, rail, &labels, 2, |chip| {
                walked.push(chip)
            });
            let layout = rail_layout(&Half, 1000, spacing, rail, &labels, 2);
            assert_eq!(walked, layout.chips, "width {width}");
            assert_eq!(plus, layout.plus, "width {width}");
            assert_eq!(layout.chips.len() + layout.dropped, labels.len());
        }
    }

    #[test]
    fn rail_hit_finds_chips_close_marks_and_new_space() {
        let layout = design(400, &["main", "docs"], 0);
        assert_eq!(
            rail_hit(&layout, 10, 100),
            Some(RailHit::Chip {
                index: 0,
                close: false
            })
        );
        assert_eq!(
            rail_hit(&layout, 61, 129),
            Some(RailHit::Chip {
                index: 0,
                close: false
            })
        );
        assert_eq!(
            rail_hit(&layout, 62, 110),
            Some(RailHit::Chip {
                index: 0,
                close: true
            })
        );
        assert_eq!(
            rail_hit(&layout, 100, 110),
            Some(RailHit::Chip {
                index: 1,
                close: false
            })
        );
        assert_eq!(
            rail_hit(&layout, 140, 110),
            Some(RailHit::Chip {
                index: 1,
                close: true
            })
        );
        assert_eq!(rail_hit(&layout, 145, 110), Some(RailHit::NewSpace));
        // The gaps, the padding, the empty end and anything off the rail are nothing.
        for (px, py) in [
            (5, 110),
            (81, 110),
            (142, 110),
            (300, 110),
            (100, 99),
            (100, 130),
        ] {
            assert_eq!(rail_hit(&layout, px, py), None, "({px}, {py})");
        }
        // A cut-off close mark is not a target: the visible part of the chip is.
        let narrow = design(120, &["main", "docs"], 0);
        assert_eq!(
            rail_hit(&narrow, 119, 110),
            Some(RailHit::Chip {
                index: 1,
                close: false
            })
        );
    }

    #[test]
    fn rail_widths_use_the_injected_one_cell_measurement() {
        assert_eq!(rail_chip_width(&OneCell, 1000, "lab", false), 36);
        assert_eq!(rail_chip_width(&OneCell, 1000, "lab", true), 49);
        assert_eq!(rail_chip_width(&OneCell, 2000, "lab", false), 69);
        assert_eq!(rail_chip_width(&OneCell, 2000, "lab", true), 95);
        assert_eq!(rail_close_width(1000), 18);
        assert_eq!(rail_close_width(2000), 36);
        assert_eq!(rail_plus_width(&OneCell, 1000), 29);
        assert_eq!(rail_plus_width(&OneCell, 2000), 47);
    }
}
