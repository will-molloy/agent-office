//! How avatars answer changes: a room change, going home, a place given or
//! moved, and a room's new picture.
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
use crate::scene::avatar::whereabouts::{Entrance, Exit, Rooms, Whereabouts, spot, walk_in};
use crate::scene::route::Point;
use crate::scene::walk::Walk;
use crate::scene::walkway::{gap, side_toward};

impl Avatar {
    /// Sends it to `room`. One drawn in another room walks out of it on the
    /// side facing `room`, keeping on if it was already walking out on that
    /// side, then comes in on the side facing back after the gap. One drawn
    /// in `room` turns round where it is. One not drawn comes in on the side
    /// nearer its place.
    pub fn change_room(&mut self, room: Room, now: Duration, rooms: &Rooms) {
        let at = self.at(now, rooms);
        let exit = match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
            Whereabouts::Due { exit, .. } => exit,
            Whereabouts::Leaving(exit) => Some(exit),
            _ => None,
        };
        self.room = room;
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
                    place: None,
                    exit: Some(exit),
                }
            }
            None => Avatar::new(room, false, now).whereabouts,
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

    /// Gives it `place` in its room, and sends it there unless it appears there.
    pub fn seat(&mut self, place: usize, now: Duration, rooms: &Rooms) {
        let shown = &rooms[self.room.index()];
        self.whereabouts =
            match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
                Whereabouts::Due {
                    entrance,
                    not_before,
                    exit: None,
                    ..
                } if now >= not_before => walk_in(shown, entrance, place, now),
                Whereabouts::Due {
                    entrance,
                    not_before,
                    exit,
                    ..
                } => Whereabouts::Due {
                    entrance,
                    not_before,
                    place: Some(place),
                    exit,
                },
                Whereabouts::Standing(from) => {
                    let route = shown.walkway.route(from, spot(&shown.layout, place));
                    let walk = Walk { route, start: now };
                    Whereabouts::Walking { walk, place }
                }
                Whereabouts::Appeared(_) => Whereabouts::Appeared(Some(place)),
                placed => placed,
            };
    }

    /// Moves it to another `place` in its room: one that appeared at its
    /// place appears at the new one, one due in comes in to it, and one in
    /// the picture turns from where it is.
    pub fn move_to(&mut self, place: usize, now: Duration, rooms: &Rooms) {
        let shown = &rooms[self.room.index()];
        let to = spot(&shown.layout, place);
        let walk = |from| {
            let route = shown.walkway.route(from, to);
            let walk = Walk { route, start: now };
            Whereabouts::Walking { walk, place }
        };
        self.whereabouts =
            match std::mem::replace(&mut self.whereabouts, Whereabouts::Appeared(None)) {
                Whereabouts::Appeared(Some(_)) => Whereabouts::Appeared(Some(place)),
                Whereabouts::Due {
                    entrance,
                    not_before,
                    exit,
                    place: Some(_),
                } => Whereabouts::Due {
                    entrance,
                    not_before,
                    place: Some(place),
                    exit,
                },
                Whereabouts::Placed(old) => walk(spot(&shown.layout, old)),
                Whereabouts::Walking { walk: old, .. } => walk((old.at(now).0, None)),
                placeless => placeless,
            };
    }

    /// Follows `room`'s change of tier in the same panel, whose grid moved
    /// from corner `from` to `to`. One walking out of it walks out of the new
    /// picture from where it is, and comes in to its next room no earlier
    /// than that ends. One standing in it keeps its spot, and one walking in
    /// it walks on from where it is to its place in the new picture.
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
        match &mut self.whereabouts {
            Whereabouts::Standing((at, piece)) => (*at, *piece) = (moved(*at), None),
            Whereabouts::Walking { walk, place } => {
                let from = (moved(walk.at(now).0), None);
                let route = shown.walkway.route(from, spot(&shown.layout, *place));
                *walk = Walk { route, start: now };
            }
            _ => {}
        }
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
                        place: None,
                        exit: Some(exit),
                    },
                    _ => Whereabouts::Appeared(None),
                };
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::domain::room::Department;
    use crate::scene::avatar::draw::Pose;
    use crate::scene::floor::{Floor, Wanted};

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
        let frames = floor.frame(&wanted, [(600, 300); 6], 0, now).expect("fits");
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
