//! How an avatar moves on over time: where it heads for a place, its walk in,
//! and its steps from phase to phase.

use std::time::Duration;

use crate::scene::avatar::Avatar;
use crate::scene::avatar::visit::{GRAB, drink_for, nearest_station};
use crate::scene::avatar::whereabouts::{Entrance, Goal, Rooms, Seat, Spot, Whereabouts};
use crate::scene::floor::Shown;
use crate::scene::layout::Fixture;
use crate::scene::walk::Walk;

impl Avatar {
    /// Where it goes for `seat` in `shown`: a couch guest without a drink
    /// fetches one from the nearest machine first.
    pub(super) fn target(&self, shown: &Shown, seat: Seat) -> Goal {
        let layout = &shown.layout;
        let thirsty =
            layout.places[seat.place].fixture == Fixture::CouchSet && self.drink.is_none();
        let drink = drink_for(self.key);
        let near = self.at_seat(shown, seat).0;
        match nearest_station(layout, drink, near).filter(|_| thirsty) {
            Some(at) => Goal::Station { drink, at, seat },
            None => Goal::Place(seat),
        }
    }

    /// Where a walk to `goal` in `shown` ends.
    pub(super) fn spot(&self, shown: &Shown, goal: Goal) -> Spot {
        match goal {
            Goal::Place(seat) => self.at_seat(shown, seat),
            Goal::Station { at, .. } => (at, None),
            Goal::Prop { visit, .. } => (self.at_stop(shown, visit), None),
        }
    }

    /// The walk in through `entrance` to `goal`, setting off at `start`.
    pub(super) fn walk_in(
        &self,
        shown: &Shown,
        entrance: Entrance,
        goal: Goal,
        start: Duration,
    ) -> Whereabouts {
        let to = self.spot(shown, goal);
        let side = match entrance {
            Entrance::Door(side) => side,
            Entrance::Nearer => shown.walkway.nearer(to.0.0),
            Entrance::Appear => return Whereabouts::Appeared(Some(goal.seat())),
        };
        let route = shown.walkway.walk_in(side, to);
        let walk = Walk { route, start };
        Whereabouts::Walking { walk, goal }
    }

    /// Moves on to `now`: exits end, an avatar due in sets off once it has a
    /// place, walks end where they were going, and a drink once taken is
    /// carried to its place. False once it has walked out of the office.
    pub fn step(&mut self, now: Duration, rooms: &Rooms) -> bool {
        match &mut self.whereabouts {
            Whereabouts::Leaving(exit) => return now < exit.walk.end(),
            Whereabouts::Due { exit, .. } => drop(exit.take_if(|e| now >= e.walk.end())),
            _ => {}
        }

        // The walk from a drinks machine ends on the next step, even when it
        // is already over, so one sent off at once leaves from where it ends.
        let shown = &rooms[self.room.index()];
        while let Some(next) = self.next(now, shown) {
            let grabbed = matches!(self.whereabouts, Whereabouts::Grabbing { .. });
            self.whereabouts = next;
            if grabbed {
                break;
            }
        }
        true
    }

    /// The phase it has moved on to by `now`, if it has: one due in sets
    /// off, a walk ends, or a drink is taken.
    fn next(&mut self, now: Duration, shown: &Shown) -> Option<Whereabouts> {
        Some(match &self.whereabouts {
            &Whereabouts::Due {
                entrance,
                not_before,
                goal: Some(goal),
                exit: None,
            } if now >= not_before => self.walk_in(shown, entrance, goal, not_before),
            &Whereabouts::Due {
                entrance: Entrance::Appear,
                goal,
                exit: None,
                ..
            } => Whereabouts::Appeared(goal.map(Goal::seat)),
            Whereabouts::Walking { walk, goal } if walk.done(now) => match *goal {
                Goal::Place(seat) => Whereabouts::Placed {
                    seat,
                    arrived: walk.end(),
                },
                Goal::Station { drink, seat, .. } => Whereabouts::Grabbing {
                    drink,
                    at: walk.last(),
                    since: walk.end(),
                    seat,
                },
                Goal::Prop { seat, visit } => Whereabouts::Visiting { seat, visit },
            },
            &Whereabouts::Grabbing {
                drink,
                at,
                since,
                seat,
            } if now >= since + GRAB => {
                self.drink = Some(drink);
                let route = shown.walkway.route((at, None), self.at_seat(shown, seat));
                let start = since + GRAB;
                let goal = Goal::Place(seat);
                Whereabouts::Walking {
                    walk: Walk { route, start },
                    goal,
                }
            }
            _ => return None,
        })
    }
}
