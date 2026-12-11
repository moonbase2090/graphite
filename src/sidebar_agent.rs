//! Named controls, focus and requests for the sidebar, so an agent and the keyboard can do
//! everything a pointer does.
//!
//! The sidebar is drawn from a [`SidebarView`]; the host keeps a [`SidebarState`] beside it. A
//! pointer press goes through [`sidebar_click`], a key through [`sidebar_key`] and an agent's
//! request through [`sidebar_request`]. All three return the same [`SidebarOutcome`] for the
//! same act: the sidebar's next state, the [`SidebarIntent`] the host carries out, such as
//! switching to a tab, and the scroll offset that brings a focused row back into view.

use crate::{Rect, SidebarBadge, SidebarTarget, SidebarView};

/// The name of the list control: the title the sidebar draws in its head.
pub const SIDEBAR_LIST_NAME: &str = "Workspace";

/// The footer actions' names as controls, in [`crate::SIDEBAR_ACTIONS`] order: their labels
/// without the leading `+ `.
pub const SIDEBAR_ACTION_NAMES: [&str; 3] = ["New tab", "New space", "Commands"];

/// The accessibility role of a sidebar control, named as lunatui names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarRole {
    /// The scrollable list of rows.
    Tree,
    /// One row: a space or a tab.
    ListItem,
    /// A footer action.
    Button,
}

impl SidebarRole {
    /// The role's name: `tree`, `list_item` or `button`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tree => "tree",
            Self::ListItem => "list_item",
            Self::Button => "button",
        }
    }
}

/// One control of the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SidebarControl {
    /// The list of rows, which scrolls.
    List,
    /// A row, by its index in the host's full list.
    Row(usize),
    /// A footer action, by its index in [`crate::SIDEBAR_ACTIONS`].
    Action(usize),
}

impl SidebarControl {
    /// The control's role.
    #[must_use]
    pub const fn role(self) -> SidebarRole {
        match self {
            Self::List => SidebarRole::Tree,
            Self::Row(_) => SidebarRole::ListItem,
            Self::Action(_) => SidebarRole::Button,
        }
    }

    /// Where the control is drawn, or `None` when it does not show: a list with no room, a row
    /// scrolled out of the list or past the end of it, or a footer action with no room.
    #[must_use]
    pub fn rect(self, view: &SidebarView<'_>) -> Option<Rect> {
        match self {
            Self::List => Some(view.layout.list).filter(|list| list.w > 0 && list.h > 0),
            Self::Row(index) => view.item(index).map(|item| item.slot),
            Self::Action(index) => view
                .actions()
                .find(|&(at, _)| at == index)
                .map(|(_, slot)| slot),
        }
    }

    /// Whether the control can take focus: the list, any row the host passed, shown or scrolled
    /// out, and a footer action that shows.
    #[must_use]
    pub fn exists(self, view: &SidebarView<'_>) -> bool {
        match self {
            Self::List => true,
            Self::Row(index) => index < view.rows.len(),
            Self::Action(_) => self.rect(view).is_some(),
        }
    }
}

/// The sidebar's own state, kept by the host across frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SidebarState {
    /// The control with keyboard focus, if any.
    pub focus: Option<SidebarControl>,
}

impl SidebarState {
    /// Moves a focus the view no longer has onto one it does: a row past the end of the list or
    /// a footer action with no room goes to the last row, or to nothing when there are no rows.
    /// A row scrolled out of view keeps its focus.
    #[must_use]
    pub fn fit(self, view: &SidebarView<'_>) -> Self {
        let focus = match self.focus {
            Some(control) if !control.exists(view) => {
                view.rows.len().checked_sub(1).map(SidebarControl::Row)
            }
            focus => focus,
        };
        Self { focus }
    }
}

