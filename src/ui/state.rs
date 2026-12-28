//! The UI's state, the messages that change it, and what they ask the caller
//! to do.
//!
//! `ui::update` applies one message and returns what the caller must do outside
//! the UI. `reconcile` keeps the selection on a row after the rows change.

use std::path::PathBuf;

use crate::domain::metadata::ticket::{TicketPattern, TicketUrl};
use ratatui::layout::{Position, Rect};

use crate::domain::presence::Thresholds;
use crate::open_url::SafeUrl;
use crate::scene::anchor::Anchor;
use crate::scene::view::View;
use crate::ui::column::Column;
use crate::ui::divider::Split;
use crate::ui::rows::{Row, Sort};
use crate::ui::theme::Palette;

/// A table cell the selection can sit on, in table order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cell {
    #[default]
    Agent,
    Ticket,
    PullRequest,
}

impl Cell {
    pub const ALL: [Cell; 3] = [Cell::Agent, Cell::Ticket, Cell::PullRequest];

    pub fn column(self) -> Column {
        match self {
            Cell::Agent => Column::Agent,
            Cell::Ticket => Column::Ticket,
            Cell::PullRequest => Column::PullRequest,
        }
    }

    /// Whether `row` has something in this cell. The Agent cell always does.
    pub fn filled(self, row: &Row) -> bool {
        match self {
            Cell::Agent => true,
            Cell::Ticket => row.ticket.is_some(),
            Cell::PullRequest => row.agent.pull_request.is_some(),
        }
    }
}

/// A one-line message in the footer, shown until the next key or click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hint {
    NoTicketUrl,
    CouldNotOpen,
}

impl Hint {
    pub fn text(self) -> &'static str {
        match self {
            Hint::NoTicketUrl => "Set --ticket-url or AGENT_OFFICE_TICKET_URL to open tickets",
            Hint::CouldNotOpen => "Could not open the link",
        }
    }
}

/// Something drawn where a click can land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// An agent's name in a room or its table row.
    Agent(PathBuf),

    /// A filled Ticket or PR cell.
    Cell(PathBuf, Cell),
}

/// One step through the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
}

/// What the arrow keys act on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    /// They move the selection.
    #[default]
    Table,

    /// They pan the rooms.
    Rooms,
}

/// What the person asked for, from a key or the mouse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    Quit,

    /// A move through the rows with a key.
    Move(Step),

    /// A move through the rows with the wheel, which keeps the hint.
    Scroll(Step),
    Left,
    Right,
    Enter,
    CycleSort,
    Rescan,

    /// A click, with what was drawn there, if anything.
    Click(Option<Target>),

    /// Steps deeper, or shallower when negative, for every room of the pixel
    /// office, about a point in a room's picture, with the view that picture
    /// was drawn at.
    Zoom(i8, Anchor, View),

    /// Moves every room's picture by thousandths of its panel, from the view
    /// a picture was drawn at.
    Pan(i32, i32, View),
    SwitchFocus,

    /// A press on the divider, which starts a drag.
    GrabDivider,

    /// A drag to a new split, which counts only while the divider is held.
    DragDivider(Split),
    ReleaseDivider,

    /// A middle-button press at a point in a room's picture, which starts a
    /// pan of every room by how far the pointer is dragged across it.
    GrabPan(Position, Picture),

    /// A drag to a point, which counts only while a pan is held.
    DragPan(Position),
    ReleasePan,
}

/// A room's picture as drawn: the cells it covers and the view it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    pub area: Rect,
    pub view: View,
}

/// A pan in progress, from where the pointer pressed in a picture and the
/// view it began with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanGrab {
    pub at: Position,
    pub area: Rect,
    pub view: View,
}

/// What the caller must do after an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Quit,
    Rescan,
    Open(SafeUrl),
}

/// What the person has picked, and the settings the view is drawn with.
#[derive(Clone, Debug, Default)]
pub struct Ui {
    pub sort: Sort,

    /// The selected agent, by transcript path.
    pub selected: Option<PathBuf>,

    /// The cell picked with ← and →, kept across rows. A row with nothing in
    /// it falls back to its Agent cell.
    pub cell: Cell,
    pub hint: Option<Hint>,
    pub focus: Focus,

    /// How far in the pixel office is zoomed, and where, for every room at
    /// once. `None` until the person zooms or pans, while each room frames
    /// its own places.
    pub view: Option<View>,

    /// The pan the person is dragging, while the middle button is held.
    pub pan_grab: Option<PanGrab>,

    /// How the office and table share the frame, and whether the person is
    /// dragging the divider between them.
    pub split: Split,
    pub divider_held: bool,
    pub thresholds: Thresholds,
    pub palette: Palette,
    pub ticket_pattern: TicketPattern,
    pub ticket_url: Option<TicketUrl>,
}

impl Ui {
    /// The selected agent's position in `rows`.
    pub fn selected_index(&self, rows: &[Row]) -> Option<usize> {
        let id = self.selected.as_ref()?;
        rows.iter().position(|r| &r.agent.id == id)
    }

    /// The cell the selection is on in `row`.
    pub fn cell_in(&self, row: &Row) -> Cell {
        match self.cell.filled(row) {
            true => self.cell,
            false => Cell::Agent,
        }
    }

    /// Moves the selection to the first row when its agent is gone.
    pub fn reconcile(&mut self, rows: &[Row]) {
        if self.selected_index(rows).is_none() {
            self.selected = rows.first().map(|r| r.agent.id.clone());
        }
    }
}
