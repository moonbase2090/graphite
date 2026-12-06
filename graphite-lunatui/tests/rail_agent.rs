// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! A lunatui agent drives the spaces rail through its named controls and reaches the same
//! state as a press on the same control.

use graphite_core::{
    rail_click, rail_controls, rail_hit, rail_request, RailControl, RailIntent, RailLayout,
    RailOutcome, RailState, DARK,
};
use graphite_lunatui::{
    side_rail_layout, side_rail_request, SideRail, SideRailIds, CELL_H, CELL_W,
};
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole, ActError, Action, ActionKind, Agent, ControlState, HitId, HitMap, Selector,
};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{RenderCx, Widget};

const LONG: &str = "a-much-longer-space-name";
const IDS: SideRailIds = SideRailIds::new(HitId(200));

/// Renders the rail in `cols` by 2 cells with its controls registered, and returns the frame's
/// hit map and text rows.
fn frame(
    cols: u16,
    labels: &[&str],
    current: usize,
    state: RailState,
    register: bool,
) -> (HitMap, Vec<String>) {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(cols, 2);
    let mut clusters = ClusterTable::new();
    let mut hits = HitMap::new();
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits);
        let rail = SideRail::new(labels, current, &DARK);
        let rail = if register {
            rail.controls(IDS, state)
        } else {
            rail
        };
        rail.render(Rect::new(0, 0, cols, 2), &mut cx);
    }
    let rows = (0..2).map(|row| grid.row_display(row, &clusters)).collect();
    (hits, rows)
}

struct Rail<'a> {
    cols: u16,
    labels: &'a [&'a str],
    layout: RailLayout,
}

impl<'a> Rail<'a> {
    fn new(cols: u16, labels: &'a [&'a str]) -> Self {
        Self {
            cols,
            labels,
            layout: side_rail_layout(cols, 2, labels, 0),
        }
    }

    fn hits(&self, state: RailState) -> HitMap {
        frame(self.cols, self.labels, 0, state, true).0
    }

    /// What a lunatui agent's action on the control named `name` does.
    fn act(
        &self,
        state: RailState,
        role: AccessibilityRole,
        name: &str,
        action: Action,
    ) -> RailOutcome {
        let hits = self.hits(state);
        let mut agent = Agent::new();
        agent
            .act(&hits, Selector::new(role, name), action)
            .expect("the agent may act");
        let request = agent.take().expect("queued");
        let control = IDS.control(request.id).expect("a rail id");
        let core = side_rail_request(control, &request.action).expect("the rail takes it");
        rail_request(&self.layout, core).expect("shown")
    }

    /// What a press on the middle cell of `control` does, through the frame's hit map and the
    /// core hit test.
    fn click(&self, state: RailState, control: RailControl) -> RailOutcome {
        let rect = control.rect(&self.layout).expect("shown");
        let (col, row) = (
            (rect.x + rect.w / 2) / CELL_W,
            (rect.y + rect.h / 2) / CELL_H,
        );
        let hits = self.hits(state);
        let at = (
            u16::try_from(col).expect("fits"),
            u16::try_from(row).expect("fits"),
        );
        assert_eq!(
            hits.pick(at.0, at.1),
            IDS.id(control),
            "the hit map picks the same control"
        );
        let hit = rail_hit(
            &self.layout,
            col * CELL_W + CELL_W / 2,
            row * CELL_H + CELL_H / 2,
        );
        rail_click(&self.layout, state, hit)
    }
}

#[test]
fn snapshot_lists_every_rail_control_with_its_role_name_and_state() {
    let rail = Rail::new(60, &["main", "docs"]);
    let state = RailState {
        focus: Some(RailControl::Space(1)),
    };
    let hits = rail.hits(state);
    let snapshot = Agent::snapshot(&hits, state.focus.and_then(|focus| IDS.id(focus)));
    let read: Vec<_> = snapshot
        .controls()
        .iter()
        .map(|c| (c.id.0, c.role, c.name.as_str(), c.states.clone()))
        .collect();
    use AccessibilityRole::{Button, Tab};
    use ControlState::{Focused, Selected};
    assert_eq!(
        read,
        [
            (201, Tab, "main", vec![Selected]),
            (202, Button, "Close main", vec![]),
            (203, Tab, "docs", vec![Focused]),
            (204, Button, "Close docs", vec![]),
            (200, Button, "New space", vec![]),
        ]
    );
    let core: Vec<_> = rail_controls(&rail.layout, state)
        .into_iter()
        .map(|c| IDS.id(c.control).map(|id| id.0))
        .collect();
    let lunatui: Vec<_> = snapshot.controls().iter().map(|c| Some(c.id.0)).collect();
    assert_eq!(core, lunatui);
    let chip = &snapshot.controls()[0];
    assert_eq!(
        chip.actions,
        [ActionKind::Focus, ActionKind::Select, ActionKind::Move]
    );
}

#[test]
fn registering_rail_controls_does_not_change_the_drawing() {
    for cols in [8, 15, 30, 60] {
        let labels = ["main", LONG, "docs"];
        let (_, with) = frame(cols, &labels, 1, RailState::default(), true);
        let (hits, plain) = frame(cols, &labels, 1, RailState::default(), false);
        assert_eq!(with, plain, "{cols} columns");
        assert_eq!(hits.controls().count(), 0, "nothing registers unless asked");
    }
}

