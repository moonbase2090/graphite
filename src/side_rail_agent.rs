//! Named controls, focus and requests for the spaces rail, so an agent and the keyboard can do
//! everything a pointer does.
//!
//! The rail is drawn from a [`RailLayout`]; the host keeps a [`RailState`] beside it. A pointer
//! press goes through [`rail_click`], a key through [`rail_key`] and an agent's request through
//! [`rail_request`]. All three return the same [`RailOutcome`] for the same act: the rail's
//! next state and the [`RailIntent`] the host carries out, such as switching spaces.

use crate::{RailHit, RailLayout, Rect};

/// The accessibility role of a rail control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RailRole {
    /// A space chip: one tab in the strip of spaces.
    Tab,
    /// A chip's close mark, or `+ New space`.
    Button,
}

impl RailRole {
    /// The role's name as an agent reads it, matching lunatui's accessibility role names.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tab => "tab",
            Self::Button => "button",
        }
    }
}

/// One control of the rail. Space indexes are positions in the host's list of spaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RailControl {
    /// A space chip.
    Space(usize),
    /// A space chip's close mark.
    CloseSpace(usize),
    /// The `+ New space` button.
    NewSpace,
}

impl RailControl {
    /// The control's accessibility role.
    #[must_use]
    pub const fn role(self) -> RailRole {
        match self {
            Self::Space(_) => RailRole::Tab,
            Self::CloseSpace(_) | Self::NewSpace => RailRole::Button,
        }
    }

    /// Where the control is drawn in `layout`, or `None` when the layout does not show it.
    #[must_use]
    pub fn rect(self, layout: &RailLayout) -> Option<Rect> {
        let chip = |index| layout.chips.iter().find(|chip| chip.index == index);
        match self {
            Self::Space(index) => chip(index).map(|chip| chip.slot),
            Self::CloseSpace(index) => chip(index).and_then(|chip| chip.close),
            Self::NewSpace => layout.plus,
        }
    }
}

/// What the rail keeps between frames: the control with keyboard focus. The host stores it
/// next to the layout and passes it to [`rail_click`], [`rail_key`] and [`rail_controls`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RailState {
    /// The control with keyboard focus, if any.
    pub focus: Option<RailControl>,
}

impl RailState {
    /// The state with its focus moved onto a control `layout` shows: a space or close mark
    /// the layout no longer shows moves to the last shown chip, and `+ New space` that no
    /// longer fits moves there too; with no chip shown, focus goes to `+ New space` when it
    /// fits and is cleared otherwise. Every function here fits the state first, so a host can
    /// keep it across a relayout, such as after closing a space.
    #[must_use]
    pub fn fit(self, layout: &RailLayout) -> Self {
        let shown = |control: RailControl| control.rect(layout).is_some();
        let fallback = || {
            layout
                .chips
                .last()
                .map(|chip| RailControl::Space(chip.index))
                .or(layout.plus.map(|_| RailControl::NewSpace))
        };
        let focus = match self.focus {
            Some(RailControl::CloseSpace(index))
                if !shown(RailControl::CloseSpace(index)) && shown(RailControl::Space(index)) =>
            {
                Some(RailControl::Space(index))
            }
            Some(control) if !shown(control) => fallback(),
            focus => focus,
        };
        Self { focus }
    }
}

/// A control as an agent reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedRailControl {
    /// Which control this is.
    pub control: RailControl,
    /// Its accessibility role.
    pub role: RailRole,
    /// Its accessible name: the space's full label even when the rail's edge cuts the chip
    /// short, `Close` and the label for a close mark, or `New space`.
    pub name: String,
    /// The part of it drawn inside the rail, in the layout's pixels.
    pub rect: Rect,
    /// Whether it is the current space. Only a space chip can be.
    pub selected: bool,
    /// Whether it has keyboard focus.
    pub focused: bool,
    /// Whether the rail's edge cuts it short. A close mark cut off entirely is not listed.
    pub clipped: bool,
}

