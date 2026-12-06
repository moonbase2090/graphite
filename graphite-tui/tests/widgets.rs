//! Buffer-snapshot tests: one text snapshot per widget plus token color checks.
//! Run with `UPDATE_SNAPSHOTS=1` to rewrite the files in `tests/snapshots`.

use graphite_core::{contrast_ratio, sidebar_layout, SidebarBadge, Tokens};
use graphite_core::{Dot, LegendRun, PaneStatus, Rect as PxRect, SidebarRow, TabText, DARK, LIGHT};
use graphite_tui::{
    legend_layout, picker_layout, side_rail_layout, sidebar_cell_view, tabs_bar_layout, Legend,
    PaneChrome, Picker, SideRail, Sidebar, TabsBar, CELL_H, CELL_W,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;
use std::path::PathBuf;

fn rgb(c: [u8; 3]) -> Color {
    Color::Rgb(c[0], c[1], c[2])
}

fn text_of(buf: &Buffer) -> String {
    let a = buf.area;
    let mut out = String::new();
    for y in a.y..a.bottom() {
        let row: String = (a.x..a.right()).map(|x| buf[(x, y)].symbol()).collect();
        out.push_str(row.trim_end());
        out.push('\n');
    }
    out
}

fn check(name: &str, buf: &Buffer) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(format!("{name}.txt"));
    let got = text_of(buf);
    if std::env::var("UPDATE_SNAPSHOTS").is_ok_and(|v| !v.is_empty()) {
        std::fs::write(&path, &got).unwrap();
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(got, want, "snapshot {name} differs");
}

fn tabs() -> Vec<TabText> {
    vec![
        TabText {
            label: "build".into(),
            meta: Some("2".into()),
            dot: Dot::Working,
            attention: false,
            selected: true,
        },
        TabText {
            label: "review".into(),
            meta: None,
            dot: Dot::Attention,
            attention: true,
            selected: false,
        },
    ]
}

fn render_tabs(t: &Tokens) -> Buffer {
    let area = Rect::new(0, 0, 90, 3);
    let layout = tabs_bar_layout(90, "Graphite", &tabs(), "Ctrl K");
    let mut buf = Buffer::empty(area);
    TabsBar::new(&layout, t).render(area, &mut buf);
    buf
}

#[test]
fn tabs_bar_snapshot() {
    check("tabs_bar", &render_tabs(&DARK));
}

#[test]
fn tabs_bar_colors_come_from_tokens() {
    for t in [&DARK, &LIGHT] {
        let buf = render_tabs(t);
        let layout = tabs_bar_layout(90, "Graphite", &tabs(), "Ctrl K");
        let chip = layout.tabs[0].chip;
        let (cx, cy) = ((chip.x / CELL_W + 4) as u16, (chip.y / CELL_H + 1) as u16);
        assert_eq!(buf[(cx, cy)].bg, rgb(t.tab_active));
        assert_eq!(buf[(cx, cy)].fg, rgb(t.text_strong));
        assert_eq!(buf[((chip.x / CELL_W + 1) as u16, cy)].fg, rgb(t.working));
        assert_eq!(buf[(0, 0)].bg, rgb(t.bar));
        assert_eq!(buf[(5, 2)].bg, rgb(t.bar_line));
    }
}

#[test]
fn tabs_bar_resolves_text_per_conflicting_surface_and_keeps_dot_color() {
    let mut tokens = DARK;
    tokens.bar = [0, 0, 0];
    tokens.tab_active = [118, 118, 118];
    tokens.text_strong = [40, 40, 40];
    tokens.working = [21, 210, 91];
    let buf = render_tabs(&tokens);
    let layout = tabs_bar_layout(90, "Graphite", &tabs(), "Ctrl K");
    let chip = layout.tabs[0].chip;
    let y = (chip.y / CELL_H + 1) as u16;
    let dot = ((chip.x / CELL_W + 1) as u16, y);
    let label = ((chip.x / CELL_W + 3) as u16, y);
    let actual_bg = [118, 118, 118];
    let actual_ink = match buf[label].fg {
        Color::Rgb(r, g, b) => [r, g, b],
        other => panic!("expected truecolor text ink, got {other:?}"),
    };
    assert_eq!(buf[label].bg, rgb(actual_bg));
    assert!(contrast_ratio(actual_ink, actual_bg) >= 4.5);
    assert_ne!(actual_ink, tokens.text_strong);
    assert_eq!(buf[dot].fg, rgb(tokens.working));
    assert_eq!(buf[dot].bg, rgb(actual_bg));
}

#[test]
fn side_rail_snapshot_and_colors() {
    let area = Rect::new(0, 0, 60, 2);
    let mut buf = Buffer::empty(area);
    SideRail::new(&["main", "docs"], 0, &DARK).render(area, &mut buf);
    check("side_rail", &buf);
    assert_eq!(buf[(0, 1)].bg, rgb(DARK.status_bar));
    assert_eq!(buf[(3, 1)].bg, rgb(DARK.chip_active));
}

#[test]
fn side_rail_layout_matches_what_the_widget_draws() {
    let labels = ["main", "a-much-longer-space-name", "docs"];
    for cols in [6, 12, 20, 33, 45, 60, 90] {
        for current in [0, 1, 2] {
            let layout = side_rail_layout(cols, 2, &labels, current);
            let area = Rect::new(0, 0, cols, 2);
            let mut buf = Buffer::empty(area);
            SideRail::new(&labels, current, &DARK).render(area, &mut buf);
            let row = |from: usize, to: usize| -> String {
                (from..to.min(usize::from(cols)))
                    .map(|x| buf[(x as u16, 1)].symbol().to_owned())
                    .collect()
            };
            let case = format!("{cols} columns, current {current}");
            for chip in &layout.chips {
                let (x, w) = (chip.slot.x / CELL_W, chip.slot.w / CELL_W);
                let bg = if chip.current {
                    DARK.chip_active
                } else {
                    DARK.status_bar
                };
                for col in x..x + w {
                    assert_eq!(
                        buf[(col as u16, 1)].bg,
                        rgb(bg),
                        "{case}: chip {}",
                        chip.index
                    );
                }
                let drawn = row(x, x + w);
                let label = &labels[chip.index];
                let shown: String = label
                    .chars()
                    .take(drawn.chars().count().saturating_sub(4))
                    .collect();
                assert!(drawn.contains(&shown), "{case}: {drawn:?} shows {label:?}");
                assert_eq!(chip.current, drawn.contains('●'), "{case}");
                match chip.close {
                    Some(close) => {
                        assert_eq!(row(close.x / CELL_W, close.x / CELL_W + 1), "×", "{case}")
                    }
                    None => assert!(chip.clipped, "{case}"),
                }
            }
            let text = row(0, usize::from(cols));
            assert_eq!(
                layout.plus.is_some(),
                text.contains("+ New space"),
                "{case}: {text:?}"
            );
            if let Some(plus) = layout.plus {
                assert_eq!(
                    row(plus.x / CELL_W + 1, plus.x / CELL_W + 12),
                    "+ New space",
                    "{case}"
                );
            }
            assert_eq!(layout.chips.len() + layout.dropped, labels.len());
        }
    }
}

fn sidebar_rows() -> Vec<SidebarRow<'static>> {
    let row = |label, depth, selected, mail, needs_you, dot| SidebarRow {
        slot: PxRect::new(0, 0, 0, 0),
        depth,
        chevron: if depth == 0 { Some(true) } else { None },
        dot,
        label,
        mail,
        needs_you,
        selected,
        hovered: false,
    };
    vec![
        row("main", 0, false, 0, 0, Some(Dot::Idle)),
        row("build", 1, true, 3, 0, Some(Dot::Working)),
        row("review", 1, false, 0, 2, Some(Dot::Attention)),
    ]
}

