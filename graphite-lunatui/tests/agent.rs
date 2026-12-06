// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! A lunatui agent drives the tabs bar through its named controls and reaches the same state
//! as a click on the same control.

use graphite_core::{
    bar_click, bar_controls, bar_hit, bar_request, BarControl, BarIntent, BarLayout, BarOutcome,
    BarState, Dot, TabText, DARK,
};
use graphite_lunatui::{tabs_bar_layout, tabs_bar_request, TabsBar, TabsBarIds, CELL_H, CELL_W};
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole, ActError, Action, ActionKind, Agent, ControlState, HitId, HitMap, Selector,
};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{RenderCx, Widget};

const LONG: &str = "a-very-long-branch-name-under-review";
const IDS: TabsBarIds = TabsBarIds::new(HitId(100));

fn layout(cols: u16, labels: &[&str]) -> BarLayout {
    let tabs: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(index, label)| TabText {
            label: (*label).into(),
            meta: None,
            dot: Dot::Idle,
            attention: false,
            selected: index == 0,
        })
        .collect();
    tabs_bar_layout(cols, "release", &tabs, "Ctrl K")
}

fn wide() -> BarLayout {
    layout(120, &["build", LONG, "logs"])
}

/// Renders the bar with its controls registered and returns the frame's hit map and cells.
fn frame(layout: &BarLayout, state: BarState) -> (HitMap, Vec<String>) {
    let theme = Theme::builtin(Variant::Dark);
    let cols = u16::try_from(layout.bar.w / CELL_W).expect("fits");
    let mut grid = Grid::new(cols, 3);
    let mut clusters = ClusterTable::new();
    let mut hits = HitMap::new();
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits);
        TabsBar::new(layout, &DARK)
            .controls(IDS, state)
            .render(Rect::new(0, 0, cols, 3), &mut cx);
    }
    let rows = (0..3).map(|row| grid.row_display(row, &clusters)).collect();
    (hits, rows)
}

/// What a lunatui agent's action on the control named `name` does to the bar: the agent finds
/// it in the frame, queues the request, and the host maps the request back to the core.
fn act(
    layout: &BarLayout,
    state: BarState,
    role: AccessibilityRole,
    name: &str,
    action: Action,
) -> BarOutcome {
    let (hits, _) = frame(layout, state);
    let mut agent = Agent::new();
    agent
        .act(&hits, Selector::new(role, name), action)
        .expect("the agent may act");
    let request = agent.take().expect("queued");
    let control = IDS.control(request.id).expect("a tabs-bar id");
    let core = tabs_bar_request(control, &request.action, state).expect("the bar takes it");
    bar_request(layout, state, core).expect("shown")
}

/// What a press on the middle cell of `control` does, through the frame's hit map and the core
/// hit test.
fn click(layout: &BarLayout, state: BarState, control: BarControl) -> BarOutcome {
    let rect = control.rect(layout).expect("shown");
    let (col, row) = (
        (rect.x + rect.w / 2) / CELL_W,
        (rect.y + rect.h / 2) / CELL_H,
    );
    let (hits, _) = frame(layout, state);
    let col16 = u16::try_from(col).expect("fits");
    let row16 = u16::try_from(row).expect("fits");
    assert_eq!(
        hits.pick(col16, row16),
        IDS.id(control),
        "the hit map picks the same control"
    );
    let hit = bar_hit(
        layout,
        col * CELL_W + CELL_W / 2,
        row * CELL_H + CELL_H / 2,
        false,
    );
    bar_click(layout, state, hit)
}

#[test]
fn snapshot_lists_every_control_with_its_role_name_and_state() {
    let layout = wide();
    let state = BarState {
        focus: Some(BarControl::Tab(2)),
        space_menu_open: true,
    };
    let (hits, _) = frame(&layout, state);
    let focused = state.focus.and_then(|focus| IDS.id(focus));
    let snapshot = Agent::snapshot(&hits, focused);
    let read: Vec<_> = snapshot
        .controls()
        .iter()
        .map(|c| (c.id.0, c.role, c.name.as_str(), c.checked, c.states.clone()))
        .collect();
    use AccessibilityRole::{Button, ComboBox, Tab, TextInput};
    use ControlState::{Focused, Selected};
    let close_long = format!("Close {LONG}");
    assert_eq!(
        read,
        [
            (100, ComboBox, "release", Some(true), vec![]),
            (103, Tab, "build", None, vec![Selected]),
            (104, Button, "Close build", None, vec![]),
            (105, Tab, LONG, None, vec![]),
            (106, Button, close_long.as_str(), None, vec![]),
            (107, Tab, "logs", None, vec![Focused]),
            (108, Button, "Close logs", None, vec![]),
            (101, Button, "New tab", None, vec![]),
            (102, TextInput, "Command", None, vec![]),
        ]
    );
    // The same controls, in the same order, as the core lists.
    let core: Vec<_> = bar_controls(&layout, state)
        .into_iter()
        .map(|c| IDS.id(c.control).map(|id| id.0))
        .collect();
    let lunatui: Vec<_> = snapshot.controls().iter().map(|c| Some(c.id.0)).collect();
    assert_eq!(core, lunatui);
    let tab = snapshot
        .controls()
        .iter()
        .find(|c| c.name == "logs")
        .expect("listed");
    assert_eq!(
        tab.actions,
        [ActionKind::Focus, ActionKind::Select, ActionKind::Move]
    );
}

#[test]
fn registering_controls_does_not_change_the_drawing() {
    let layout = wide();
    let (_, with_controls) = frame(&layout, BarState::default());
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(120, 3);
    let mut clusters = ClusterTable::new();
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
        TabsBar::new(&layout, &DARK).render(Rect::new(0, 0, 120, 3), &mut cx);
    }
    let plain: Vec<_> = (0..3).map(|row| grid.row_display(row, &clusters)).collect();
    assert_eq!(with_controls, plain);
    assert!(plain[1].contains("build"));
}

