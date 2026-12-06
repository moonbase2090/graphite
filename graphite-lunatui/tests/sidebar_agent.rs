// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! A lunatui agent drives the sidebar through its named controls and reaches the same state as a
//! press or key on the same control.

use graphite_core::{
    sidebar_click, sidebar_controls, sidebar_layout, sidebar_request as core_request,
    sidebar_target, Dot, Rect as PxRect, RowRef, SidebarControl, SidebarIntent, SidebarLayout,
    SidebarOutcome, SidebarRequest, SidebarRow, SidebarState, SidebarView, DARK,
};
use graphite_lunatui::{sidebar_cell_view, sidebar_request, Sidebar, SidebarIds, CELL_H, CELL_W};
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole, ActError, Action, ActionKind, Agent, ControlState, HitId, HitMap,
    ScrollPosition, Selector,
};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{RenderCx, Widget};

const LONG: &str = "a-very-long-tab-label-that-is-cut";
const IDS: SidebarIds = SidebarIds::new(HitId(300));

fn entry(label: &str, depth: usize, chevron: Option<bool>) -> SidebarRow<'_> {
    SidebarRow {
        slot: PxRect::new(0, 0, 0, 0),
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

fn tree() -> Vec<SidebarRow<'static>> {
    vec![
        entry("main", 0, Some(true)),
        SidebarRow {
            selected: true,
            mail: 3,
            ..entry("build", 1, None)
        },
        SidebarRow {
            needs_you: 2,
            ..entry("review", 1, None)
        },
        entry("docs", 0, Some(false)),
        entry("notes", 0, Some(true)),
        entry("build", 1, None),
        entry(LONG, 1, None),
    ]
}

/// A sidebar of `cols` by `lines` cells over `rows`, scrolled to `scroll`.
struct Bar<'a> {
    cols: u16,
    lines: u16,
    rows: &'a [SidebarRow<'a>],
    layout: SidebarLayout,
}

impl<'a> Bar<'a> {
    fn new(cols: u16, lines: u16, rows: &'a [SidebarRow<'a>], scroll: usize) -> Self {
        let column = PxRect::new(
            0,
            0,
            usize::from(cols) * CELL_W,
            usize::from(lines) * CELL_H,
        );
        Self {
            cols,
            lines,
            rows,
            layout: sidebar_layout(1000, column, rows.len(), scroll),
        }
    }

    fn view(&self) -> SidebarView<'a> {
        sidebar_cell_view(&self.layout, self.rows)
    }

    /// Renders the sidebar, registering its controls when `state` is given, and returns the
    /// frame's hit map and text lines.
    fn frame(&self, state: Option<SidebarState>) -> (HitMap, Vec<String>) {
        let theme = Theme::builtin(Variant::Dark);
        let mut grid = Grid::new(self.cols, self.lines);
        let mut clusters = ClusterTable::new();
        let mut hits = HitMap::new();
        {
            let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits);
            let bar = Sidebar::new(&self.layout, self.rows, &DARK);
            let bar = match state {
                Some(state) => bar.controls(IDS, state),
                None => bar,
            };
            bar.render(Rect::new(0, 0, self.cols, self.lines), &mut cx);
        }
        let lines = (0..self.lines)
            .map(|line| grid.row_display(line, &clusters))
            .collect();
        (hits, lines)
    }

    fn hits(&self, state: SidebarState) -> HitMap {
        self.frame(Some(state)).0
    }

    /// What a lunatui agent's action on the control named `name` asks the core for.
    fn act(
        &self,
        state: SidebarState,
        role: AccessibilityRole,
        name: &str,
        action: Action,
    ) -> SidebarOutcome {
        let hits = self.hits(state);
        let mut agent = Agent::new();
        agent
            .act(&hits, Selector::new(role, name), action)
            .expect("the agent may act");
        let request = agent.take().expect("queued");
        let control = IDS.control(request.id).expect("a sidebar id");
        let core = sidebar_request(control, &request.action).expect("the sidebar takes it");
        core_request(&self.view(), state, core).expect("the sidebar has it")
    }

    /// What a press on the middle cell of `rect` does, through the frame's hit map and the core
    /// hit test, checking that the hit map picks `expect` there.
    fn click_at(
        &self,
        state: SidebarState,
        rect: PxRect,
        expect: SidebarControl,
    ) -> SidebarOutcome {
        let (col, line) = (
            (rect.x + rect.w / 2) / CELL_W,
            (rect.y + rect.h / 2) / CELL_H,
        );
        let at = (
            u16::try_from(col).expect("fits"),
            u16::try_from(line).expect("fits"),
        );
        assert_eq!(
            self.hits(state).pick(at.0, at.1),
            IDS.id(expect),
            "the hit map picks the same control"
        );
        let view = self.view();
        let target = sidebar_target(&view, col * CELL_W + CELL_W / 2, line * CELL_H + CELL_H / 2);
        sidebar_click(&view, state, target)
    }

    fn click(&self, state: SidebarState, control: SidebarControl) -> SidebarOutcome {
        let rect = control.rect(&self.view()).expect("shown");
        self.click_at(state, rect, control)
    }
}