#[test]
fn sidebar_snapshot_and_colors() {
    let area = Rect::new(0, 0, 32, 14);
    let layout = sidebar_layout(1000, PxRect::new(0, 0, 32 * CELL_W, 14 * CELL_H), 3, 0);
    let rows = sidebar_rows();
    let mut buf = Buffer::empty(area);
    Sidebar::new(&layout, &rows, &DARK).render(area, &mut buf);
    check("sidebar", &buf);
    let selected = layout.rows[1];
    let (x, y) = (1, (selected.y / CELL_H) as u16);
    assert_eq!(buf[(x, y)].bg, rgb(DARK.tab_active));
}

#[test]
fn sidebar_cell_view_matches_what_the_widget_draws() {
    let row = |label, depth, chevron, mail, needs_you| SidebarRow {
        slot: PxRect::new(0, 0, 0, 0),
        depth,
        chevron,
        dot: chevron.is_none().then_some(Dot::Working),
        label,
        mail,
        needs_you,
        selected: false,
        hovered: false,
    };
    let rows = [
        row("main", 0, Some(true), 0, 0),
        row("build", 1, None, 3, 0),
        row("a-really-long-tab-label", 1, None, 0, 12),
        row("docs", 0, Some(false), 140, 0),
        row("notes-and-plans", 1, None, 0, 0),
        row("ops", 2, None, 7, 1),
    ];
    let (mut clipped, mut whole) = (0, 0);
    for cols in [9, 14, 20, 26, 32, 48] {
        for scroll in [0, 2] {
            let (area, column) = (
                Rect::new(0, 0, cols, 14),
                PxRect::new(0, 0, usize::from(cols) * CELL_W, 14 * CELL_H),
            );
            let layout = sidebar_layout(1000, column, rows.len(), scroll);
            let mut buf = Buffer::empty(area);
            Sidebar::new(&layout, &rows, &DARK).render(area, &mut buf);
            let view = sidebar_cell_view(&layout, &rows);
            assert_eq!(view.items.len(), 3);
            for item in &view.items {
                let (row, parts) = (&rows[item.index], item.parts);
                let y0 = (item.slot.y + CELL_H / 2) / CELL_H;
                let y1 = ((item.slot.y + item.slot.h + CELL_H / 2) / CELL_H).max(y0 + 1);
                let y = (y0 + (y1 - y0) / 2) as u16;
                let cells = |from: usize, to: usize| -> String {
                    (from / CELL_W..to / CELL_W)
                        .map(|x| buf[(x as u16, y)].symbol().to_owned())
                        .collect()
                };
                let at = |r: PxRect| cells(r.x, r.x + CELL_W);
                let mark = parts.chevron.map(at);
                assert_eq!(
                    mark.as_deref(),
                    row.chevron
                        .filter(|_| parts.chevron.is_some())
                        .map(|open| if open { "▾" } else { "▸" })
                );
                if let Some(dot) = parts.dot {
                    assert_eq!(at(dot), "●");
                }
                if let Some(badge) = parts.badge {
                    let text = SidebarBadge::of(row).expect("a badge").text();
                    let shown = badge.w / CELL_W;
                    assert_eq!(
                        cells(badge.x, badge.right()),
                        text.as_str()[..shown],
                        "{cols} {}",
                        row.label
                    );
                }
                let label = cells(parts.label.x, parts.label.right());
                let drawn = label.trim_end();
                let line = cells(0, usize::from(cols) * CELL_W);
                if parts.clipped {
                    clipped += 1;
                    assert_eq!(drawn, &row.label[..label.len()], "{cols} {}", row.label);
                    assert!(!line.contains(row.label), "{cols} {}", row.label);
                } else {
                    whole += 1;
                    assert_eq!(drawn, row.label, "{cols} {}", row.label);
                }
            }
        }
    }
    assert!(
        clipped > 10 && whole > 10,
        "{clipped} clipped, {whole} whole"
    );
}

