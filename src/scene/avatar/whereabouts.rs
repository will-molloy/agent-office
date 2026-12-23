//! Where an avatar is and whether it is moving there, and how it is drawn at
//! a given time.

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::floor::Shown;
use crate::scene::layout::{Drink, Facing};
use crate::scene::props::{Prop, Side};
use crate::scene::route::Point;
use crate::scene::walk::Walk;

/// Every room as shown, indexed by `Room::index`.
pub type Rooms = [Shown; Room::ALL.len()];

/// A point on a room's floor, and the piece it is in, if any.
pub type Spot = (Point, Option<usize>);

/// Which door an avatar walks in through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Entrance {
    Door(Side),

    /// The door nearer where it is going.
    Nearer,

    /// None: it appears at its place.
    Appear,
}

/// A walk out of a room through its front edge and off its picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Exit {
    pub room: Room,
    pub side: Side,
    pub walk: Walk,
}

impl Exit {
    pub fn new(rooms: &Rooms, room: Room, from: Spot, side: Side, now: Duration) -> Exit {
        let walk = rooms[room.index()].walkway.walk_out(from, side, now);
        Exit { room, side, walk }
    }
}

/// An avatar's place in its room's layout, and when it took it, which seeds
/// where it stands there and what it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub place: usize,
    pub since: Duration,
}

/// A trip from a place to one of the room's prop stops, whose place stays its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visit {
    /// Its stop, in the room's layout's props, and the prop that stood there.
    pub stop: usize,
    pub prop: &'static Prop,

    /// When it set off, which seeds where it stands; when it gets there;
    /// and when it sets off back.
    pub since: Duration,
    pub arrived: Duration,
    pub until: Duration,
}

/// Where a walk inside a room ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    Place(Seat),

    /// The drinks machine at `at` pouring `drink`, on the way to its place.
    Station {
        drink: Drink,
        at: Point,
        seat: Seat,
    },
    Prop {
        seat: Seat,
        visit: Visit,
    },
}

impl Goal {
    pub fn seat(self) -> Seat {
        match self {
            Goal::Place(seat) | Goal::Station { seat, .. } | Goal::Prop { seat, .. } => seat,
        }
    }
}

/// Where an avatar is, and whether it is moving there. Places index its
/// room's layout's places.
#[derive(Clone, Debug, PartialEq)]
pub enum Whereabouts {
    /// At its place, once it has one, without having walked there: from the
    /// office's first frame, or from its room's panel being resized.
    Appeared(Option<Seat>),

    /// Off its room's picture, due in through `entrance` from `not_before`
    /// once it has somewhere to go, and walking out of the room it left
    /// while `exit` lasts.
    Due {
        entrance: Entrance,
        not_before: Duration,
        goal: Option<Goal>,
        exit: Option<Exit>,
    },

    /// In its room without a place, where it stopped.
    Standing(Spot),
    Walking {
        walk: Walk,
        goal: Goal,
    },

    /// Taking `drink` at a drinks machine from `since`, then walking to its place.
    Grabbing {
        drink: Drink,
        at: Point,
        since: Duration,
        seat: Seat,
    },
    Placed {
        seat: Seat,
        arrived: Duration,
    },
    Visiting {
        seat: Seat,
        visit: Visit,
    },

    /// Gone home, and walking out of the office.
    Leaving(Exit),
}

/// How an avatar is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seen {
    /// At its place since `arrived`.
    At {
        seat: Seat,
        arrived: Duration,
    },
    Visiting(Visit),
    Grabbing {
        at: Point,
        since: Duration,
    },

    /// Walking in `room`, at this frame of the walk cycle.
    Walking {
        room: Room,
        at: Point,
        facing: Facing,
        frame: u8,
    },
}