/// The controls `layout` shows, in reading order: each space chip followed by its close mark,
/// then `+ New space`. Spaces with no chip are not listed; [`RailLayout::dropped`] counts them.
#[must_use]
pub fn rail_controls(layout: &RailLayout, state: RailState) -> Vec<NamedRailControl> {
    let state = state.fit(layout);
    let named = |control: RailControl, name: String, rect: Rect| NamedRailControl {
        control,
        role: control.role(),
        name,
        rect,
        selected: false,
        focused: state.focus == Some(control),
        clipped: false,
    };
    let mut controls = Vec::with_capacity(layout.chips.len() * 2 + 1);
    for chip in &layout.chips {
        let label = &layout.labels[chip.index];
        controls.push(NamedRailControl {
            selected: chip.current,
            clipped: chip.clipped,
            ..named(RailControl::Space(chip.index), label.clone(), chip.slot)
        });
        if let Some(close) = chip.close {
            controls.push(NamedRailControl {
                clipped: chip.clipped,
                ..named(
                    RailControl::CloseSpace(chip.index),
                    format!("Close {label}"),
                    close,
                )
            });
        }
    }
    if let Some(plus) = layout.plus {
        controls.push(named(RailControl::NewSpace, "New space".into(), plus));
    }
    controls
}

/// What the host should do after an input. The rail's own state is in [`RailOutcome::state`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailIntent {
    /// Switch to this space.
    SelectSpace(usize),
    /// Close this space.
    CloseSpace(usize),
    /// Create a space.
    NewSpace,
}

/// The result of a press, a key or a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RailOutcome {
    /// The rail's next state, for the host to keep.
    pub state: RailState,
    /// What the host should do, if anything.
    pub intent: Option<RailIntent>,
}

/// What a pointer press on `hit` does, where `hit` is what [`rail_hit`](crate::rail_hit)
/// returned for the press. A press on a chip focuses it and switches to its space; on a close
/// mark it focuses the chip and closes the space; on `+ New space` it focuses the button and
/// creates a space; anywhere else it changes nothing.
#[must_use]
pub fn rail_click(layout: &RailLayout, state: RailState, hit: Option<RailHit>) -> RailOutcome {
    let state = state.fit(layout);
    let control = match hit {
        Some(RailHit::Chip { index, close: true }) => RailControl::CloseSpace(index),
        Some(RailHit::Chip {
            index,
            close: false,
        }) => RailControl::Space(index),
        Some(RailHit::NewSpace) => RailControl::NewSpace,
        None => {
            return RailOutcome {
                state,
                intent: None,
            }
        }
    };
    if control.rect(layout).is_none() {
        return RailOutcome {
            state,
            intent: None,
        };
    }
    activate(control)
}

/// Does what pressing `control` does. `control` must be one the layout shows.
const fn activate(control: RailControl) -> RailOutcome {
    let (focus, intent) = match control {
        RailControl::Space(index) => (control, RailIntent::SelectSpace(index)),
        RailControl::CloseSpace(index) => {
            (RailControl::Space(index), RailIntent::CloseSpace(index))
        }
        RailControl::NewSpace => (control, RailIntent::NewSpace),
    };
    RailOutcome {
        state: RailState { focus: Some(focus) },
        intent: Some(intent),
    }
}

/// A key the host passes to the rail while the rail has focus. The host maps its own keys to
/// these, for example the arrow keys to [`Next`](Self::Next) and [`Previous`](Self::Previous).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailKey {
    /// Focus the next control, wrapping to the first.
    Next,
    /// Focus the previous control, wrapping to the last.
    Previous,
    /// Focus the first control.
    First,
    /// Focus the last control.
    Last,
    /// Press the focused control, as a press on it does.
    Activate,
    /// Close the focused space, as a press on its close mark does.
    Close,
}

/// The controls keys move through, in order: each shown space chip, then `+ New space` when it
/// fits. Close marks are skipped; [`RailKey::Close`] closes the focused space.
fn focus_ring(layout: &RailLayout) -> Vec<RailControl> {
    let mut ring: Vec<_> = layout
        .chips
        .iter()
        .map(|chip| RailControl::Space(chip.index))
        .collect();
    if layout.plus.is_some() {
        ring.push(RailControl::NewSpace);
    }
    ring
}

