//! Named controls, focus and requests for the tabs bar, so an agent and the keyboard can do
//! everything a pointer does.
//!
//! The bar is drawn from a [`BarLayout`]; the host keeps a [`BarState`] beside it. A pointer
//! click goes through [`bar_click`], a key through [`bar_key`] and an agent's request through
//! [`bar_request`]. All three return the same [`BarOutcome`] for the same act: the bar's next
//! state and the [`BarIntent`] the host carries out, such as switching to a tab.

use crate::{BarHit, BarLayout, Rect};

/// The accessibility role of a tabs-bar control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarRole {
    /// One tab in the strip.
    Tab,
    /// The space selector: a closed list that opens to choose a space.
    ComboBox,
    /// A tab's close mark, or the new-tab button.
    Button,
    /// The command field.
    TextInput,
}

impl BarRole {
    /// The role's name as an agent reads it, matching lunatui's accessibility role names.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tab => "tab",
            Self::ComboBox => "combo_box",
            Self::Button => "button",
            Self::TextInput => "text_input",
        }
    }
}

/// One control of the tabs bar. Tab indexes are positions in the host's tab list, which are
/// also positions in [`BarLayout::tabs`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarControl {
    /// The space selector.
    SpaceMenu,
    /// A tab chip.
    Tab(usize),
    /// A tab's close mark.
    CloseTab(usize),
    /// The new-tab button.
    NewTab,
    /// The command field.
    Command,
}

impl BarControl {
    /// The control's accessibility role.
    #[must_use]
    pub const fn role(self) -> BarRole {
        match self {
            Self::SpaceMenu => BarRole::ComboBox,
            Self::Tab(_) => BarRole::Tab,
            Self::CloseTab(_) | Self::NewTab => BarRole::Button,
            Self::Command => BarRole::TextInput,
        }
    }

    /// Where the control is drawn in `layout`, or `None` when the layout does not show it.
    #[must_use]
    pub fn rect(self, layout: &BarLayout) -> Option<Rect> {
        match self {
            Self::SpaceMenu => Some(layout.dropdown),
            Self::Tab(index) => layout.tabs.get(index).map(|slot| slot.chip),
            Self::CloseTab(index) => layout.tabs.get(index).map(|slot| slot.close),
            Self::NewTab => Some(layout.plus),
            Self::Command => layout.command,
        }
    }
}

/// What the tabs bar keeps between frames. The host stores it next to the layout and passes it
/// to [`bar_click`], [`bar_key`], [`bar_request`] and [`bar_controls`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BarState {
    /// The control with keyboard focus, if any.
    pub focus: Option<BarControl>,
    /// Whether the space menu is open.
    pub space_menu_open: bool,
}

impl BarState {
    /// The state with its focus moved onto a control `layout` shows: a tab or close mark past
    /// the last shown tab moves to the last tab, or to the new-tab button when no tab is
    /// shown, and the command field moves to the new-tab button when the layout has none.
    /// Every function here fits the state first, so a host can keep it across a relayout,
    /// such as after closing a tab.
    #[must_use]
    pub fn fit(self, layout: &BarLayout) -> Self {
        let last_tab = || {
            Some(match layout.tabs.len() {
                0 => BarControl::NewTab,
                len => BarControl::Tab(len - 1),
            })
        };
        let focus = match self.focus {
            Some(BarControl::Tab(index) | BarControl::CloseTab(index))
                if index >= layout.tabs.len() =>
            {
                last_tab()
            }
            Some(BarControl::Command) if layout.command.is_none() => Some(BarControl::NewTab),
            focus => focus,
        };
        Self { focus, ..self }
    }
}

/// A control as an agent reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedBarControl {
    /// Which control this is.
    pub control: BarControl,
    /// Its accessibility role.
    pub role: BarRole,
    /// Its accessible name: the full tab or space label even when the drawn one is shortened,
    /// `Close` and the tab's label for a close mark, `New tab`, or `Command`.
    pub name: String,
    /// Where it is drawn, in the layout's pixels.
    pub rect: Rect,
    /// Whether it is the selected tab. Only a tab can be selected.
    pub selected: bool,
    /// Whether it has keyboard focus.
    pub focused: bool,
    /// Whether the space menu is open. `None` for every other control.
    pub expanded: Option<bool>,
}

