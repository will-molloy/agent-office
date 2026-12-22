//! How avatars follow a room's new picture: a new tier in the same panel, or
//! a resized panel.

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::avatar::Avatar;
use crate::scene::avatar::visit::nearest_station;
use crate::scene::avatar::whereabouts::{Entrance, Exit, Goal, Rooms, Seat, Visit, Whereabouts};
use crate::scene::layout::{Fixture, Place};
use crate::scene::route::Point;
use crate::scene::walk::Walk;

impl Avatar {
    /// Follows `room`'s change of tier in the same panel, whose grid moved
    /// from corner `from` to `to`. One walking out of it walks out of the new
    /// picture from where it is, and comes in to its next room no earlier
    /// than that ends. One standing in it keeps its spot, one fetching a
    /// drink goes to the machine nearest its place, a visit whose prop no
    /// longer stands at its stop ends, and one walking walks on from where
    /// it is.
    pub fn retier(&mut self, room: Room, (from, to): (Point, Point), now: Duration, rooms: &Rooms) {
        let moved = |(x, y): Point| (x + to.0 - from.0, y + to.1 - from.1);
        if let Whereabouts::Leaving(exit)
        | Whereabouts::Due {
            exit: Some(exit), ..
        } = &mut self.whereabouts
            && exit.room == room
        {
            let at = (moved(exit.walk.at(now).0), None);
            *exit = Exit::new(rooms, room, at, exit.side, now);
            let end = exit.walk.end();
            if let Whereabouts::Due { not_before, .. } = &mut self.whereabouts {
                *not_before = (*not_before).max(end);
            }
        }
        if self.room != room {
            return;
        }
        let shown = &rooms[room.index()];
        let layout = &shown.layout;
        let station = |drink, seat: Seat| {
            let Place { x, y, .. } = layout.places[seat.place];
            nearest_station(layout, drink, (x, y)).expect("a room with couches has drinks")
        };
        let stands = |visit: &Visit| {
            let stop = layout.props.get(visit.stop);
            stop.is_some_and(|s| s.fixture == Fixture::Prop(visit.prop))
        };
        let refound = |goal| match goal {
            Goal::Station { drink, seat, .. } => Goal::Station {
                drink,
                at: station(drink, seat),
                seat,
            },
            Goal::Prop { seat, visit } if !stands(&visit) => Goal::Place(seat),
            goal => goal,
        };
        self.whereabouts =
            match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
                Whereabouts::Standing((at, _)) => Whereabouts::Standing((moved(at), None)),
                Whereabouts::Due {
                    entrance,
                    not_before,
                    goal,
                    exit,
                } => Whereabouts::Due {
                    entrance,
                    not_before,
                    goal: goal.map(refound),
                    exit,
                },
                Whereabouts::Grabbing {
                    drink, since, seat, ..
                } => Whereabouts::Grabbing {
                    drink,
                    at: station(drink, seat),
                    since,
                    seat,
                },
                Whereabouts::Visiting { seat, visit } if !stands(&visit) => Whereabouts::Placed {
                    seat,
                    arrived: visit.arrived,
                },
                Whereabouts::Walking { walk, goal } => {
                    let goal = refound(goal);
                    let from = (moved(walk.at(now).0), None);
                    let route = shown.walkway.route(from, self.spot(shown, goal));
                    let walk = Walk { route, start: now };
                    Whereabouts::Walking { walk, goal }
                }
                phase => phase,
            };
    }

    /// Starts it again where the panel of each room `fresh` says was
    /// resized: in such a room it appears at a place once it has one, and
    /// a walk out of such a room ends. False when that leaves it gone home.
    pub fn refresh(&mut self, fresh: [bool; Room::ALL.len()]) -> bool {
        let fresh = |room: Room| fresh[room.index()];
        match &mut self.whereabouts {
            Whereabouts::Leaving(exit) => return !fresh(exit.room),
            Whereabouts::Due { exit, .. } => drop(exit.take_if(|e| fresh(e.room))),
            _ => {}
        }
        if fresh(self.room) {
            self.whereabouts =
                match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
                    Whereabouts::Due {
                        exit: Some(exit), ..
                    } => Whereabouts::Due {
                        entrance: Entrance::Appear,
                        not_before: Duration::ZERO,
                        goal: None,
                        exit: Some(exit),
                    },
                    _ => Whereabouts::Appeared(None),
                };
        }
        true
    }
}