fn focus(control: SidebarControl) -> SidebarState {
    SidebarState {
        focus: Some(control),
    }
}

#[test]
fn snapshot_lists_the_tree_rows_and_actions_with_their_roles_names_and_state() {
    let rows = tree();
    let bar = Bar::new(32, 16, &rows, 0);
    let state = focus(SidebarControl::Row(2));
    let hits = bar.hits(state);
    let snapshot = Agent::snapshot(&hits, state.focus.and_then(|focus| IDS.id(focus)));
    let read: Vec<_> = snapshot
        .controls()
        .iter()
        .map(|c| {
            (
                c.id.0,
                c.role,
                c.name.as_str(),
                c.states.clone(),
                c.checked,
                c.value.as_deref(),
            )
        })
        .collect();
    use AccessibilityRole::{Button, ListItem, Tree};
    use ControlState::{Focused, Selected};
    assert_eq!(
        read,
        [
            (300, Tree, "Workspace", vec![], None, None),
            (304, ListItem, "main", vec![], Some(true), None),
            (305, ListItem, "build", vec![Selected], None, Some("3 mail")),
            (
                306,
                ListItem,
                "review",
                vec![Focused],
                None,
                Some("2 needs you")
            ),
            (307, ListItem, "docs", vec![], Some(false), None),
            (301, Button, "New tab", vec![], None, None),
            (302, Button, "New space", vec![], None, None),
            (303, Button, "Commands", vec![], None, None),
        ]
    );
    let core: Vec<_> = sidebar_controls(&bar.view(), state)
        .into_iter()
        .map(|c| IDS.id(c.control).map(|id| id.0))
        .collect();
    let lunatui: Vec<_> = snapshot.controls().iter().map(|c| Some(c.id.0)).collect();
    assert_eq!(core, lunatui);
    let controls = snapshot.controls();
    assert_eq!(controls[0].scroll, Some(ScrollPosition::new(0, 4, 7)));
    // A space row opens and closes; a tab row does not.
    assert!(controls[1].actions.contains(&ActionKind::Toggle));
    assert!(!controls[2].actions.contains(&ActionKind::Toggle));
}

#[test]
fn registering_sidebar_controls_does_not_change_the_drawing() {
    let rows = tree();
    for (cols, lines, scroll) in [(12, 9, 0), (20, 16, 3), (32, 16, 0), (48, 20, 1)] {
        let bar = Bar::new(cols, lines, &rows, scroll);
        let (_, with) = bar.frame(Some(focus(SidebarControl::Row(1))));
        let (hits, plain) = bar.frame(None);
        assert_eq!(with, plain, "{cols} by {lines}");
        assert_eq!(hits.controls().count(), 0, "nothing registers unless asked");
    }
}

#[test]
fn an_agent_selects_toggles_and_presses_as_presses_do() {
    let rows = tree();
    let bar = Bar::new(32, 16, &rows, 0);
    let start = SidebarState::default();
    use AccessibilityRole::{Button, ListItem};
    let select = bar.act(start, ListItem, "review", Action::Select);
    assert_eq!(select.intent, Some(SidebarIntent::Select(2)));
    assert_eq!(select, bar.click(start, SidebarControl::Row(2)));
    assert_eq!(bar.act(start, ListItem, "review", Action::Activate), select);
    let chevron = bar
        .view()
        .item(0)
        .and_then(|item| item.parts.chevron)
        .expect("a space");
    let close = bar.act(start, ListItem, "main", Action::Toggle);
    assert_eq!(close.intent, Some(SidebarIntent::SetOpen(0, false)));
    assert_eq!(close, bar.click_at(start, chevron, SidebarControl::Row(0)));
    let open = bar.act(start, ListItem, "docs", Action::Toggle);
    assert_eq!(open.intent, Some(SidebarIntent::SetOpen(3, true)));
    let press = bar.act(start, Button, "New space", Action::Activate);
    assert_eq!(press.intent, Some(SidebarIntent::Press(1)));
    assert_eq!(press, bar.click(start, SidebarControl::Action(1)));
}

#[test]
fn an_agent_moves_focus_and_reads_it_back() {
    let rows = tree();
    let bar = Bar::new(32, 16, &rows, 0);
    let moved = bar.act(
        SidebarState::default(),
        AccessibilityRole::ListItem,
        "docs",
        Action::Focus,
    );
    assert_eq!(moved.state, focus(SidebarControl::Row(3)));
    assert_eq!(moved.intent, None);
    let hits = bar.hits(moved.state);
    let snapshot = Agent::snapshot(&hits, moved.state.focus.and_then(|f| IDS.id(f)));
    let focused: Vec<_> = snapshot
        .controls()
        .iter()
        .filter(|c| c.states.contains(&ControlState::Focused))
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(focused, ["docs"]);
}