/// The controls `layout` shows, in reading order: the space menu, each tab followed by its
/// close mark, the new-tab button and the command field. Tabs that did not fit are not
/// listed; [`BarLayout::dropped`] counts them.
#[must_use]
pub fn bar_controls(layout: &BarLayout, state: BarState) -> Vec<NamedBarControl> {
    let state = state.fit(layout);
    let named = |control: BarControl, name: String, rect: Rect| NamedBarControl {
        control,
        role: control.role(),
        name,
        rect,
        selected: false,
        focused: state.focus == Some(control),
        expanded: None,
    };
    let mut controls = Vec::with_capacity(layout.tabs.len() * 2 + 3);
    controls.push(NamedBarControl {
        expanded: Some(state.space_menu_open),
        ..named(
            BarControl::SpaceMenu,
            layout.full_space_label.clone(),
            layout.dropdown,
        )
    });
    for (index, slot) in layout.tabs.iter().enumerate() {
        controls.push(NamedBarControl {
            selected: slot.selected,
            ..named(BarControl::Tab(index), slot.full_label.clone(), slot.chip)
        });
        controls.push(named(
            BarControl::CloseTab(index),
            format!("Close {}", slot.full_label),
            slot.close,
        ));
    }
    controls.push(named(BarControl::NewTab, "New tab".into(), layout.plus));
    if let Some(command) = layout.command {
        controls.push(named(BarControl::Command, "Command".into(), command));
    }
    controls
}

/// What the host should do after an input. The bar's own state is in [`BarOutcome::state`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarIntent {
    /// Switch to this tab.
    SelectTab(usize),
    /// Close this tab.
    CloseTab(usize),
    /// Open a new tab.
    NewTab,
    /// Open the command field.
    OpenCommand,
}

/// The result of a click, a key or a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarOutcome {
    /// The bar's next state, for the host to keep.
    pub state: BarState,
    /// What the host should do, if anything.
    pub intent: Option<BarIntent>,
}

/// What a pointer press on `hit` does, where `hit` is what [`bar_hit`](crate::bar_hit)
/// returned for the press. It focuses the control it lands on. A press anywhere but the space
/// menu closes the menu; a press on the space menu opens or closes it.
#[must_use]
pub fn bar_click(layout: &BarLayout, state: BarState, hit: Option<BarHit>) -> BarOutcome {
    let state = state.fit(layout);
    let control = match hit {
        Some(BarHit::SpaceMenu) => BarControl::SpaceMenu,
        Some(BarHit::Tab { index, close }) if index < layout.tabs.len() => {
            if close {
                BarControl::CloseTab(index)
            } else {
                BarControl::Tab(index)
            }
        }
        Some(BarHit::NewTab) => BarControl::NewTab,
        Some(BarHit::Command) if layout.command.is_some() => BarControl::Command,
        _ => {
            return BarOutcome {
                state: BarState {
                    space_menu_open: false,
                    ..state
                },
                intent: None,
            }
        }
    };
    activate(state, control)
}

/// Does what pressing `control` does. `control` must be one the layout shows.
fn activate(state: BarState, control: BarControl) -> BarOutcome {
    let (focus, intent) = match control {
        BarControl::SpaceMenu => {
            return BarOutcome {
                state: BarState {
                    focus: Some(control),
                    space_menu_open: !state.space_menu_open,
                },
                intent: None,
            }
        }
        BarControl::Tab(index) => (control, BarIntent::SelectTab(index)),
        BarControl::CloseTab(index) => (BarControl::Tab(index), BarIntent::CloseTab(index)),
        BarControl::NewTab => (control, BarIntent::NewTab),
        BarControl::Command => (control, BarIntent::OpenCommand),
    };
    BarOutcome {
        state: BarState {
            focus: Some(focus),
            space_menu_open: false,
        },
        intent: Some(intent),
    }
}

/// A key the host passes to the bar while the bar has focus. The host maps its own keys to
/// these, for example the arrow keys to [`Next`](Self::Next) and [`Previous`](Self::Previous).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarKey {
    /// Focus the next control, wrapping to the first.
    Next,
    /// Focus the previous control, wrapping to the last.
    Previous,
    /// Focus the first control, the space menu.
    First,
    /// Focus the last control.
    Last,
    /// Press the focused control, as a click on it does.
    Activate,
    /// Close the focused tab, as a click on its close mark does.
    Close,
    /// Close the space menu.
    Escape,
}

