//! An agent as it appears in the scene.

pub mod draw;
pub mod motion;
pub mod outfit;
pub mod pairing;
pub mod pose;
pub mod retier;
pub mod step;
pub mod visit;
pub mod whereabouts;

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::avatar::pairing::Seated;
use crate::scene::avatar::visit::solo;
use crate::scene::avatar::whereabouts::{
    Entrance, Exit, Goal, Rooms, Seat, Seen, Spot, Visit, Whereabouts,
};
use crate::scene::floor::Shown;
use crate::scene::layout::{Drink, Facing, Fixture};
use crate::scene::route::Point;
use crate::scene::walk::Walk;

/// An agent in the scene, in `room`.
#[derive(Clone, Debug, PartialEq)]
pub struct Avatar {
    /// A hash of its agent's transcript path, which seeds its choices.
    pub key: u64,
    pub room: Room,
    pub whereabouts: Whereabouts,

    /// The drink it holds.
    pub drink: Option<Drink>,

    /// What it follows at the game table it plays at, once it has settled there.
    pub seated: Option<Seated>,
}

fn walking(room: Room, walk: &Walk, now: Duration) -> Seen {
    let (at, facing) = walk.at(now);
    let frame = walk.frame(now);
    Seen::Walking {
        room,
        at,
        facing,
        frame,
    }
}

impl Avatar {
    /// An avatar new to `room` at `now`. On the office's `first` frame it
    /// appears at its place, and otherwise walks in by the nearer door.
    pub fn new(key: u64, room: Room, first: bool, now: Duration) -> Avatar {
        let whereabouts = match first {
            true => Whereabouts::Appeared(None),
            false => Whereabouts::Due {
                entrance: Entrance::Nearer,
                not_before: now,
                goal: None,
                exit: None,
            },
        };
        Avatar {
            key,
            room,
            whereabouts,
            drink: None,
            seated: None,
        }
    }

    pub fn seat(&self) -> Option<Seat> {
        match self.whereabouts {
            Whereabouts::Appeared(seat) => seat,
            Whereabouts::Due { goal, .. } => goal.map(Goal::seat),
            Whereabouts::Walking { goal, .. } => Some(goal.seat()),
            Whereabouts::Grabbing { seat, .. } | Whereabouts::Placed { seat, .. } => Some(seat),
            Whereabouts::Visiting { seat, .. } => Some(seat),
            Whereabouts::Standing(_) | Whereabouts::Leaving(_) => None,
        }
    }

    pub fn place(&self) -> Option<usize> {
        self.seat().map(|s| s.place)
    }

    pub fn leaving(&self) -> bool {
        matches!(self.whereabouts, Whereabouts::Leaving(_))
    }

    fn exit(&self) -> Option<&Exit> {
        match &self.whereabouts {
            Whereabouts::Due { exit, .. } => exit.as_ref(),
            Whereabouts::Leaving(exit) => Some(exit),
            _ => None,
        }
    }

    /// Where it stands at its place in `shown`.
    fn at_seat(&self, shown: &Shown, seat: Seat) -> Spot {
        solo(self.key, &shown.layout.places[seat.place], seat.since)
    }

    /// Where it is drawn at its place in `shown` at `now`: at rest at the
    /// spot it stands for, or where its game has it.
    fn standing(&self, shown: &Shown, seat: Seat, now: Duration) -> Spot {
        let place = &shown.layout.places[seat.place];
        let first = place.partner.is_none_or(|p| seat.place < p);
        let feet = match (place.fixture, self.seated.as_ref()) {
            (Fixture::Game(game), Some(seated)) => {
                game.feet(seated, (place.x, place.y), first, now)
            }
            _ => None,
        };
        match feet {
            Some(at) => (at, place.piece),
            None => self.at_seat(shown, seat),
        }
    }

    /// Where it stands at a prop stop in `shown`.
    fn at_stop(&self, shown: &Shown, visit: Visit) -> Point {
        solo(self.key, &shown.layout.props[visit.stop], visit.since).0
    }

    /// The room and spot a walk from where it is at `now` sets off from,
    /// when it is in a picture.
    pub fn at(&self, now: Duration, rooms: &Rooms) -> Option<(Room, Spot)> {
        if let Some(exit) = self.exit().filter(|e| now < e.walk.end()) {
            return Some((exit.room, (exit.walk.at(now).0, None)));
        }
        let shown = &rooms[self.room.index()];
        let at = match &self.whereabouts {
            Whereabouts::Appeared(Some(seat)) | Whereabouts::Placed { seat, .. } => {
                self.standing(shown, *seat, now)
            }
            Whereabouts::Visiting { visit, .. } => (self.at_stop(shown, *visit), None),
            Whereabouts::Grabbing { at, .. } => (*at, None),
            Whereabouts::Walking { walk, .. } => (walk.at(now).0, None),
            Whereabouts::Standing((at, _)) => (*at, None),
            _ => return None,
        };
        Some((self.room, at))
    }

    /// How it is drawn at `now`. One due in through a door waits drawn,
    /// out of sight, below it.
    pub fn seen(&self, now: Duration, rooms: &Rooms) -> Option<Seen> {
        if let Some(exit) = self.exit().filter(|e| now < e.walk.end()) {
            return Some(walking(exit.room, &exit.walk, now));
        }
        match &self.whereabouts {
            Whereabouts::Appeared(Some(seat)) => Some(Seen::At {
                seat: *seat,
                arrived: seat.since,
            }),
            Whereabouts::Placed { seat, arrived } => Some(Seen::At {
                seat: *seat,
                arrived: *arrived,
            }),
            Whereabouts::Walking { walk, goal } if walk.done(now) => Some(match *goal {
                Goal::Prop { visit, .. } => Seen::Visiting(visit),
                goal => Seen::At {
                    seat: goal.seat(),
                    arrived: walk.end(),
                },
            }),
            Whereabouts::Walking { walk, .. } => Some(walking(self.room, walk, now)),
            Whereabouts::Grabbing { at, since, .. } => Some(Seen::Grabbing {
                at: *at,
                since: *since,
            }),
            Whereabouts::Visiting { visit, .. } => Some(Seen::Visiting(*visit)),
            Whereabouts::Due {
                entrance: Entrance::Door(side),
                goal: Some(_),
                ..
            } => Some(Seen::Walking {
                room: self.room,
                at: rooms[self.room.index()].walkway.offstage(*side),
                facing: Facing::Up,
                frame: 0,
            }),
            _ => None,
        }
    }

    /// Whether how it is drawn changes with time after `now`. One waiting
    /// for a place in a full room waits for something else to change.
    pub fn moving(&self, now: Duration) -> bool {
        match &self.whereabouts {
            Whereabouts::Due { goal: Some(_), .. } | Whereabouts::Grabbing { .. } => true,
            Whereabouts::Walking { walk, .. } => !walk.done(now),
            _ => self.exit().is_some_and(|e| !e.walk.done(now)),
        }
    }
}