/// What a key does. With nothing shown, every key changes nothing. [`RailKey::Close`] closes the
/// focused space even when the rail's edge cuts off its close mark, as
/// [`RailRequest::CloseSpace`] does.
#[must_use]
pub fn rail_key(layout: &RailLayout, state: RailState, key: RailKey) -> RailOutcome {
    let state = state.fit(layout);
    let unchanged = RailOutcome {
        state,
        intent: None,
    };
    let ring = focus_ring(layout);
    let Some(last) = ring.len().checked_sub(1) else {
        return unchanged;
    };
    let focus_on = |control| RailOutcome {
        state: RailState {
            focus: Some(control),
        },
        intent: None,
    };
    let at = state
        .focus
        .map(|focus| match focus {
            RailControl::CloseSpace(index) => RailControl::Space(index),
            focus => focus,
        })
        .and_then(|focus| ring.iter().position(|&control| control == focus));
    match key {
        RailKey::Next => focus_on(ring[at.map_or(0, |at| if at == last { 0 } else { at + 1 })]),
        RailKey::Previous => {
            focus_on(ring[at.map_or(last, |at| at.checked_sub(1).unwrap_or(last))])
        }
        RailKey::First => focus_on(ring[0]),
        RailKey::Last => focus_on(ring[last]),
        RailKey::Activate => state.focus.map_or(unchanged, activate),
        RailKey::Close => match state.focus {
            Some(RailControl::Space(index) | RailControl::CloseSpace(index)) => {
                activate(RailControl::CloseSpace(index))
            }
            _ => unchanged,
        },
    }
}

/// How a request names a space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceRef<'a> {
    /// The space's position in the host's list, from zero.
    Index(usize),
    /// The space's full label, matched exactly.
    Label(&'a str),
}

