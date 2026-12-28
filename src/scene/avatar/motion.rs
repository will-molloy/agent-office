//! How avatars answer changes: a room change, going home, and a place given
//! or moved.
//!
//! An agent changing rooms walks out of its room's front edge on the side
//! facing the new room's panel, and on off the bottom of the panel, whose
//! edge hides it. After a gap that grows with the distance between the
//! panels, it walks in from below the new room's front edge on the side
//! facing back, to its place. An agent changing its mind mid-walk turns
//! round from where it is. A new agent walks in on the side nearer its
//! place, and one going home walks out on the side nearer it. Agents there
//! when the office first shows, and everyone in a room whose panel is
//! resized, appear at their places.

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::avatar::Avatar;
use crate::scene::avatar::visit::drink_for;
use crate::scene::avatar::whereabouts::{Entrance, Exit, Goal, Rooms, Seat, Whereabouts};
use crate::scene::layout::Fixture;
use crate::scene::walk::Walk;
use crate::scene::walkway::{gap, side_toward};

/// `goal` for its avatar's new `place`, taken at `now`. A visit keeps when
/// it began, and a drink is still fetched from the same machine.
fn moved(goal: Goal, place: usize, now: Duration) -> Goal {
    let seat = Seat { place, since: now };
    match goal {
        Goal::Place(_) => Goal::Place(seat),
        Goal::Station { drink, at, .. } => Goal::Station { drink, at, seat },
        Goal::Prop { seat: old, visit } => Goal::Prop {
            seat: Seat { place, ..old },
            visit,
        },
    }
}