/// A shown sidebar control with the name and state an agent reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedSidebarControl<'a> {
    /// Which control this is.
    pub control: SidebarControl,
    /// Its role.
    pub role: SidebarRole,
    /// Its name: [`SIDEBAR_LIST_NAME`], the row's full label, or one of [`SIDEBAR_ACTION_NAMES`].
    pub name: &'a str,
    /// Where it is drawn.
    pub rect: Rect,
    /// A row's tree depth; zero for the list and the actions.
    pub depth: usize,
    /// Whether a space row is open; `None` for a tab row, the list and the actions.
    pub open: Option<bool>,
    /// The count badge a row shows.
    pub badge: Option<SidebarBadge>,
    /// Whether this is the selected row.
    pub selected: bool,
    /// Whether this control has keyboard focus.
    pub focused: bool,
    /// Whether a row's label is drawn cut short.
    pub clipped: bool,
}

/// Lists every control the view shows, in reading order: the list when it has room, each visible
/// row, then each footer action with room.
#[must_use]
pub fn sidebar_controls<'a>(
    view: &SidebarView<'a>,
    state: SidebarState,
) -> Vec<NamedSidebarControl<'a>> {
    let state = state.fit(view);
    let named = |control: SidebarControl, name: &'a str, rect: Rect| NamedSidebarControl {
        control,
        role: control.role(),
        name,
        rect,
        depth: 0,
        open: None,
        badge: None,
        selected: false,
        focused: state.focus == Some(control),
        clipped: false,
    };
    let mut controls = Vec::with_capacity(view.items.len() + 4);
    if let Some(list) = SidebarControl::List.rect(view) {
        controls.push(named(SidebarControl::List, SIDEBAR_LIST_NAME, list));
    }
    for item in &view.items {
        let row = &view.rows[item.index];
        controls.push(NamedSidebarControl {
            depth: row.depth,
            open: row.chevron,
            badge: SidebarBadge::of(row),
            selected: row.selected,
            clipped: item.parts.clipped,
            ..named(SidebarControl::Row(item.index), row.label, item.slot)
        });
    }
    for (index, slot) in view.actions() {
        controls.push(named(
            SidebarControl::Action(index),
            SIDEBAR_ACTION_NAMES[index],
            slot,
        ));
    }
    controls
}

/// What the host does after a press, a key or a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarIntent {
    /// Select the row at this index: switch to its tab or space.
    Select(usize),
    /// Open (`true`) or close (`false`) the space row at this index.
    SetOpen(usize, bool),
    /// Run the footer action at this index in [`crate::SIDEBAR_ACTIONS`].
    Press(usize),
}

/// The result of a press, a key or a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SidebarOutcome {
    /// The sidebar's next state.
    pub state: SidebarState,
    /// What the host carries out, if anything.
    pub intent: Option<SidebarIntent>,
    /// The scroll offset to lay the next frame out with, when the view should move: to bring a
    /// focused row into view, or for a scroll request.
    pub scroll: Option<usize>,
}

fn unchanged(state: SidebarState) -> SidebarOutcome {
    SidebarOutcome {
        state,
        intent: None,
        scroll: None,
    }
}

/// The scroll offset that shows the row at `index`, or `None` when it shows already or nothing
/// can.
fn reveal(view: &SidebarView<'_>, index: usize) -> Option<usize> {
    let (first, shown) = (view.above, view.items.len());
    if shown == 0 {
        None
    } else if index < first {
        Some(index)
    } else if index >= first + shown {
        Some(index + 1 - shown)
    } else {
        None
    }
}

/// Focuses `control`, brings it into view when it is a row, and asks for `intent`.
fn act(
    view: &SidebarView<'_>,
    control: SidebarControl,
    intent: Option<SidebarIntent>,
) -> SidebarOutcome {
    SidebarOutcome {
        state: SidebarState {
            focus: Some(control),
        },
        intent,
        scroll: match control {
            SidebarControl::Row(index) => reveal(view, index),
            _ => None,
        },
    }
}