/// What an agent asks the rail to do. Each request does what the matching press does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailRequest<'a> {
    /// Focus a control.
    Focus(RailControl),
    /// Focus a space chip.
    FocusSpace(SpaceRef<'a>),
    /// Switch to a space, as pressing its chip does.
    SelectSpace(SpaceRef<'a>),
    /// Close a space, as pressing its close mark does.
    CloseSpace(SpaceRef<'a>),
    /// Create a space, as pressing `+ New space` does.
    NewSpace,
}

/// Why [`rail_request`] did nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailRequestError {
    /// No space has that index or label, or the control is not one the rail shows.
    NotFound,
    /// The space exists but its chip starts past the rail's edge, so the rail does not show
    /// it. The host's own commands can still reach it.
    Dropped,
    /// This many spaces have that label. Name the space by index instead.
    Ambiguous(usize),
}

/// The index of the shown space `space` names.
///
/// # Errors
///
/// [`RailRequestError::Dropped`] for a space whose chip does not start inside the rail,
/// [`RailRequestError::Ambiguous`] for a label several spaces have, and
/// [`RailRequestError::NotFound`] otherwise.
pub fn find_space(layout: &RailLayout, space: SpaceRef<'_>) -> Result<usize, RailRequestError> {
    let index = match space {
        SpaceRef::Index(index) if index < layout.labels.len() => index,
        SpaceRef::Index(_) => return Err(RailRequestError::NotFound),
        SpaceRef::Label(label) => {
            let mut matches = layout
                .labels
                .iter()
                .enumerate()
                .filter(|(_, name)| *name == label)
                .map(|(index, _)| index);
            match (matches.next(), matches.count()) {
                (Some(index), 0) => index,
                (Some(_), others) => return Err(RailRequestError::Ambiguous(others + 1)),
                (None, _) => return Err(RailRequestError::NotFound),
            }
        }
    };
    if RailControl::Space(index).rect(layout).is_some() {
        Ok(index)
    } else {
        Err(RailRequestError::Dropped)
    }
}

/// What an agent's request does: the same outcome as the press or key that does the same
/// thing. Unlike [`rail_click`] and [`rail_key`] it needs no [`RailState`], because every
/// request either sets the focus or fails.
///
/// # Errors
///
/// What [`find_space`] returns for a space request or a control on a space the rail does not
/// show, and [`RailRequestError::NotFound`] for focusing a close mark the rail's edge cuts off
/// or `+ New space` when it does not fit. Closing a shown space works even when its close mark
/// is cut off.
pub fn rail_request(
    layout: &RailLayout,
    request: RailRequest<'_>,
) -> Result<RailOutcome, RailRequestError> {
    let shown = |control: RailControl| {
        control
            .rect(layout)
            .map(|_| control)
            .ok_or(RailRequestError::NotFound)
    };
    let focus_on = |control: RailControl| RailOutcome {
        state: RailState {
            focus: Some(control),
        },
        intent: None,
    };
    match request {
        RailRequest::Focus(RailControl::Space(index)) => Ok(focus_on(RailControl::Space(
            find_space(layout, SpaceRef::Index(index))?,
        ))),
        RailRequest::Focus(RailControl::CloseSpace(index)) => {
            find_space(layout, SpaceRef::Index(index))?;
            Ok(focus_on(shown(RailControl::CloseSpace(index))?))
        }
        RailRequest::Focus(RailControl::NewSpace) => Ok(focus_on(shown(RailControl::NewSpace)?)),
        RailRequest::FocusSpace(space) => {
            Ok(focus_on(RailControl::Space(find_space(layout, space)?)))
        }
        RailRequest::SelectSpace(space) => {
            Ok(activate(RailControl::Space(find_space(layout, space)?)))
        }
        RailRequest::CloseSpace(space) => Ok(activate(RailControl::CloseSpace(find_space(
            layout, space,
        )?))),
        RailRequest::NewSpace => Ok(activate(shown(RailControl::NewSpace)?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rail_hit, rail_layout, Face, RailSpacing, TextMetrics};

    /// Six pixels per character at the rail's 12-pixel text.
    struct Half;

    impl TextMetrics for Half {
        fn width(&self, _face: Face, px: f32, text: &str) -> f32 {
            text.chars().count() as f32 * px / 2.0
        }
    }

    const LONG: &str = "a-much-longer-space-name";

    fn rail_of(width: usize, labels: &[&str], current: usize) -> RailLayout {
        let rail = Rect::new(0, 0, width, 30);
        rail_layout(
            &Half,
            1000,
            RailSpacing::design(1000),
            rail,
            labels,
            current,
        )
    }

    /// Three chips and `+ New space`, all inside.
    fn wide() -> RailLayout {
        rail_of(600, &["main", "docs", "ops"], 0)
    }

    /// Presses the middle of `control`, through the same hit test a pointer goes through.
    fn click(layout: &RailLayout, state: RailState, control: RailControl) -> RailOutcome {
        let rect = control.rect(layout).expect("the control is shown");
        let hit = rail_hit(layout, rect.x + rect.w / 2, rect.y + rect.h / 2);
        rail_click(layout, state, hit)
    }

    fn keys(layout: &RailLayout, state: RailState, keys: &[RailKey]) -> RailOutcome {
        let mut outcome = RailOutcome {
            state,
            intent: None,
        };
        for &key in keys {
            outcome = rail_key(layout, outcome.state, key);
        }
        outcome
    }

    fn focused(control: RailControl, intent: Option<RailIntent>) -> RailOutcome {
        RailOutcome {
            state: RailState {
                focus: Some(control),
            },
            intent,
        }
    }

    #[test]
    fn controls_name_every_shown_part_with_its_role_and_full_label() {
        let layout = wide();
        let state = RailState {
            focus: Some(RailControl::Space(2)),
        };
        let read: Vec<_> = rail_controls(&layout, state)
            .into_iter()
            .map(|c| {
                (
                    c.control,
                    c.role.name(),
                    c.name,
                    c.selected,
                    c.focused,
                    c.clipped,
                )
            })
            .collect();
        let row = |control, role: &str, name: &str, selected, focused| {
            (
                control,
                role.to_owned(),
                name.to_owned(),
                selected,
                focused,
                false,
            )
        };
        let expected = [
            row(RailControl::Space(0), "tab", "main", true, false),
            row(
                RailControl::CloseSpace(0),
                "button",
                "Close main",
                false,
                false,
            ),
            row(RailControl::Space(1), "tab", "docs", false, false),
            row(
                RailControl::CloseSpace(1),
                "button",
                "Close docs",
                false,
                false,
            ),
            row(RailControl::Space(2), "tab", "ops", false, true),
            row(
                RailControl::CloseSpace(2),
                "button",
                "Close ops",
                false,
                false,
            ),
            row(RailControl::NewSpace, "button", "New space", false, false),
        ];
        let read: Vec<_> = read
            .into_iter()
            .map(|(c, r, n, s, f, cl)| (c, r.to_owned(), n, s, f, cl))
            .collect();
        assert_eq!(read, expected);
        for control in rail_controls(&layout, state) {
            assert_eq!(Some(control.rect), control.control.rect(&layout));
        }
    }

    #[test]
    fn a_clipped_chip_keeps_its_full_name_and_dropped_spaces_are_counted() {
        // main takes 10..80; the long chip starts at 84 and is cut at 150; docs is past it.
        let layout = rail_of(150, &["main", LONG, "docs"], 0);
        assert_eq!(layout.dropped, 1);
        let controls = rail_controls(&layout, RailState::default());
        let long = controls
            .iter()
            .find(|c| c.control == RailControl::Space(1))
            .expect("shown");
        assert_eq!(long.name, LONG);
        assert!(long.clipped);
        assert!(
            !controls
                .iter()
                .any(|c| c.control == RailControl::CloseSpace(1)),
            "its close mark is cut off"
        );
        assert!(!controls.iter().any(|c| c.control == RailControl::NewSpace));
        assert_eq!(
            find_space(&layout, SpaceRef::Label("docs")),
            Err(RailRequestError::Dropped)
        );
        assert_eq!(
            find_space(&layout, SpaceRef::Index(2)),
            Err(RailRequestError::Dropped)
        );
        assert_eq!(find_space(&layout, SpaceRef::Label(LONG)), Ok(1));
        assert_eq!(
            find_space(&layout, SpaceRef::Index(3)),
            Err(RailRequestError::NotFound)
        );
    }

    #[test]
    fn switching_spaces_by_click_key_and_request_reach_the_same_state() {
        let layout = wide();
        let start = RailState::default();
        let expected = focused(RailControl::Space(2), Some(RailIntent::SelectSpace(2)));
        assert_eq!(click(&layout, start, RailControl::Space(2)), expected);
        assert_eq!(
            keys(
                &layout,
                start,
                &[
                    RailKey::First,
                    RailKey::Next,
                    RailKey::Next,
                    RailKey::Activate
                ]
            ),
            expected
        );
        for space in [SpaceRef::Index(2), SpaceRef::Label("ops")] {
            assert_eq!(
                rail_request(&layout, RailRequest::SelectSpace(space)),
                Ok(expected)
            );
        }
    }

    #[test]
    fn closing_a_space_by_click_key_and_request_reach_the_same_state() {
        let layout = wide();
        let start = RailState::default();
        let expected = focused(RailControl::Space(1), Some(RailIntent::CloseSpace(1)));
        assert_eq!(click(&layout, start, RailControl::CloseSpace(1)), expected);
        assert_eq!(
            keys(
                &layout,
                start,
                &[RailKey::First, RailKey::Next, RailKey::Close]
            ),
            expected
        );
        assert_eq!(
            rail_request(&layout, RailRequest::CloseSpace(SpaceRef::Label("docs"))),
            Ok(expected)
        );
        // A focused close mark closes on Activate and on Close alike.
        let on_close = rail_request(&layout, RailRequest::Focus(RailControl::CloseSpace(1)))
            .expect("shown")
            .state;
        assert_eq!(rail_key(&layout, on_close, RailKey::Activate), expected);
        assert_eq!(rail_key(&layout, on_close, RailKey::Close), expected);
        // Close does nothing on `+ New space`.
        let on_new = keys(&layout, start, &[RailKey::Last]);
        assert_eq!(on_new.state.focus, Some(RailControl::NewSpace));
        assert_eq!(rail_key(&layout, on_new.state, RailKey::Close), on_new);
    }

    #[test]
    fn a_clipped_space_closes_by_key_and_request_though_its_close_mark_is_cut_off() {
        let layout = rail_of(150, &["main", LONG, "docs"], 0);
        let expected = focused(RailControl::Space(1), Some(RailIntent::CloseSpace(1)));
        assert_eq!(
            rail_request(&layout, RailRequest::CloseSpace(SpaceRef::Index(1))),
            Ok(expected)
        );
        assert_eq!(
            keys(
                &layout,
                RailState::default(),
                &[RailKey::Last, RailKey::Close]
            ),
            expected
        );
        // The cut-off mark itself cannot be focused or pressed.
        assert_eq!(
            rail_request(&layout, RailRequest::Focus(RailControl::CloseSpace(1))),
            Err(RailRequestError::NotFound)
        );
        assert_eq!(RailControl::CloseSpace(1).rect(&layout), None);
    }

    #[test]
    fn new_space_by_click_key_and_request_reach_the_same_state() {
        let layout = wide();
        let start = RailState::default();
        let expected = focused(RailControl::NewSpace, Some(RailIntent::NewSpace));
        assert_eq!(click(&layout, start, RailControl::NewSpace), expected);
        assert_eq!(
            keys(&layout, start, &[RailKey::Last, RailKey::Activate]),
            expected
        );
        assert_eq!(rail_request(&layout, RailRequest::NewSpace), Ok(expected));
        let narrow = rail_of(150, &["main", LONG], 0);
        assert_eq!(narrow.plus, None);
        assert_eq!(
            rail_request(&narrow, RailRequest::NewSpace),
            Err(RailRequestError::NotFound)
        );
        assert_eq!(
            rail_key(&narrow, start, RailKey::Last).state.focus,
            Some(RailControl::Space(1))
        );
    }

    #[test]
    fn keys_and_focus_requests_move_focus_and_wrap() {
        let layout = wide();
        let start = RailState::default();
        let focus = |outcome: RailOutcome| outcome.state.focus;
        assert_eq!(
            focus(rail_key(&layout, start, RailKey::Next)),
            Some(RailControl::Space(0))
        );
        assert_eq!(
            focus(rail_key(&layout, start, RailKey::Previous)),
            Some(RailControl::NewSpace)
        );
        let last = rail_key(&layout, start, RailKey::Last).state;
        assert_eq!(
            focus(rail_key(&layout, last, RailKey::Next)),
            Some(RailControl::Space(0))
        );
        let first = rail_key(&layout, start, RailKey::First).state;
        assert_eq!(
            focus(rail_key(&layout, first, RailKey::Previous)),
            Some(RailControl::NewSpace)
        );
        let on_close = RailState {
            focus: Some(RailControl::CloseSpace(0)),
        };
        assert_eq!(
            focus(rail_key(&layout, on_close, RailKey::Next)),
            Some(RailControl::Space(1))
        );

        let expected = focused(RailControl::Space(1), None);
        assert_eq!(
            keys(&layout, start, &[RailKey::First, RailKey::Next]),
            expected
        );
        assert_eq!(
            rail_request(&layout, RailRequest::FocusSpace(SpaceRef::Label("docs"))),
            Ok(expected)
        );
        assert_eq!(
            rail_request(&layout, RailRequest::Focus(RailControl::Space(1))),
            Ok(expected)
        );
        // Moving focus never switches spaces; Activate with no focus does nothing.
        assert_eq!(rail_key(&layout, start, RailKey::Next).intent, None);
        assert_eq!(
            rail_key(&layout, start, RailKey::Activate),
            RailOutcome {
                state: start,
                intent: None
            }
        );
        // A press on the rail's empty end changes nothing.
        assert_eq!(
            rail_click(&layout, first, None),
            RailOutcome {
                state: first,
                intent: None
            }
        );
    }

    #[test]
    fn requests_name_missing_and_ambiguous_spaces() {
        let layout = rail_of(600, &["main", "logs", "main"], 0);
        assert_eq!(
            rail_request(&layout, RailRequest::SelectSpace(SpaceRef::Label("main"))),
            Err(RailRequestError::Ambiguous(2))
        );
        assert_eq!(
            rail_request(&layout, RailRequest::SelectSpace(SpaceRef::Index(2)))
                .map(|outcome| outcome.intent),
            Ok(Some(RailIntent::SelectSpace(2)))
        );
        assert_eq!(
            rail_request(&layout, RailRequest::FocusSpace(SpaceRef::Label("Main"))),
            Err(RailRequestError::NotFound),
            "labels match exactly"
        );
        assert_eq!(
            rail_request(&layout, RailRequest::Focus(RailControl::Space(9))),
            Err(RailRequestError::NotFound)
        );
    }

    #[test]
    fn focus_follows_the_layout_after_a_space_closes() {
        let before = wide();
        let closed =
            rail_request(&before, RailRequest::CloseSpace(SpaceRef::Index(2))).expect("shown");
        assert_eq!(closed.state.focus, Some(RailControl::Space(2)));
        // The host closes the space and lays the rail out again.
        let after = rail_of(600, &["main", "docs"], 0);
        assert_eq!(closed.state.fit(&after).focus, Some(RailControl::Space(1)));
        assert!(rail_controls(&after, closed.state)[2].focused);
        let empty = rail_of(600, &[], 0);
        assert_eq!(closed.state.fit(&empty).focus, Some(RailControl::NewSpace));
        let nothing = rail_of(5, &["main"], 0);
        assert_eq!(closed.state.fit(&nothing).focus, None);
        assert_eq!(
            rail_key(&nothing, closed.state, RailKey::Next),
            RailOutcome {
                state: RailState { focus: None },
                intent: None
            }
        );
        // A close mark cut off by a narrower rail moves focus to its chip.
        let on_close = RailState {
            focus: Some(RailControl::CloseSpace(1)),
        };
        let narrow = rail_of(150, &["main", LONG], 0);
        assert_eq!(on_close.fit(&narrow).focus, Some(RailControl::Space(1)));
        assert_eq!(on_close.fit(&before), on_close);
    }
}