impl Avatar {
    /// Sends it to `room`, dropping its drink. One drawn in another room
    /// walks out of it on the side facing `room`, keeping on if it was
    /// already walking out on that side, then comes in on the side facing
    /// back after the gap. One drawn in `room` turns round where it is. One
    /// not drawn comes in on the side nearer its place.
    pub fn change_room(&mut self, room: Room, now: Duration, rooms: &Rooms) {
        let at = self.at(now, rooms);
        let exit = match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
            Whereabouts::Due { exit, .. } => exit,
            Whereabouts::Leaving(exit) => Some(exit),
            _ => None,
        };
        self.room = room;
        self.drink = None;
        self.whereabouts = match at {
            Some((from, at)) if from == room => Whereabouts::Standing(at),
            Some((from, at)) => {
                let side = side_toward(from, room);
                let exit = match exit {
                    Some(exit) if exit.side == side => exit,
                    _ => Exit::new(rooms, from, at, side, now),
                };
                let back = side_toward(room, from);
                let enters = (room, rooms[room.index()].walkway.offstage(back));
                let cameras = rooms.each_ref().map(|r| r.layout.camera);
                let between = gap(&cameras, (exit.room, exit.walk.last()), enters);
                Whereabouts::Due {
                    entrance: Entrance::Door(back),
                    not_before: exit.walk.end() + between,
                    goal: None,
                    exit: Some(exit),
                }
            }
            None => Avatar::new(self.key, room, false, now).whereabouts,
        };
    }

    /// Sends it home: it walks out of its room on the side nearer it, unless
    /// it is already walking out of one. False when it is in no picture, so
    /// it leaves at once.
    pub fn go_home(&mut self, now: Duration, rooms: &Rooms) -> bool {
        let at = self.at(now, rooms);
        let exit = match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
            Whereabouts::Due {
                exit: Some(exit), ..
            } => Some(exit),
            _ => at.map(|(room, at)| {
                let side = rooms[room.index()].walkway.nearer(at.0.0);
                Exit::new(rooms, room, at, side, now)
            }),
        };
        exit.map(|exit| self.whereabouts = Whereabouts::Leaving(exit))
            .is_some()
    }

    /// Gives it `place` in its room at `now`, and sends it there unless it
    /// appears there. At a drinks machine it takes the machine's drink, and
    /// a couch guest without one that appears there has one at once.
    pub fn take(&mut self, place: usize, now: Duration, rooms: &Rooms) {
        let shown = &rooms[self.room.index()];
        let seat = Seat { place, since: now };
        let fixture = shown.layout.places[place].fixture;
        if let Fixture::Drinks(drink) = fixture {
            self.drink = Some(drink);
        }
        let appears = match self.whereabouts {
            Whereabouts::Appeared(_) => true,
            Whereabouts::Due { entrance, .. } => entrance == Entrance::Appear,
            _ => false,
        };
        if appears && fixture == Fixture::CouchSet && self.drink.is_none() {
            self.drink = Some(drink_for(self.key));
        }
        let goal = self.target(shown, seat);
        self.whereabouts =
            match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
                Whereabouts::Due {
                    entrance,
                    not_before,
                    exit: None,
                    ..
                } if now >= not_before => self.walk_in(shown, entrance, goal, now),
                Whereabouts::Due {
                    entrance,
                    not_before,
                    exit,
                    ..
                } => Whereabouts::Due {
                    entrance,
                    not_before,
                    goal: Some(goal),
                    exit,
                },
                Whereabouts::Standing(from) => {
                    let route = shown.walkway.route(from, self.spot(shown, goal));
                    let walk = Walk { route, start: now };
                    Whereabouts::Walking { walk, goal }
                }
                Whereabouts::Appeared(_) => Whereabouts::Appeared(Some(seat)),
                placed => placed,
            };
    }

    /// Moves it to another `place` in its room. One that appeared at its
    /// place appears at the new one, one due in comes in to it, and one
    /// walking to its place or sitting there turns from where it is. One
    /// fetching a drink or visiting a prop goes on, and comes to the new
    /// place after.
    pub fn move_to(&mut self, place: usize, now: Duration, rooms: &Rooms) {
        let shown = &rooms[self.room.index()];
        let seat = Seat { place, since: now };
        let turn = |avatar: &Avatar, from| {
            let route = shown.walkway.route(from, avatar.at_seat(shown, seat));
            let walk = Walk { route, start: now };
            let goal = Goal::Place(seat);
            Whereabouts::Walking { walk, goal }
        };
        self.whereabouts =
            match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
                Whereabouts::Appeared(Some(_)) => Whereabouts::Appeared(Some(seat)),
                Whereabouts::Due {
                    entrance,
                    not_before,
                    exit,
                    goal: Some(goal),
                } => Whereabouts::Due {
                    entrance,
                    not_before,
                    goal: Some(moved(goal, place, now)),
                    exit,
                },
                Whereabouts::Placed { seat: old, .. } => turn(self, self.at_seat(shown, old)),
                Whereabouts::Walking {
                    walk,
                    goal: Goal::Place(_),
                } => turn(self, (walk.at(now).0, None)),
                Whereabouts::Walking { walk, goal } => Whereabouts::Walking {
                    walk,
                    goal: moved(goal, place, now),
                },
                Whereabouts::Grabbing {
                    drink, at, since, ..
                } => Whereabouts::Grabbing {
                    drink,
                    at,
                    since,
                    seat,
                },
                Whereabouts::Visiting { seat: old, visit } => Whereabouts::Visiting {
                    seat: Seat { place, ..old },
                    visit,
                },
                placeless => placeless,
            };
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::domain::room::Department;
    use crate::scene::avatar::draw::Pose;
    use crate::scene::floor::{Floor, Wanted};
    use crate::scene::view::View;

    use super::*;

    const DEV: Room = Room::Department(Department::Dev);
    const TEST: Room = Room::Department(Department::Test);

    /// Where each of `wanted` is drawn after a frame at `secs`, and whether
    /// the office is still moving.
    fn frame(floor: &mut Floor, wanted: &[(PathBuf, Room)], secs: f32) -> Seen {
        let now = Duration::from_secs_f32(secs);
        let wanted: Vec<Wanted> = wanted
            .iter()
            .map(|(id, room)| Wanted {
                id,
                room: *room,
                home: false,
                working: true,
                robot: false,
                selected: false,
            })
            .collect();
        let frames = floor
            .frame(&wanted, [(600, 300); 6], Some(View::FIT), 0, now)
            .expect("fits");
        let drawn = wanted.iter().map(|w| {
            let mut rooms = Room::ALL.into_iter().zip(&frames);
            rooms.find_map(|(room, f)| {
                let agent = f.agents.iter().find(|a| a.path == w.id)?;
                Some((room, agent.look.pose))
            })
        });
        (drawn.collect(), floor.moving(now))
    }

    type Seen = (Vec<Option<(Room, Pose)>>, bool);

    #[test]
    fn a_room_change_walks_out_then_in() {
        let mut floor = Floor::default();
        let id = |i| PathBuf::from(format!("/t/{i}.jsonl"));
        let mut wanted = vec![(id(0), DEV), (id(1), DEV)];

        let first = frame(&mut floor, &wanted, 0.0);
        wanted[1].1 = TEST;
        let out = frame(&mut floor, &wanted, 1.0);
        let gone = frame(&mut floor, &wanted, 6.0);
        let back = frame(&mut floor, &wanted, 10.0);

        let desk = |room| Some((room, Pose::Desk));
        let walk = |room| Some((room, Pose::Walk));
        assert_eq!(first, (vec![desk(DEV), desk(DEV)], false));
        assert_eq!(out, (vec![desk(DEV), walk(DEV)], true));
        assert_eq!(gone, (vec![desk(DEV), walk(TEST)], true));
        assert_eq!(back, (vec![desk(DEV), desk(TEST)], false));
    }
}