#[test]
fn an_agent_switches_closes_and_creates_spaces_as_presses_do() {
    let rail = Rail::new(60, &["main", "docs"]);
    let start = RailState::default();
    use AccessibilityRole::{Button, Tab};
    let cases = [
        (Tab, "docs", Action::Select, RailControl::Space(1)),
        (
            Button,
            "Close docs",
            Action::Activate,
            RailControl::CloseSpace(1),
        ),
        (Button, "New space", Action::Activate, RailControl::NewSpace),
    ];
    for (role, name, action, control) in cases {
        let by_agent = rail.act(start, role, name, action);
        assert_eq!(by_agent, rail.click(start, control), "{name}");
        assert!(by_agent.intent.is_some(), "{name}");
    }
    assert_eq!(
        rail.act(start, Tab, "docs", Action::Select).intent,
        Some(RailIntent::SelectSpace(1))
    );
}

#[test]
fn an_agent_moves_focus_and_reads_it_back() {
    let rail = Rail::new(60, &["main", "docs"]);
    let focused = rail.act(
        RailState::default(),
        AccessibilityRole::Tab,
        "docs",
        Action::Focus,
    );
    assert_eq!(focused.state.focus, Some(RailControl::Space(1)));
    assert_eq!(focused.intent, None);
    let hits = rail.hits(focused.state);
    let snapshot = Agent::snapshot(&hits, focused.state.focus.and_then(|f| IDS.id(f)));
    let with_focus: Vec<_> = snapshot
        .controls()
        .iter()
        .filter(|c| c.states.contains(&ControlState::Focused))
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(with_focus, ["docs"]);
}

#[test]
fn a_clipped_space_keeps_its_full_name_and_dropped_ones_are_not_registered() {
    // At 15 columns the long chip starts inside and runs past the edge; docs is dropped.
    let labels = ["main", LONG, "docs"];
    let rail = Rail::new(15, &labels);
    assert_eq!(rail.layout.dropped, 1);
    assert!(rail.layout.chips[1].clipped);
    let hits = rail.hits(RailState::default());
    let names: Vec<_> = Agent::snapshot(&hits, None)
        .controls()
        .iter()
        .map(|c| c.name.clone())
        .collect();
    assert_eq!(names, ["main", "Close main", LONG]);
    let mut agent = Agent::new();
    assert_eq!(
        agent
            .act(
                &hits,
                Selector::new(AccessibilityRole::Tab, "docs"),
                Action::Select
            )
            .err(),
        Some(ActError::NotFound)
    );
    // The clipped space still switches by its full name.
    let outcome = rail.act(
        RailState::default(),
        AccessibilityRole::Tab,
        LONG,
        Action::Select,
    );
    assert_eq!(outcome.intent, Some(RailIntent::SelectSpace(1)));
}

#[test]
fn rail_actions_the_rail_does_not_take_are_refused_or_left_to_the_host() {
    let rail = Rail::new(60, &["main", "docs"]);
    let hits = rail.hits(RailState::default());
    let mut agent = Agent::new();
    assert_eq!(
        agent
            .act(
                &hits,
                Selector::new(AccessibilityRole::Tab, "docs"),
                Action::Activate
            )
            .err(),
        Some(ActError::Unsupported(ActionKind::Activate))
    );
    assert_eq!(
        side_rail_request(RailControl::Space(0), &Action::Move(1)),
        None
    );
    assert_eq!(
        side_rail_request(RailControl::NewSpace, &Action::Select),
        None
    );
}

#[test]
fn rail_ids_map_to_controls_and_back() {
    for control in [
        RailControl::NewSpace,
        RailControl::Space(0),
        RailControl::CloseSpace(0),
        RailControl::Space(5),
        RailControl::CloseSpace(5),
    ] {
        let id = IDS.id(control).expect("fits");
        assert_eq!(IDS.control(id), Some(control));
    }
    assert_eq!(IDS.id(RailControl::Space(5)), Some(HitId(211)));
    assert_eq!(IDS.id(RailControl::CloseSpace(5)), Some(HitId(212)));
    assert_eq!(IDS.control(HitId(199)), None);
    let near_end = SideRailIds::new(HitId(u32::MAX - 1));
    assert_eq!(near_end.id(RailControl::Space(0)), Some(HitId(u32::MAX)));
    assert_eq!(near_end.id(RailControl::CloseSpace(0)), None);
    assert_eq!(IDS.id(RailControl::Space(usize::MAX)), None);
}

#[test]
fn new_space_is_registered_only_when_it_fits_after_every_chip() {
    let labels = ["main", "docs"];
    // The narrowest rails where every chip fits whole but `+ New space` does not.
    let squeezed: Vec<u16> = (8..60)
        .filter(|&cols| {
            let layout = side_rail_layout(cols, 2, &labels, 0);
            layout.dropped == 0
                && layout.chips.iter().all(|chip| !chip.clipped)
                && layout.plus.is_none()
        })
        .collect();
    assert!(!squeezed.is_empty());
    for cols in squeezed {
        let rail = Rail::new(cols, &labels);
        let hits = rail.hits(RailState::default());
        let names: Vec<_> = Agent::snapshot(&hits, None)
            .controls()
            .iter()
            .map(|c| c.name.clone())
            .collect();
        assert_eq!(
            names,
            ["main", "Close main", "docs", "Close docs"],
            "{cols} columns"
        );
        let (_, rows) = frame(cols, &labels, 0, RailState::default(), true);
        assert!(!rows[1].contains("New space"), "{cols} columns");
    }
}
