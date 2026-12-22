//! An agent as it appears in the scene.

pub mod draw;
pub mod motion;
pub mod whereabouts;

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::avatar::whereabouts::{
    Entrance, Exit, Rooms, Seen, Spot, Whereabouts, spot, walk_in,
};
use crate::scene::layout::Facing;
use crate::scene::walk::Walk;

/// An agent in the scene, in `room`.
#[derive(Clone, Debug, PartialEq)]
pub struct Avatar {
    pub room: Room,
    pub whereabouts: Whereabouts,
}

impl Avatar {
    /// An avatar new to `room` at `now`. On the office's `first` frame it
    /// appears at its place, and otherwise walks in by the nearer door.
    pub fn new(room: Room, first: bool, now: Duration) -> Avatar {
        let whereabouts = match first {
            true => Whereabouts::Appeared(None),
            false => Whereabouts::Due {
                entrance: Entrance::Nearer,
                not_before: now,
                place: None,
                exit: None,
            },
        };
        Avatar { room, whereabouts }
    }

    pub fn place(&self) -> Option<usize> {
        match self.whereabouts {
            Whereabouts::Appeared(place) | Whereabouts::Due { place, .. } => place,
            Whereabouts::Walking { place, .. } | Whereabouts::Placed(place) => Some(place),
            Whereabouts::Standing(_) | Whereabouts::Leaving(_) => None,
        }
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

    /// The room and spot a walk from where it is at `now` sets off from,
    /// when it is in a picture.
    pub fn at(&self, now: Duration, rooms: &Rooms) -> Option<(Room, Spot)> {
        if let Some(exit) = self.exit().filter(|e| now < e.walk.end()) {
            return Some((exit.room, (exit.walk.at(now).0, None)));
        }
        let layout = &rooms[self.room.index()].layout;
        let at = match &self.whereabouts {
            Whereabouts::Appeared(Some(place)) | Whereabouts::Placed(place) => spot(layout, *place),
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
            Whereabouts::Appeared(Some(place)) | Whereabouts::Placed(place) => {
                Some(Seen::Place(*place))
            }
            Whereabouts::Walking { walk, place } if walk.done(now) => Some(Seen::Place(*place)),
            Whereabouts::Walking { walk, .. } => Some(walking(self.room, walk, now)),
            Whereabouts::Due {
                entrance: Entrance::Door(side),
                place: Some(_),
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
            Whereabouts::Due { place: Some(_), .. } => true,
            Whereabouts::Walking { walk, .. } => !walk.done(now),
            _ => self.exit().is_some_and(|e| !e.walk.done(now)),
        }
    }

    /// Moves on to `now`: exits end, an avatar due in sets off once it has a
    /// place, and walks end at their places. False once it has walked out of
    /// the office.
    pub fn step(&mut self, now: Duration, rooms: &Rooms) -> bool {
        match &mut self.whereabouts {
            Whereabouts::Leaving(exit) => return now < exit.walk.end(),
            Whereabouts::Due { exit, .. } => drop(exit.take_if(|e| now >= e.walk.end())),
            _ => {}
        }
        let shown = &rooms[self.room.index()];
        match self.whereabouts {
            Whereabouts::Due {
                entrance,
                not_before,
                place: Some(place),
                exit: None,
            } if now >= not_before => {
                self.whereabouts = walk_in(shown, entrance, place, not_before)
            }
            Whereabouts::Due {
                entrance: Entrance::Appear,
                place,
                exit: None,
                ..
            } => self.whereabouts = Whereabouts::Appeared(place),
            _ => {}
        }
        if let Whereabouts::Walking { walk, place } = &self.whereabouts
            && walk.done(now)
        {
            self.whereabouts = Whereabouts::Placed(*place);
        }
        true
    }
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