#[test]
fn an_agent_switches_tabs_as_a_click_does() {
    let layout = wide();
    let start = BarState {
        focus: None,
        space_menu_open: true,
    };
    let by_agent = act(
        &layout,
        start,
        AccessibilityRole::Tab,
        "logs",
        Action::Select,
    );
    assert_eq!(by_agent, click(&layout, start, BarControl::Tab(2)));
    assert_eq!(by_agent.intent, Some(BarIntent::SelectTab(2)));
    assert!(!by_agent.state.space_menu_open);
    // The long tab answers to its full name, though the drawn label is shortened.
    assert_ne!(layout.tabs[1].label, LONG);
    let long = act(&layout, start, AccessibilityRole::Tab, LONG, Action::Select);
    assert_eq!(long, click(&layout, start, BarControl::Tab(1)));
}

#[test]
fn an_agent_closes_a_tab_opens_the_menu_and_presses_the_buttons_as_clicks_do() {
    let layout = wide();
    let start = BarState::default();
    use AccessibilityRole::{Button, ComboBox, TextInput};
    let cases = [
        (
            Button,
            "Close logs",
            Action::Activate,
            BarControl::CloseTab(2),
        ),
        (ComboBox, "release", Action::Activate, BarControl::SpaceMenu),
        (Button, "New tab", Action::Activate, BarControl::NewTab),
        (TextInput, "Command", Action::Focus, BarControl::Command),
    ];
    for (role, name, action, control) in cases {
        assert_eq!(
            act(&layout, start, role, name, action),
            click(&layout, start, control),
            "{name}"
        );
    }
    // Activating the open menu closes it, as a second click does.
    let open = click(&layout, start, BarControl::SpaceMenu).state;
    assert!(open.space_menu_open);
    let closed = act(&layout, open, ComboBox, "release", Action::Activate);
    assert_eq!(closed, click(&layout, open, BarControl::SpaceMenu));
    assert!(!closed.state.space_menu_open);
}

#[test]
fn an_agent_moves_focus_and_reads_it_back() {
    let layout = wide();
    let start = BarState::default();
    let focused = act(
        &layout,
        start,
        AccessibilityRole::Tab,
        "build",
        Action::Focus,
    );
    assert_eq!(
        focused,
        BarOutcome {
            state: BarState {
                focus: Some(BarControl::Tab(0)),
                space_menu_open: false,
            },
            intent: None,
        }
    );
    let (hits, _) = frame(&layout, focused.state);
    let snapshot = Agent::snapshot(&hits, focused.state.focus.and_then(|f| IDS.id(f)));
    let with_focus: Vec<_> = snapshot
        .controls()
        .iter()
        .filter(|c| c.states.contains(&ControlState::Focused))
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(with_focus, ["build"]);
}

#[test]
fn actions_the_bar_does_not_take_are_refused_or_left_to_the_host() {
    let layout = wide();
    let (hits, _) = frame(&layout, BarState::default());
    let mut agent = Agent::new();
    // Lunatui refuses what a role does not take.
    assert_eq!(
        agent
            .act(
                &hits,
                Selector::new(AccessibilityRole::Tab, "logs"),
                Action::Activate
            )
            .err(),
        Some(ActError::Unsupported(ActionKind::Activate))
    );
    // The bar does not reorder tabs, choose a space or take command text.
    let state = BarState::default();
    assert_eq!(
        tabs_bar_request(BarControl::Tab(0), &Action::Move(1), state),
        None
    );
    assert_eq!(
        tabs_bar_request(
            BarControl::SpaceMenu,
            &Action::SetValue("main".into()),
            state
        ),
        None
    );
    assert_eq!(
        tabs_bar_request(BarControl::Command, &Action::SetValue("open".into()), state),
        None
    );
}

#[test]
fn ids_map_to_controls_and_back() {
    let controls = [
        BarControl::SpaceMenu,
        BarControl::NewTab,
        BarControl::Command,
        BarControl::Tab(0),
        BarControl::CloseTab(0),
        BarControl::Tab(7),
        BarControl::CloseTab(7),
    ];
    for control in controls {
        let id = IDS.id(control).expect("fits");
        assert_eq!(IDS.control(id), Some(control));
    }
    assert_eq!(IDS.id(BarControl::Tab(7)), Some(HitId(117)));
    assert_eq!(IDS.id(BarControl::CloseTab(7)), Some(HitId(118)));
    assert_eq!(IDS.control(HitId(99)), None);
    let near_end = TabsBarIds::new(HitId(u32::MAX - 3));
    assert_eq!(near_end.id(BarControl::Tab(0)), Some(HitId(u32::MAX)));
    assert_eq!(near_end.id(BarControl::CloseTab(0)), None);
    assert_eq!(IDS.id(BarControl::Tab(usize::MAX)), None);
}

#[test]
fn tabs_that_did_not_fit_are_not_registered() {
    let layout = layout(60, &["build", LONG, "logs", "notes", "deploy"]);
    assert!(layout.dropped > 0);
    let (hits, _) = frame(&layout, BarState::default());
    let tabs = Agent::snapshot(&hits, None)
        .controls()
        .iter()
        .filter(|c| c.role == AccessibilityRole::Tab)
        .count();
    assert_eq!(tabs, layout.tabs.len());
    let mut agent = Agent::new();
    assert_eq!(
        agent
            .act(
                &hits,
                Selector::new(AccessibilityRole::Tab, "deploy"),
                Action::Select
            )
            .err(),
        Some(ActError::NotFound)
    );
}