/// The controls keys move through, in order: the space menu, each tab, the new-tab button and
/// the command field. Close marks are skipped; [`BarKey::Close`] closes the focused tab.
fn focus_ring(layout: &BarLayout) -> Vec<BarControl> {
    let mut ring = Vec::with_capacity(layout.tabs.len() + 3);
    ring.push(BarControl::SpaceMenu);
    ring.extend((0..layout.tabs.len()).map(BarControl::Tab));
    ring.push(BarControl::NewTab);
    if layout.command.is_some() {
        ring.push(BarControl::Command);
    }
    ring
}

/// What a key does.
#[must_use]
pub fn bar_key(layout: &BarLayout, state: BarState, key: BarKey) -> BarOutcome {
    let state = state.fit(layout);
    let focus_on = |control| BarOutcome {
        state: BarState {
            focus: Some(control),
            ..state
        },
        intent: None,
    };
    let unchanged = BarOutcome {
        state,
        intent: None,
    };
    let ring = focus_ring(layout);
    let at = state
        .focus
        .map(|focus| match focus {
            BarControl::CloseTab(index) => BarControl::Tab(index),
            focus => focus,
        })
        .and_then(|focus| ring.iter().position(|&control| control == focus));
    let last = ring.len() - 1;
    match key {
        BarKey::Next => focus_on(ring[at.map_or(0, |at| if at == last { 0 } else { at + 1 })]),
        BarKey::Previous => focus_on(ring[at.map_or(last, |at| at.checked_sub(1).unwrap_or(last))]),
        BarKey::First => focus_on(ring[0]),
        BarKey::Last => focus_on(ring[last]),
        BarKey::Activate => state
            .focus
            .map_or(unchanged, |focus| activate(state, focus)),
        BarKey::Close => match state.focus {
            Some(BarControl::Tab(index) | BarControl::CloseTab(index)) => {
                activate(state, BarControl::CloseTab(index))
            }
            _ => unchanged,
        },
        BarKey::Escape => BarOutcome {
            state: BarState {
                space_menu_open: false,
                ..state
            },
            intent: None,
        },
    }
}

/// How a request names a tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabRef<'a> {
    /// The tab's position in the host's tab list, from zero.
    Index(usize),
    /// The tab's full label, matched exactly.
    Label(&'a str),
}

