//! Where an avatar is and whether it is moving there, and how it is drawn at
//! a given time.

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::floor::Shown;
use crate::scene::layout::{Facing, Layout};
use crate::scene::props::Side;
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

    /// The door nearer its place.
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

/// Where an avatar is, and whether it is moving there. Places index its room's layout's places.
#[derive(Clone, Debug, PartialEq)]
pub enum Whereabouts {
    /// At its place, once it has one, without having walked there: from the
    /// office's first frame, or from its room's panel being resized.
    Appeared(Option<usize>),

    /// Off its room's picture, due in through `entrance` from `not_before`
    /// once it has a place, and walking out of the room it left while
    /// `exit` lasts.
    Due {
        entrance: Entrance,
        not_before: Duration,
        place: Option<usize>,
        exit: Option<Exit>,
    },

    /// In its room without a place, where it stopped.
    Standing(Spot),
    Walking {
        walk: Walk,
        place: usize,
    },
    Placed(usize),

    /// Gone home, and walking out of the office.
    Leaving(Exit),
}

/// How an avatar is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seen {
    /// At this place in its room.
    Place(usize),

    /// Walking in `room`, at this frame of the walk cycle.
    Walking {
        room: Room,
        at: Point,
        facing: Facing,
        frame: u8,
    },
}

pub fn spot(layout: &Layout, place: usize) -> Spot {
    let p = layout.places[place];
    ((p.x, p.y), p.piece)
}

/// The walk in through `entrance` to `place`, setting off at `start`.
pub fn walk_in(shown: &Shown, entrance: Entrance, place: usize, start: Duration) -> Whereabouts {
    let to = spot(&shown.layout, place);
    let side = match entrance {
        Entrance::Door(side) => side,
        Entrance::Nearer => shown.walkway.nearer(to.0.0),
        Entrance::Appear => return Whereabouts::Appeared(Some(place)),
    };
    let route = shown.walkway.walk_in(side, to);
    Whereabouts::Walking {
        walk: Walk { route, start },
        place,
    }
}