#[test]
fn an_agent_scrolls_the_tree_to_reach_rows_scrolled_out() {
    let rows = tree();
    let top = Bar::new(32, 16, &rows, 0);
    let start = SidebarState::default();
    // The long row is below the four that show, so lunatui cannot find it yet.
    let mut agent = Agent::new();
    let missing = agent.act(
        &top.hits(start),
        Selector::new(AccessibilityRole::ListItem, LONG),
        Action::Select,
    );
    assert!(matches!(missing, Err(ActError::NotFound)), "{missing:?}");
    let scrolled = top.act(
        start,
        AccessibilityRole::Tree,
        "Workspace",
        Action::Scroll(5),
    );
    assert_eq!((scrolled.scroll, scrolled.intent), (Some(3), None));
    let end = Bar::new(32, 16, &rows, scrolled.scroll.expect("moves"));
    let hits = end.hits(start);
    let snapshot = Agent::snapshot(&hits, None);
    assert_eq!(
        snapshot.controls()[0].scroll,
        Some(ScrollPosition::new(3, 4, 7))
    );
    let select = end.act(start, AccessibilityRole::ListItem, LONG, Action::Select);
    assert_eq!(select, end.click(start, SidebarControl::Row(6)));
    // The core request reaches the same row from the top, and asks for that scroll.
    let by_label = core_request(
        &top.view(),
        start,
        SidebarRequest::SelectRow(RowRef::Label(LONG)),
    );
    assert_eq!(
        by_label.map(|o| (o.state, o.intent, o.scroll)),
        Ok((select.state, select.intent, Some(3)))
    );
}

#[test]
fn a_clipped_row_keeps_its_full_name() {
    let rows = tree();
    let bar = Bar::new(20, 16, &rows, 3);
    let (hits, lines) = bar.frame(Some(SidebarState::default()));
    assert!(lines.iter().all(|line| !line.contains(LONG)));
    assert!(lines.iter().any(|line| line.contains("a-very-long")));
    let snapshot = Agent::snapshot(&hits, None);
    assert!(snapshot.controls().iter().any(|c| c.name == LONG));
    let clipped: Vec<_> = sidebar_controls(&bar.view(), SidebarState::default())
        .into_iter()
        .filter(|c| c.clipped)
        .map(|c| c.name)
        .collect();
    assert_eq!(clipped, [LONG]);
}

#[test]
fn sidebar_actions_the_sidebar_does_not_take_are_refused_or_left_to_the_host() {
    let rows = tree();
    let bar = Bar::new(32, 16, &rows, 0);
    let hits = bar.hits(SidebarState::default());
    let mut agent = Agent::new();
    let tab = Selector::new(AccessibilityRole::ListItem, "review");
    assert!(matches!(
        agent.act(&hits, tab, Action::Toggle),
        Err(ActError::Unsupported(ActionKind::Toggle))
    ));
    let duplicate = Selector::new(AccessibilityRole::ListItem, "build");
    let scrolled = Bar::new(32, 16, &rows, 3);
    let unique = agent.act(
        &scrolled.hits(SidebarState::default()),
        duplicate,
        Action::Select,
    );
    assert!(
        unique.is_ok(),
        "one build row shows after the scroll: {unique:?}"
    );
    // Lunatui accepts these, and the sidebar leaves them to the host.
    assert_eq!(sidebar_request(SidebarControl::List, &Action::Toggle), None);
    assert_eq!(
        sidebar_request(SidebarControl::Row(0), &Action::Move(1)),
        None
    );
    assert_eq!(
        sidebar_request(SidebarControl::Action(0), &Action::Select),
        None
    );
}

#[test]
fn sidebar_ids_map_to_controls_and_back() {
    let controls = [
        SidebarControl::List,
        SidebarControl::Action(0),
        SidebarControl::Action(2),
        SidebarControl::Row(0),
        SidebarControl::Row(41),
    ];
    let ids: Vec<_> = controls.iter().map(|&c| IDS.id(c).map(|id| id.0)).collect();
    assert_eq!(ids, [Some(300), Some(301), Some(303), Some(304), Some(345)]);
    for control in controls {
        assert_eq!(
            IDS.id(control).and_then(|id| IDS.control(id)),
            Some(control)
        );
    }
    assert_eq!(IDS.id(SidebarControl::Action(3)), None);
    assert_eq!(IDS.control(HitId(299)), None);
    let last = SidebarIds::new(HitId(u32::MAX - 4));
    assert_eq!(last.id(SidebarControl::Row(0)), Some(HitId(u32::MAX)));
    assert_eq!(last.id(SidebarControl::Row(1)), None);
}

#[test]
fn only_the_actions_inside_the_column_are_registered() {
    let rows = tree();
    // 64 px: a 44 px head and a 20 px footer, where only the first action starts, and no room
    // for the list.
    let bar = Bar::new(32, 4, &rows, 0);
    let hits = bar.hits(SidebarState::default());
    let snapshot = Agent::snapshot(&hits, None);
    let names: Vec<_> = snapshot
        .controls()
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(names, ["New tab"]);
    let core: Vec<_> = sidebar_controls(&bar.view(), SidebarState::default())
        .into_iter()
        .map(|c| c.name)
        .collect();
    assert_eq!(core, ["New tab"]);
}