/// What an agent asks the tabs bar to do. Each request does what the matching click does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarRequest<'a> {
    /// Focus a control.
    Focus(BarControl),
    /// Focus a tab.
    FocusTab(TabRef<'a>),
    /// Switch to a tab, as clicking its chip does.
    SelectTab(TabRef<'a>),
    /// Close a tab, as clicking its close mark does.
    CloseTab(TabRef<'a>),
    /// Open the space menu (`true`) or close it (`false`), as clicking it does when it is in
    /// the other state. Asking for the state it is already in only focuses it.
    SetSpaceMenu(bool),
    /// Press the new-tab button.
    NewTab,
    /// Open the command field.
    OpenCommand,
}

/// Why [`bar_request`] did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarRequestError {
    /// No shown tab has that index or label, and the control is not one the bar has.
    NotFound,
    /// The tab exists but did not fit, so the bar does not show it. The host's own commands
    /// can still reach it.
    Dropped,
    /// This many shown tabs have that label. Name the tab by index instead.
    Ambiguous(usize),
}

/// The index of the shown tab `tab` names.
///
/// # Errors
///
/// [`BarRequestError::Dropped`] for the index of a tab that did not fit,
/// [`BarRequestError::Ambiguous`] for a label several shown tabs have, and
/// [`BarRequestError::NotFound`] otherwise.
pub fn find_tab(layout: &BarLayout, tab: TabRef<'_>) -> Result<usize, BarRequestError> {
    match tab {
        TabRef::Index(index) if index < layout.tabs.len() => Ok(index),
        TabRef::Index(index) if index < layout.tabs.len() + layout.dropped => {
            Err(BarRequestError::Dropped)
        }
        TabRef::Index(_) => Err(BarRequestError::NotFound),
        TabRef::Label(label) => {
            let mut matches = layout
                .tabs
                .iter()
                .enumerate()
                .filter(|(_, slot)| slot.full_label == label)
                .map(|(index, _)| index);
            match (matches.next(), matches.count()) {
                (Some(index), 0) => Ok(index),
                (Some(_), others) => Err(BarRequestError::Ambiguous(others + 1)),
                (None, _) => Err(BarRequestError::NotFound),
            }
        }
    }
}

/// What an agent's request does: the same outcome as the click or key that does the same
/// thing.
///
/// # Errors
///
/// What [`find_tab`] returns for a tab request, and [`BarRequestError::NotFound`] for a
/// control the layout does not show.
pub fn bar_request(
    layout: &BarLayout,
    state: BarState,
    request: BarRequest<'_>,
) -> Result<BarOutcome, BarRequestError> {
    let state = state.fit(layout);
    let focus_on = |control: BarControl| {
        control
            .rect(layout)
            .map(|_| BarOutcome {
                state: BarState {
                    focus: Some(control),
                    ..state
                },
                intent: None,
            })
            .ok_or(BarRequestError::NotFound)
    };
    match request {
        BarRequest::Focus(BarControl::Tab(index)) => {
            focus_on(BarControl::Tab(find_tab(layout, TabRef::Index(index))?))
        }
        BarRequest::Focus(BarControl::CloseTab(index)) => focus_on(BarControl::CloseTab(find_tab(
            layout,
            TabRef::Index(index),
        )?)),
        BarRequest::Focus(control) => focus_on(control),
        BarRequest::FocusTab(tab) => focus_on(BarControl::Tab(find_tab(layout, tab)?)),
        BarRequest::SelectTab(tab) => Ok(activate(state, BarControl::Tab(find_tab(layout, tab)?))),
        BarRequest::CloseTab(tab) => Ok(activate(
            state,
            BarControl::CloseTab(find_tab(layout, tab)?),
        )),
        BarRequest::SetSpaceMenu(open) if open == state.space_menu_open => {
            focus_on(BarControl::SpaceMenu)
        }
        BarRequest::SetSpaceMenu(_) => Ok(activate(state, BarControl::SpaceMenu)),
        BarRequest::NewTab => Ok(activate(state, BarControl::NewTab)),
        BarRequest::OpenCommand => {
            focus_on(BarControl::Command).map(|_| activate(state, BarControl::Command))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bar_hit, bar_layout, Dot, Face, TabText, TextMetrics};

    struct OneCell;

    impl TextMetrics for OneCell {
        fn width(&self, _face: Face, px: f32, text: &str) -> f32 {
            text.chars().count() as f32 * px
        }
    }

    const LONG: &str = "a-very-long-branch-name-under-review";

    fn tab(label: &str, selected: bool) -> TabText {
        TabText {
            label: label.to_owned(),
            meta: None,
            dot: Dot::for_tab(false, selected, false),
            attention: false,
            selected,
        }
    }

    fn layout_of(width: usize, labels: &[&str]) -> BarLayout {
        let tabs: Vec<_> = labels
            .iter()
            .enumerate()
            .map(|(index, label)| tab(label, index == 0))
            .collect();
        bar_layout(
            &OneCell,
            1000,
            width,
            0,
            "release-lab",
            &tabs,
            "Ctrl Shift P",
        )
    }

    fn wide() -> BarLayout {
        layout_of(1440, &["grid", LONG, "notes"])
    }

    /// Presses the middle of `control`, through the same hit test a pointer goes through.
    fn click(layout: &BarLayout, state: BarState, control: BarControl) -> BarOutcome {
        let rect = control.rect(layout).expect("the control is shown");
        let hit = bar_hit(layout, rect.x + rect.w / 2, rect.y + rect.h / 2, false);
        bar_click(layout, state, hit)
    }

    fn keys(layout: &BarLayout, state: BarState, keys: &[BarKey]) -> BarOutcome {
        let mut outcome = BarOutcome {
            state,
            intent: None,
        };
        for &key in keys {
            outcome = bar_key(layout, outcome.state, key);
        }
        outcome
    }

    #[test]
    fn controls_name_every_shown_part_with_its_role_and_full_label() {
        let layout = wide();
        assert_ne!(layout.tabs[1].label, LONG, "the drawn label is shortened");
        assert_eq!(layout.tabs[1].full_label, LONG);
        assert_eq!(layout.full_space_label, "release-lab");
        assert_eq!(layout.dropped, 0);

        let state = BarState {
            focus: Some(BarControl::Tab(2)),
            space_menu_open: true,
        };
        let controls = bar_controls(&layout, state);
        let read: Vec<_> = controls
            .iter()
            .map(|c| {
                (
                    c.control,
                    c.role.name(),
                    c.name.as_str(),
                    c.selected,
                    c.focused,
                    c.expanded,
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                (
                    BarControl::SpaceMenu,
                    "combo_box",
                    "release-lab",
                    false,
                    false,
                    Some(true)
                ),
                (BarControl::Tab(0), "tab", "grid", true, false, None),
                (
                    BarControl::CloseTab(0),
                    "button",
                    "Close grid",
                    false,
                    false,
                    None
                ),
                (BarControl::Tab(1), "tab", LONG, false, false, None),
                (
                    BarControl::CloseTab(1),
                    "button",
                    &*format!("Close {LONG}"),
                    false,
                    false,
                    None
                ),
                (BarControl::Tab(2), "tab", "notes", false, true, None),
                (
                    BarControl::CloseTab(2),
                    "button",
                    "Close notes",
                    false,
                    false,
                    None
                ),
                (BarControl::NewTab, "button", "New tab", false, false, None),
                (
                    BarControl::Command,
                    "text_input",
                    "Command",
                    false,
                    false,
                    None
                ),
            ]
        );
        for control in &controls {
            assert_eq!(Some(control.rect), control.control.rect(&layout));
        }
    }

    #[test]
    fn dropped_counts_the_tabs_that_did_not_fit() {
        let labels = [
            "one", "two", "three", "four", "five", "six", "seven", "eight",
        ];
        let layout = layout_of(700, &labels);
        assert!(!layout.tabs.is_empty());
        assert!(layout.dropped > 0, "700 pixels cannot hold eight tabs");
        assert_eq!(layout.tabs.len() + layout.dropped, labels.len());
        let tabs = bar_controls(&layout, BarState::default())
            .into_iter()
            .filter(|c| c.role == BarRole::Tab)
            .count();
        assert_eq!(tabs, layout.tabs.len());

        let first_dropped = layout.tabs.len();
        assert_eq!(
            find_tab(&layout, TabRef::Index(first_dropped)),
            Err(BarRequestError::Dropped)
        );
        assert_eq!(
            find_tab(&layout, TabRef::Index(labels.len())),
            Err(BarRequestError::NotFound)
        );
        assert_eq!(
            bar_request(
                &layout,
                BarState::default(),
                BarRequest::Focus(BarControl::Tab(first_dropped))
            ),
            Err(BarRequestError::Dropped)
        );
        assert_eq!(wide().dropped, 0);
    }

    #[test]
    fn switching_tabs_by_click_key_and_request_reach_the_same_state() {
        let layout = wide();
        let start = BarState {
            focus: None,
            space_menu_open: true,
        };
        let expected = BarOutcome {
            state: BarState {
                focus: Some(BarControl::Tab(2)),
                space_menu_open: false,
            },
            intent: Some(BarIntent::SelectTab(2)),
        };
        assert_eq!(click(&layout, start, BarControl::Tab(2)), expected);
        let by_keys = keys(
            &layout,
            start,
            &[
                BarKey::First,
                BarKey::Next,
                BarKey::Next,
                BarKey::Next,
                BarKey::Activate,
            ],
        );
        assert_eq!(by_keys, expected);
        for tab in [TabRef::Index(2), TabRef::Label("notes")] {
            assert_eq!(
                bar_request(&layout, start, BarRequest::SelectTab(tab)),
                Ok(expected)
            );
        }
        // The long tab answers to its full label, not the shortened one drawn.
        assert_eq!(
            bar_request(&layout, start, BarRequest::SelectTab(TabRef::Label(LONG)))
                .map(|outcome| outcome.intent),
            Ok(Some(BarIntent::SelectTab(1)))
        );
        let drawn = layout.tabs[1].label.as_str();
        assert_eq!(
            bar_request(&layout, start, BarRequest::SelectTab(TabRef::Label(drawn))),
            Err(BarRequestError::NotFound)
        );
    }

    #[test]
    fn closing_a_tab_by_click_key_and_request_reach_the_same_state() {
        let layout = wide();
        let start = BarState::default();
        let expected = BarOutcome {
            state: BarState {
                focus: Some(BarControl::Tab(0)),
                space_menu_open: false,
            },
            intent: Some(BarIntent::CloseTab(0)),
        };
        assert_eq!(click(&layout, start, BarControl::CloseTab(0)), expected);
        assert_eq!(
            keys(
                &layout,
                start,
                &[BarKey::First, BarKey::Next, BarKey::Close]
            ),
            expected
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::CloseTab(TabRef::Label("grid"))),
            Ok(expected)
        );
        // A focused close mark closes on Activate and on Close alike.
        let on_close = bar_request(&layout, start, BarRequest::Focus(BarControl::CloseTab(0)))
            .expect("shown")
            .state;
        assert_eq!(bar_key(&layout, on_close, BarKey::Activate), expected);
        assert_eq!(bar_key(&layout, on_close, BarKey::Close), expected);
        // Close does nothing away from a tab.
        let on_new = keys(&layout, start, &[BarKey::Last, BarKey::Previous]);
        assert_eq!(on_new.state.focus, Some(BarControl::NewTab));
        assert_eq!(bar_key(&layout, on_new.state, BarKey::Close), on_new);
    }

    #[test]
    fn the_space_menu_opens_and_closes_the_same_way_by_click_key_and_request() {
        let layout = wide();
        let start = BarState::default();
        let open = BarOutcome {
            state: BarState {
                focus: Some(BarControl::SpaceMenu),
                space_menu_open: true,
            },
            intent: None,
        };
        assert_eq!(click(&layout, start, BarControl::SpaceMenu), open);
        assert_eq!(
            keys(&layout, start, &[BarKey::First, BarKey::Activate]),
            open
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::SetSpaceMenu(true)),
            Ok(open)
        );
        // Asking for the state it is in changes nothing.
        assert_eq!(
            bar_request(&layout, open.state, BarRequest::SetSpaceMenu(true)),
            Ok(open)
        );

        let closed = BarOutcome {
            state: BarState {
                focus: Some(BarControl::SpaceMenu),
                space_menu_open: false,
            },
            intent: None,
        };
        assert_eq!(click(&layout, open.state, BarControl::SpaceMenu), closed);
        assert_eq!(bar_key(&layout, open.state, BarKey::Activate), closed);
        assert_eq!(bar_key(&layout, open.state, BarKey::Escape), closed);
        assert_eq!(
            bar_request(&layout, open.state, BarRequest::SetSpaceMenu(false)),
            Ok(closed)
        );
        // A press outside the bar closes it and keeps focus.
        assert_eq!(bar_click(&layout, open.state, None), closed);
        assert!(bar_controls(&layout, open.state)[0].expanded == Some(true));
        assert!(bar_controls(&layout, closed.state)[0].expanded == Some(false));
    }

    #[test]
    fn new_tab_and_command_by_click_key_and_request_reach_the_same_state() {
        let layout = wide();
        let start = BarState::default();
        let new_tab = BarOutcome {
            state: BarState {
                focus: Some(BarControl::NewTab),
                space_menu_open: false,
            },
            intent: Some(BarIntent::NewTab),
        };
        assert_eq!(click(&layout, start, BarControl::NewTab), new_tab);
        assert_eq!(
            keys(
                &layout,
                start,
                &[BarKey::Last, BarKey::Previous, BarKey::Activate]
            ),
            new_tab
        );
        assert_eq!(bar_request(&layout, start, BarRequest::NewTab), Ok(new_tab));

        let command = BarOutcome {
            state: BarState {
                focus: Some(BarControl::Command),
                space_menu_open: false,
            },
            intent: Some(BarIntent::OpenCommand),
        };
        assert_eq!(click(&layout, start, BarControl::Command), command);
        assert_eq!(
            keys(&layout, start, &[BarKey::Last, BarKey::Activate]),
            command
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::OpenCommand),
            Ok(command)
        );

        let narrow = layout_of(500, &["grid"]);
        assert_eq!(
            narrow.command, None,
            "500 pixels leave no room for the command field"
        );
        assert_eq!(
            bar_request(&narrow, start, BarRequest::OpenCommand),
            Err(BarRequestError::NotFound)
        );
        assert_eq!(
            bar_key(&narrow, start, BarKey::Last).state.focus,
            Some(BarControl::NewTab)
        );
    }

    #[test]
    fn keys_and_focus_requests_move_focus_and_wrap() {
        let layout = wide();
        let start = BarState::default();
        assert_eq!(
            bar_key(&layout, start, BarKey::Next).state.focus,
            Some(BarControl::SpaceMenu)
        );
        assert_eq!(
            bar_key(&layout, start, BarKey::Previous).state.focus,
            Some(BarControl::Command)
        );
        let last = bar_key(&layout, start, BarKey::Last).state;
        assert_eq!(
            bar_key(&layout, last, BarKey::Next).state.focus,
            Some(BarControl::SpaceMenu)
        );
        let first = bar_key(&layout, start, BarKey::First).state;
        assert_eq!(
            bar_key(&layout, first, BarKey::Previous).state.focus,
            Some(BarControl::Command)
        );
        // From a close mark, keys move on from its tab.
        let on_close = BarState {
            focus: Some(BarControl::CloseTab(1)),
            space_menu_open: false,
        };
        assert_eq!(
            bar_key(&layout, on_close, BarKey::Next).state.focus,
            Some(BarControl::Tab(2))
        );

        let focused = BarOutcome {
            state: BarState {
                focus: Some(BarControl::Tab(1)),
                space_menu_open: false,
            },
            intent: None,
        };
        assert_eq!(
            keys(&layout, start, &[BarKey::First, BarKey::Next, BarKey::Next]),
            focused
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::FocusTab(TabRef::Label(LONG))),
            Ok(focused)
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::Focus(BarControl::Tab(1))),
            Ok(focused)
        );
        // Focus alone neither switches tabs nor closes the menu.
        let open = BarState {
            focus: None,
            space_menu_open: true,
        };
        let moved = bar_key(&layout, open, BarKey::Next);
        assert_eq!(moved.intent, None);
        assert!(moved.state.space_menu_open);
        assert_eq!(
            bar_key(&layout, start, BarKey::Activate),
            BarOutcome {
                state: start,
                intent: None
            }
        );
    }

    #[test]
    fn requests_name_missing_and_ambiguous_tabs() {
        let layout = layout_of(1440, &["grid", "logs", "grid"]);
        let start = BarState::default();
        assert_eq!(
            bar_request(&layout, start, BarRequest::SelectTab(TabRef::Label("grid"))),
            Err(BarRequestError::Ambiguous(2))
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::SelectTab(TabRef::Index(2)))
                .map(|outcome| outcome.intent),
            Ok(Some(BarIntent::SelectTab(2)))
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::CloseTab(TabRef::Label("Grid"))),
            Err(BarRequestError::NotFound),
            "labels match exactly"
        );
        assert_eq!(
            bar_request(&layout, start, BarRequest::FocusTab(TabRef::Index(3))),
            Err(BarRequestError::NotFound)
        );
    }

    #[test]
    fn focus_follows_the_layout_after_a_tab_closes() {
        let before = wide();
        let closed = bar_request(
            &before,
            BarState::default(),
            BarRequest::CloseTab(TabRef::Index(2)),
        )
        .expect("shown");
        assert_eq!(closed.state.focus, Some(BarControl::Tab(2)));
        // The host closes the tab and lays the bar out again.
        let after = layout_of(1440, &["grid", LONG]);
        assert_eq!(closed.state.fit(&after).focus, Some(BarControl::Tab(1)));
        assert!(bar_controls(&after, closed.state)[3].focused);
        let none = layout_of(1440, &[]);
        assert_eq!(closed.state.fit(&none).focus, Some(BarControl::NewTab));
        let narrow = layout_of(500, &["grid"]);
        let on_command = BarState {
            focus: Some(BarControl::Command),
            space_menu_open: false,
        };
        assert_eq!(on_command.fit(&narrow).focus, Some(BarControl::NewTab));
        assert_eq!(on_command.fit(&before), on_command);
    }
}