#[test]
fn pane_chrome_snapshot_and_colors() {
    let area = Rect::new(0, 0, 40, 6);
    let mut buf = Buffer::empty(area);
    let slot = PxRect::new(0, 0, 40 * CELL_W, 6 * CELL_H);
    PaneChrome::new(slot, "agent-1", PaneStatus::Mail(2), true, &DARK).render(area, &mut buf);
    check("pane_focused", &buf);
    assert_eq!(buf[(0, 0)].fg, rgb(DARK.title_focus_line));
    assert_eq!(buf[(5, 1)].bg, rgb(DARK.title_focus));

    let mut buf = Buffer::empty(area);
    PaneChrome::new(slot, "agent-2", PaneStatus::Quiet, false, &LIGHT).render(area, &mut buf);
    check("pane_quiet", &buf);
    assert_eq!(buf[(0, 0)].fg, rgb(LIGHT.hairline));
}

#[test]
fn legend_snapshot_and_colors() {
    let runs = vec![
        LegendRun::Keys {
            caps: vec!["Ctrl".into(), "K".into()],
            caption: "commands".into(),
        },
        LegendRun::Text("3 panes".into()),
    ];
    let paint = legend_layout(50, 2, 1, &runs);
    let area = Rect::new(0, 0, 50, 2);
    let mut buf = Buffer::empty(area);
    Legend::new(&paint, &DARK).render(area, &mut buf);
    check("legend", &buf);
    let chip = &paint.chips[0];
    let (x, y) = (
        ((chip.rect.x + CELL_W / 2) / CELL_W) as u16,
        ((chip.rect.y + CELL_H / 2) / CELL_H) as u16,
    );
    assert_eq!(buf[(x, y)].bg, rgb(DARK.key));
}

#[test]
fn picker_snapshot_and_colors() {
    let (cols, rows) = (60u16, 20u16);
    let layout = picker_layout(cols, rows, 4, 0).expect("picker fits");
    let names = ["Graphite Dark", "Graphite Light", "Nord", "Solarized"];
    let area = Rect::new(0, 0, cols, rows);
    let mut buf = Buffer::empty(area);
    Picker::new(&layout, &names, 1, &LIGHT).render(area, &mut buf);
    check("picker", &buf);
    let (px, py) = (
        (layout.panel.x / CELL_W + 3) as u16,
        (layout.panel.y / CELL_H + 4) as u16,
    );
    assert_eq!(buf[(px, py)].bg, rgb(LIGHT.panel));
}

#[test]
fn widgets_clip_to_the_render_area() {
    let layout = tabs_bar_layout(90, "Graphite", &tabs(), "Ctrl K");
    let area = Rect::new(3, 2, 20, 3);
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 6));
    TabsBar::new(&layout, &DARK).render(area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), " ");
    assert_eq!(buf[(25, 3)].symbol(), " ");
}

/// Widget sources must take every color from `Tokens` through `style.rs`.
#[test]
fn only_style_rs_names_colors() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().is_some_and(|n| n == "style.rs") {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        let code: String = src.split("#[cfg(test)]").next().unwrap().to_owned();
        for banned in ["Color::", "Rgb(", "Color {", "0x"] {
            assert!(!code.contains(banned), "{} uses {banned}", path.display());
        }
    }
}