/// Turns a pointer press at `target` (from [`crate::sidebar_target`]) into an outcome. A press on
/// a space row's chevron opens or closes it, a press on the rest of a row selects it, and a press
/// on a footer action runs it; each focuses what it pressed. The thumb is left to the host's drag,
/// and anything else changes nothing.
#[must_use]
pub fn sidebar_click(
    view: &SidebarView<'_>,
    state: SidebarState,
    target: Option<SidebarTarget>,
) -> SidebarOutcome {
    let state = state.fit(view);
    match target {
        Some(SidebarTarget::Row { index, chevron }) if view.item(index).is_some() => {
            let row = SidebarControl::Row(index);
            match view.rows[index].chevron {
                Some(open) if chevron => act(view, row, Some(SidebarIntent::SetOpen(index, !open))),
                _ => act(view, row, Some(SidebarIntent::Select(index))),
            }
        }
        Some(SidebarTarget::Action(index))
            if SidebarControl::Action(index).rect(view).is_some() =>
        {
            act(
                view,
                SidebarControl::Action(index),
                Some(SidebarIntent::Press(index)),
            )
        }
        _ => unchanged(state),
    }
}

/// A key the host maps to the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarKey {
    /// Focus the next row or action, wrapping from the last to the first.
    Next,
    /// Focus the previous row or action, wrapping from the first to the last.
    Previous,
    /// Focus the first row.
    First,
    /// Focus the last footer action, or the last row when no action shows.
    Last,
    /// Open the focused space row.
    Open,
    /// Close the focused space row.
    Close,
    /// Select the focused row, or run the focused action.
    Activate,
}

/// Every row, shown or scrolled out, then each footer action that shows.
fn focus_ring(view: &SidebarView<'_>) -> Vec<SidebarControl> {
    (0..view.rows.len())
        .map(SidebarControl::Row)
        .chain(
            view.actions()
                .map(|(index, _)| SidebarControl::Action(index)),
        )
        .collect()
}

/// Turns a key into an outcome. Moving focus onto a row scrolled out of view asks for the scroll
/// that shows it; moving focus never selects. With nothing to focus, every key changes nothing.
#[must_use]
pub fn sidebar_key(view: &SidebarView<'_>, state: SidebarState, key: SidebarKey) -> SidebarOutcome {
    let state = state.fit(view);
    let ring = focus_ring(view);
    let Some(last) = ring.len().checked_sub(1) else {
        return unchanged(state);
    };
    let at = state
        .focus
        .and_then(|focus| ring.iter().position(|&control| control == focus));
    let row = match state.focus {
        Some(SidebarControl::Row(index)) => Some(index),
        _ => None,
    };
    let set_open = |open: bool| match row.map(|index| (index, view.rows[index].chevron)) {
        Some((index, Some(now))) if now != open => act(
            view,
            SidebarControl::Row(index),
            Some(SidebarIntent::SetOpen(index, open)),
        ),
        _ => unchanged(state),
    };
    match key {
        SidebarKey::Next => act(
            view,
            ring[at.map_or(0, |at| if at == last { 0 } else { at + 1 })],
            None,
        ),
        SidebarKey::Previous => act(
            view,
            ring[at.map_or(last, |at| at.checked_sub(1).unwrap_or(last))],
            None,
        ),
        SidebarKey::First => act(view, ring[0], None),
        SidebarKey::Last => act(view, ring[last], None),
        SidebarKey::Open => set_open(true),
        SidebarKey::Close => set_open(false),
        SidebarKey::Activate => match state.focus {
            Some(SidebarControl::Row(index)) => act(
                view,
                SidebarControl::Row(index),
                Some(SidebarIntent::Select(index)),
            ),
            Some(SidebarControl::Action(index)) => act(
                view,
                SidebarControl::Action(index),
                Some(SidebarIntent::Press(index)),
            ),
            _ => unchanged(state),
        },
    }
}

/// How a request names a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowRef<'a> {
    /// By its index in the host's full list.
    Index(usize),
    /// By its full label, matched exactly.
    Label(&'a str),
}

/// What an agent asks the sidebar to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarRequest<'a> {
    /// Focus a control.
    Focus(SidebarControl),
    /// Focus a row.
    FocusRow(RowRef<'a>),
    /// Select a row, as a press on it does.
    SelectRow(RowRef<'a>),
    /// Open (`true`) or close (`false`) a space row.
    SetOpen(RowRef<'a>, bool),
    /// Open a closed space row or close an open one, as a press on its chevron does.
    Toggle(RowRef<'a>),
    /// Run a footer action, by its index in [`crate::SIDEBAR_ACTIONS`].
    Press(usize),
    /// Scroll the list by this many rows: down when positive, up when negative. It stops at either
    /// end, and does nothing when the list has no room for any row.
    Scroll(isize),
}

/// Why a request was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarRequestError {
    /// No row or shown action matches.
    NotFound,
    /// This many rows share the label; name the row by index.
    Ambiguous(usize),
    /// The row is a tab row, which does not open or close.
    NoChildren,
}

/// Finds the row `row` names, shown or scrolled out.
///
/// # Errors
///
/// [`SidebarRequestError::NotFound`] when the index is past the last row or no row has the label,
/// and [`SidebarRequestError::Ambiguous`] with the number of matches when several rows share it.
pub fn find_row(view: &SidebarView<'_>, row: RowRef<'_>) -> Result<usize, SidebarRequestError> {
    match row {
        RowRef::Index(index) if index < view.rows.len() => Ok(index),
        RowRef::Index(_) => Err(SidebarRequestError::NotFound),
        RowRef::Label(label) => {
            let mut matches = view
                .rows
                .iter()
                .enumerate()
                .filter(|(_, row)| row.label == label)
                .map(|(index, _)| index);
            match (matches.next(), matches.count()) {
                (None, _) => Err(SidebarRequestError::NotFound),
                (Some(index), 0) => Ok(index),
                (Some(_), more) => Err(SidebarRequestError::Ambiguous(more + 1)),
            }
        }
    }
}

/// Carries out an agent's request and returns the same outcome as the press or key that does the
/// same thing. A request on a row scrolled out of view works too, and asks for the scroll that
/// shows it. Opening an open space or closing a closed one focuses it and asks for nothing.
///
/// # Errors
///
/// [`SidebarRequestError::NotFound`] when the control, row or action is not there, and
/// [`SidebarRequestError::Ambiguous`] when a label names several rows. Opening, closing or
/// toggling a tab row gives [`SidebarRequestError::NoChildren`].
pub fn sidebar_request(
    view: &SidebarView<'_>,
    state: SidebarState,
    request: SidebarRequest<'_>,
) -> Result<SidebarOutcome, SidebarRequestError> {
    let state = state.fit(view);
    let space = |row| {
        let index = find_row(view, row)?;
        view.rows[index]
            .chevron
            .map(|open| (index, open))
            .ok_or(SidebarRequestError::NoChildren)
    };
    let row_intent = |index: usize, intent| act(view, SidebarControl::Row(index), intent);
    Ok(match request {
        SidebarRequest::Focus(control) if control.exists(view) => act(view, control, None),
        SidebarRequest::Focus(_) => return Err(SidebarRequestError::NotFound),
        SidebarRequest::FocusRow(row) => row_intent(find_row(view, row)?, None),
        SidebarRequest::SelectRow(row) => {
            let index = find_row(view, row)?;
            row_intent(index, Some(SidebarIntent::Select(index)))
        }
        SidebarRequest::SetOpen(row, open) => {
            let (index, now) = space(row)?;
            row_intent(
                index,
                (now != open).then_some(SidebarIntent::SetOpen(index, open)),
            )
        }
        SidebarRequest::Toggle(row) => {
            let (index, now) = space(row)?;
            row_intent(index, Some(SidebarIntent::SetOpen(index, !now)))
        }
        SidebarRequest::Press(index) if SidebarControl::Action(index).rect(view).is_some() => act(
            view,
            SidebarControl::Action(index),
            Some(SidebarIntent::Press(index)),
        ),
        SidebarRequest::Press(_) => return Err(SidebarRequestError::NotFound),
        // With no room for any row there is nothing to scroll into view.
        SidebarRequest::Scroll(_) if view.items.is_empty() => unchanged(state),
        SidebarRequest::Scroll(rows) => {
            let first = view.above;
            let last = view.rows.len() - view.items.len();
            let to = if rows < 0 {
                first.saturating_sub(rows.unsigned_abs())
            } else {
                first
                    .saturating_add(rows.unsigned_abs())
                    .min(last.max(first))
            };
            SidebarOutcome {
                scroll: (to != first).then_some(to),
                ..unchanged(state)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        sidebar_layout, sidebar_max_scroll, sidebar_target, sidebar_view, Dot, Face, SidebarRow,
        SidebarRowSpacing, TextMetrics,
    };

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

    const LONG: &str = "a-very-long-tab-label-that-is-cut";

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

    // A 256 px column, 238 px high: a 44 px head, four 24 px rows, three 30 px actions.
    fn view_of<'a>(rows: &[SidebarRow<'a>], scroll: usize, h: usize) -> SidebarView<'a> {
        let layout = sidebar_layout(1000, Rect::new(0, 0, 256, h), rows.len(), scroll);
        sidebar_view(&Mono, 1000, CELLS, &layout, rows)
    }

    fn focus(control: SidebarControl) -> SidebarState {
        SidebarState {
            focus: Some(control),
        }
    }

    fn outcome(
        control: SidebarControl,
        intent: Option<SidebarIntent>,
        scroll: Option<usize>,
    ) -> SidebarOutcome {
        SidebarOutcome {
            state: focus(control),
            intent,
            scroll,
        }
    }

    /// A press in the middle of `rect`, through the hit test.
    fn press_at(view: &SidebarView<'_>, state: SidebarState, rect: Rect) -> SidebarOutcome {
        let target = sidebar_target(view, rect.x + rect.w / 2, rect.y + rect.h / 2);
        sidebar_click(view, state, target)
    }

    fn press(
        view: &SidebarView<'_>,
        state: SidebarState,
        control: SidebarControl,
    ) -> SidebarOutcome {
        press_at(view, state, control.rect(view).expect("shown"))
    }

    fn chevron(view: &SidebarView<'_>, index: usize) -> Rect {
        view.item(index)
            .and_then(|item| item.parts.chevron)
            .expect("a shown space row")
    }

    #[test]
    fn controls_name_the_list_every_shown_row_and_the_actions() {
        let rows = tree();
        let view = view_of(&rows, 0, 238);
        let controls = sidebar_controls(&view, focus(SidebarControl::Row(2)));
        let names: Vec<_> = controls.iter().map(|c| (c.role.name(), c.name)).collect();
        assert_eq!(
            names,
            [
                ("tree", "Workspace"),
                ("list_item", "main"),
                ("list_item", "build"),
                ("list_item", "review"),
                ("list_item", "docs"),
                ("button", "New tab"),
                ("button", "New space"),
                ("button", "Commands"),
            ]
        );
        assert_eq!(controls[0].rect, Rect::new(0, 44, 256, 96));
        assert_eq!(controls[2].rect, Rect::new(0, 68, 256, 24));
        assert_eq!(controls[5].rect, Rect::new(0, 148, 256, 30));
        let state: Vec<_> = controls
            .iter()
            .map(|c| (c.depth, c.open, c.badge, c.selected, c.focused))
            .collect();
        assert_eq!(
            state[1..5],
            [
                (0, Some(true), None, false, false),
                (1, None, Some(SidebarBadge::Mail(3)), true, false),
                (1, None, Some(SidebarBadge::NeedsYou(2)), false, true),
                (0, Some(false), None, false, false),
            ]
        );
        assert!(controls.iter().all(|c| !c.clipped));
    }

    #[test]
    fn a_clipped_row_keeps_its_full_name_and_scrolled_out_rows_are_counted() {
        let rows = tree();
        let view = view_of(&rows, 3, 238);
        assert_eq!((view.above, view.below), (3, 0));
        let controls = sidebar_controls(&view, SidebarState::default());
        let long = controls
            .iter()
            .find(|c| c.control == SidebarControl::Row(6))
            .expect("row 6 shows");
        // 33 characters in 192 px of room: drawn cut, named in full.
        assert_eq!(long.name, LONG);
        assert!(long.clipped);
        assert_eq!(controls.iter().filter(|c| c.clipped).count(), 1);
        assert!(controls.iter().all(|c| c.control != SidebarControl::Row(0)));
    }

    #[test]
    fn selecting_a_row_by_click_key_and_request_reach_the_same_state() {
        let rows = tree();
        let view = view_of(&rows, 0, 238);
        let start = focus(SidebarControl::Row(1));
        let want = outcome(SidebarControl::Row(2), Some(SidebarIntent::Select(2)), None);
        assert_eq!(press(&view, start, SidebarControl::Row(2)), want);
        let moved = sidebar_key(&view, start, SidebarKey::Next);
        assert_eq!(moved, outcome(SidebarControl::Row(2), None, None));
        assert_eq!(sidebar_key(&view, moved.state, SidebarKey::Activate), want);
        for row in [RowRef::Index(2), RowRef::Label("review")] {
            assert_eq!(
                sidebar_request(&view, start, SidebarRequest::SelectRow(row)),
                Ok(want)
            );
        }
        // A space row selects too, from anywhere but its chevron.
        let space = outcome(SidebarControl::Row(3), Some(SidebarIntent::Select(3)), None);
        assert_eq!(press(&view, start, SidebarControl::Row(3)), space);
    }

    #[test]
    fn opening_and_closing_a_space_by_chevron_key_and_request_reach_the_same_state() {
        let rows = tree();
        let view = view_of(&rows, 0, 238);
        let start = SidebarState::default();
        let close = outcome(
            SidebarControl::Row(0),
            Some(SidebarIntent::SetOpen(0, false)),
            None,
        );
        assert_eq!(press_at(&view, start, chevron(&view, 0)), close);
        let on_main = focus(SidebarControl::Row(0));
        assert_eq!(sidebar_key(&view, on_main, SidebarKey::Close), close);
        for request in [
            SidebarRequest::Toggle(RowRef::Label("main")),
            SidebarRequest::SetOpen(RowRef::Index(0), false),
        ] {
            assert_eq!(sidebar_request(&view, start, request), Ok(close));
        }
        let open = outcome(
            SidebarControl::Row(3),
            Some(SidebarIntent::SetOpen(3, true)),
            None,
        );
        assert_eq!(press_at(&view, start, chevron(&view, 3)), open);
        assert_eq!(
            sidebar_key(&view, focus(SidebarControl::Row(3)), SidebarKey::Open),
            open
        );
        assert_eq!(
            sidebar_request(&view, start, SidebarRequest::Toggle(RowRef::Index(3))),
            Ok(open)
        );
        // Asking for the state a space is already in focuses it and asks for nothing.
        assert_eq!(sidebar_key(&view, on_main, SidebarKey::Open).intent, None);
        assert_eq!(
            sidebar_request(
                &view,
                start,
                SidebarRequest::SetOpen(RowRef::Index(0), true)
            ),
            Ok(outcome(SidebarControl::Row(0), None, None))
        );
        // A tab row has no children: the keys do nothing and requests are refused.
        let on_tab = focus(SidebarControl::Row(1));
        assert_eq!(sidebar_key(&view, on_tab, SidebarKey::Close).intent, None);
        assert_eq!(sidebar_key(&view, on_tab, SidebarKey::Open).intent, None);
        assert_eq!(
            sidebar_request(&view, start, SidebarRequest::Toggle(RowRef::Index(1))),
            Err(SidebarRequestError::NoChildren)
        );
        assert_eq!(
            sidebar_request(
                &view,
                start,
                SidebarRequest::SetOpen(RowRef::Index(1), true)
            ),
            Err(SidebarRequestError::NoChildren)
        );
    }

    #[test]
    fn pressing_a_footer_action_by_click_key_and_request_reach_the_same_state() {
        let rows = tree();
        let view = view_of(&rows, 0, 238);
        let want = outcome(
            SidebarControl::Action(1),
            Some(SidebarIntent::Press(1)),
            None,
        );
        assert_eq!(
            press(&view, SidebarState::default(), SidebarControl::Action(1)),
            want
        );
        let last = sidebar_key(&view, SidebarState::default(), SidebarKey::Last);
        assert_eq!(last.state, focus(SidebarControl::Action(2)));
        let back = sidebar_key(&view, last.state, SidebarKey::Previous);
        assert_eq!(sidebar_key(&view, back.state, SidebarKey::Activate), want);
        assert_eq!(
            sidebar_request(&view, SidebarState::default(), SidebarRequest::Press(1)),
            Ok(want)
        );
        // In a short column only the first action has room; the others are not there to press.
        let short = view_of(&rows, 0, 60);
        let shown: Vec<_> = sidebar_controls(&short, SidebarState::default())
            .iter()
            .map(|c| c.name)
            .collect();
        assert_eq!(shown, ["New tab"]);
        for request in [
            SidebarRequest::Press(2),
            SidebarRequest::Focus(SidebarControl::Action(2)),
            SidebarRequest::Press(3),
        ] {
            assert_eq!(
                sidebar_request(&short, SidebarState::default(), request),
                Err(SidebarRequestError::NotFound)
            );
        }
    }

    #[test]
    fn keys_walk_every_row_and_scroll_the_focus_into_view() {
        let rows = tree();
        let top = view_of(&rows, 0, 238);
        let key = |view, control, key| sidebar_key(view, focus(control), key);
        // Rows 0 to 3 show: moving past row 3 asks for the scroll that shows row 4.
        assert_eq!(
            key(&top, SidebarControl::Row(3), SidebarKey::Next),
            outcome(SidebarControl::Row(4), None, Some(1))
        );
        assert_eq!(
            key(&top, SidebarControl::Row(6), SidebarKey::Next),
            outcome(SidebarControl::Action(0), None, None)
        );
        assert_eq!(
            key(&top, SidebarControl::Action(2), SidebarKey::Next),
            outcome(SidebarControl::Row(0), None, None)
        );
        assert_eq!(
            key(&top, SidebarControl::Row(0), SidebarKey::Previous),
            outcome(SidebarControl::Action(2), None, None)
        );
        assert_eq!(
            sidebar_key(&top, SidebarState::default(), SidebarKey::Next),
            outcome(SidebarControl::Row(0), None, None)
        );
        assert_eq!(
            key(&top, SidebarControl::List, SidebarKey::Next),
            outcome(SidebarControl::Row(0), None, None)
        );
        // Rows 3 to 6 show: going back above them scrolls up to the focused row.
        let end = view_of(&rows, 3, 238);
        assert_eq!(
            key(&end, SidebarControl::Row(3), SidebarKey::Previous),
            outcome(SidebarControl::Row(2), None, Some(2))
        );
        assert_eq!(
            key(&end, SidebarControl::Action(1), SidebarKey::First),
            outcome(SidebarControl::Row(0), None, Some(0))
        );
        // Selecting a row scrolled out brings it into view as it selects.
        assert_eq!(
            key(&end, SidebarControl::Row(0), SidebarKey::Activate),
            outcome(
                SidebarControl::Row(0),
                Some(SidebarIntent::Select(0)),
                Some(0)
            )
        );
        // With no rows and no room for actions, keys change nothing.
        let empty = view_of(&rows[..0], 0, 44);
        for k in [SidebarKey::Next, SidebarKey::Last, SidebarKey::Activate] {
            assert_eq!(
                sidebar_key(&empty, SidebarState::default(), k),
                outcome_none()
            );
        }
    }

    fn outcome_none() -> SidebarOutcome {
        SidebarOutcome {
            state: SidebarState::default(),
            intent: None,
            scroll: None,
        }
    }

    #[test]
    fn requests_reach_rows_scrolled_out_and_name_missing_and_ambiguous_rows() {
        let rows = tree();
        let top = view_of(&rows, 0, 238);
        let ask = |request| sidebar_request(&top, SidebarState::default(), request);
        let select_long = ask(SidebarRequest::SelectRow(RowRef::Label(LONG)));
        assert_eq!(
            select_long,
            Ok(outcome(
                SidebarControl::Row(6),
                Some(SidebarIntent::Select(6)),
                Some(3)
            ))
        );
        // Once the host scrolls there, a press on the row gives the same state and intent.
        let scrolled = view_of(&rows, 3, 238);
        let pressed = press(&scrolled, SidebarState::default(), SidebarControl::Row(6));
        assert_eq!(
            (Ok(pressed.state), Ok(pressed.intent)),
            (select_long.map(|o| o.state), select_long.map(|o| o.intent))
        );
        assert_eq!(
            ask(SidebarRequest::FocusRow(RowRef::Index(5))),
            Ok(outcome(SidebarControl::Row(5), None, Some(2)))
        );
        assert_eq!(
            ask(SidebarRequest::Focus(SidebarControl::List)),
            Ok(outcome(SidebarControl::List, None, None))
        );
        assert_eq!(
            ask(SidebarRequest::SelectRow(RowRef::Label("build"))),
            Err(SidebarRequestError::Ambiguous(2))
        );
        assert_eq!(
            ask(SidebarRequest::SelectRow(RowRef::Index(5))),
            Ok(outcome(
                SidebarControl::Row(5),
                Some(SidebarIntent::Select(5)),
                Some(2)
            ))
        );
        for request in [
            SidebarRequest::SelectRow(RowRef::Label("nope")),
            SidebarRequest::FocusRow(RowRef::Index(7)),
            SidebarRequest::Focus(SidebarControl::Row(7)),
            SidebarRequest::Toggle(RowRef::Label("nope")),
        ] {
            assert_eq!(ask(request), Err(SidebarRequestError::NotFound));
        }
    }

    #[test]
    fn scroll_requests_move_the_view_and_stop_at_the_ends() {
        let rows = tree();
        let on_build = focus(SidebarControl::Row(1));
        let scroll = |view: &SidebarView<'_>, by| {
            sidebar_request(view, on_build, SidebarRequest::Scroll(by)).map(|o| (o.state, o.scroll))
        };
        let top = view_of(&rows, 0, 238);
        assert_eq!(scroll(&top, 2), Ok((on_build, Some(2))));
        assert_eq!(scroll(&top, 10), Ok((on_build, Some(3))));
        assert_eq!(scroll(&top, -1), Ok((on_build, None)));
        let end = view_of(&rows, 3, 238);
        assert_eq!(scroll(&end, 1), Ok((on_build, None)));
        assert_eq!(scroll(&end, -2), Ok((on_build, Some(1))));
        assert_eq!(scroll(&end, isize::MIN), Ok((on_build, Some(0))));
        // The last offset a request reaches is the one the layout stops at.
        assert_eq!(sidebar_max_scroll(1000, 238, rows.len()), 3);
    }

    #[test]
    fn scroll_requests_do_nothing_when_no_row_fits() {
        let rows = tree();
        let on_build = focus(SidebarControl::Row(1));
        // 150 px leaves 8 px for the list: no 24 px row fits, so the view shows none.
        for scroll in [0, 3] {
            let view = view_of(&rows, scroll, 150);
            assert!(view.items.is_empty());
            for by in [1, 5, -1, isize::MIN, isize::MAX] {
                assert_eq!(
                    sidebar_request(&view, on_build, SidebarRequest::Scroll(by)),
                    Ok(outcome(SidebarControl::Row(1), None, None)),
                    "scrolled to {scroll}, by {by}"
                );
            }
        }
    }

    #[test]
    fn focus_follows_the_view_when_rows_go_away() {
        let rows = tree();
        let fit = |view: &SidebarView<'_>, control| focus(control).fit(view).focus;
        assert_eq!(
            fit(&view_of(&rows[..3], 0, 238), SidebarControl::Row(6)),
            Some(SidebarControl::Row(2))
        );
        assert_eq!(
            fit(&view_of(&rows, 0, 60), SidebarControl::Action(2)),
            Some(SidebarControl::Row(6))
        );
        assert_eq!(
            fit(&view_of(&rows[..0], 0, 60), SidebarControl::Row(0)),
            None
        );
        assert_eq!(
            fit(&view_of(&rows[..0], 0, 60), SidebarControl::List),
            Some(SidebarControl::List)
        );
        // A row scrolled out keeps focus, though no shown control is marked focused.
        let end = view_of(&rows, 3, 238);
        assert_eq!(
            fit(&end, SidebarControl::Row(0)),
            Some(SidebarControl::Row(0))
        );
        assert!(sidebar_controls(&end, focus(SidebarControl::Row(0)))
            .iter()
            .all(|c| !c.focused));
        // The next key goes on from the focused row, not from the first one shown.
        assert_eq!(
            sidebar_key(&end, focus(SidebarControl::Row(0)), SidebarKey::Next),
            outcome(SidebarControl::Row(1), None, Some(1))
        );
    }
}
