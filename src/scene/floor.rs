//! The office over time: each room's tier and camera, and each agent's place,
//! and the frame drawn from them.
//!
//! Agents appear at their places at once, and a room change is a teleport.
//! A work room agent takes the first free desk in its own order of desks, a
//! hash of its transcript path and room, so it gets its old desk back when it
//! returns. An Idle room guest takes the first free place.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::agent::{Figure, Gesture, Look, Pose};
use crate::scene::camera::{Camera, SUB};
use crate::scene::growth::Growth;
use crate::scene::layout::{Fixture, Layout};
use crate::scene::tiers::{CROSSFADE, Crossfade, Tiers};

/// One agent the office shows, or has sent home.
pub struct Wanted<'a> {
    pub id: &'a Path,
    pub room: Room,
    pub home: bool,

    /// Working rather than idle, so it types at its desk.
    pub working: bool,
    pub robot: bool,
    pub selected: bool,
}

/// One agent drawn in a room, with its feet at `(x, y)` in `SUB`ths of a tile.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Drawn<'a> {
    pub path: &'a Path,

    /// A hash of its path, stable across frames.
    pub id: u64,
    pub figure: Figure,
    pub x: i32,
    pub y: i32,
}

impl Drawn<'_> {
    /// The pixel its feet stand on.
    pub fn feet(&self, camera: &Camera) -> (i64, i64) {
        camera.pixel(self.x as f32 / SUB, self.y as f32 / SUB)
    }
}

/// One room's frame.
pub struct RoomFrame<'a> {
    pub layout: &'a Layout,
    pub fade: Option<Crossfade>,

    /// The agents in the room, and of those the ones with no place left.
    pub count: usize,
    pub more: usize,

    /// Nearest last.
    pub agents: Vec<Drawn<'a>>,
}

/// A room's camera for the tier and panel size it was made for.
struct Shown {
    made_for: (usize, u32, u32),
    layout: Layout,

    /// The camera it is crossfading from, and when it began.
    fade: Option<(Camera, Duration)>,
}

impl Shown {
    fn fade(&self, now: Duration) -> Option<Crossfade> {
        let (old, start) = self.fade?;
        Crossfade::at((old.width, old.height, old.tier), start, now)
    }
}

#[derive(Default)]
pub struct Floor {
    tiers: Tiers,
    rooms: [Option<Shown>; Room::ALL.len()],

    /// Each agent's room and place in it, in path order.
    seats: BTreeMap<PathBuf, (Room, Option<usize>)>,
}

impl Floor {
    /// Brings every room and agent up to `wanted` at `now`, with each room's
    /// picture `sizes` pixels, and gives the frame. `None` when a panel is too
    /// small to show a desk pair. Agents blink on `beat`.
    pub fn frame<'a>(
        &'a mut self,
        wanted: &[Wanted<'a>],
        sizes: [(u32, u32); Room::ALL.len()],
        beat: u64,
        now: Duration,
    ) -> Option<[RoomFrame<'a>; Room::ALL.len()]> {
        let size = |room: Room| sizes[room.index()];
        let growths = Room::ALL.map(|room| Growth::new(room, size(room).0, size(room).1));
        let mut counts = [0; Room::ALL.len()];
        wanted
            .iter()
            .filter(|w| !w.home)
            .for_each(|w| counts[w.room.index()] += 1);
        let seats = &self.seats;
        let settled = |room, smaller| {
            let mut here = seats.values().filter(|(r, _)| *r == room);
            here.all(|(_, place)| place.is_none_or(|p| p < smaller))
        };
        let update = self.tiers.update(counts, &growths, settled, now);
        if !sizes.iter().all(|&(w, h)| Camera::fits(w, h)) {
            return None;
        }
        for room in Room::ALL {
            let (w, h) = size(room);
            self.show(room, (update.tiers[room.index()], w, h), now);
        }
        self.seat(wanted, update.compact);
        Some(Room::ALL.map(|room| self.room_frame(room, wanted, beat, now)))
    }

    /// Whether a room is crossfading at `now`.
    pub fn fading(&self, now: Duration) -> bool {
        self.rooms.iter().flatten().any(|s| s.fade(now).is_some())
    }

    /// Moves `room` to the camera `made_for` gives. A new tier in the same panel
    /// crossfades and keeps everyone's place. A resized panel moves every
    /// place, so its agents are seated again.
    fn show(&mut self, room: Room, (tier, w, h): (usize, u32, u32), now: Duration) {
        let shown = &mut self.rooms[room.index()];
        if shown.as_ref().is_none_or(|s| s.made_for != (tier, w, h)) {
            let camera = Camera::new(room, tier, w, h);
            let old = shown.take();
            let fade = match &old {
                Some(old) if old.layout.camera == camera => old.fade,
                Some(old) if (old.layout.camera.width, old.layout.camera.height) == (w, h) => {
                    Some((old.layout.camera, now))
                }
                _ => {
                    self.seats
                        .values_mut()
                        .filter(|(r, _)| *r == room)
                        .for_each(|seat| seat.1 = None);
                    None
                }
            };
            let layout = match old {
                Some(old) if old.layout.camera == camera => old.layout,
                _ => Layout::new(camera),
            };
            *shown = Some(Shown {
                made_for: (tier, w, h),
                layout,
                fade,
            });
        }
        let shown = shown.as_mut().expect("just shown");
        shown.fade.take_if(|(_, start)| now >= *start + CROSSFADE);
    }

    /// Takes in new agents, drops those gone or home, teleports those that
    /// changed room, then seats everyone without a place and moves those past
    /// a room's `compact` target inside it.
    fn seat(&mut self, wanted: &[Wanted], compact: [Option<usize>; Room::ALL.len()]) {
        let here: HashSet<&Path> = wanted.iter().filter(|w| !w.home).map(|w| w.id).collect();
        self.seats.retain(|id, _| here.contains(id.as_path()));
        for want in wanted.iter().filter(|w| !w.home) {
            let seat = self
                .seats
                .entry(want.id.to_path_buf())
                .or_insert((want.room, None));
            if seat.0 != want.room {
                *seat = (want.room, None);
            }
        }
        let mut taken: [HashSet<usize>; Room::ALL.len()] = Default::default();
        for (room, place) in self.seats.values() {
            taken[room.index()].extend(place);
        }
        for (id, (room, place)) in self.seats.iter_mut().filter(|(_, s)| s.1.is_none()) {
            let places = self.rooms[room.index()]
                .as_ref()
                .map_or(0, |s| s.layout.places.len());
            *place = free_place(id, *room, places, &taken[room.index()]);
            taken[room.index()].extend(*place);
        }
        for (room, smaller) in Room::ALL.into_iter().zip(compact) {
            let Some(smaller) = smaller else { continue };
            let movers = self
                .seats
                .iter_mut()
                .filter(|(_, (r, p))| *r == room && p.is_some_and(|p| p >= smaller));
            for (id, (_, place)) in movers {
                if let Some(free) = free_place(id, room, smaller, &taken[room.index()]) {
                    taken[room.index()].insert(free);
                    *place = Some(free);
                }
            }
        }
    }

    fn room_frame<'a>(
        &'a self,
        room: Room,
        wanted: &[Wanted<'a>],
        beat: u64,
        now: Duration,
    ) -> RoomFrame<'a> {
        let shown = self.rooms[room.index()]
            .as_ref()
            .expect("every room is shown");
        let layout = &shown.layout;
        let (mut count, mut more, mut agents) = (0, 0, Vec::new());
        for want in wanted.iter().filter(|w| !w.home && w.room == room) {
            count += 1;
            let Some(place) = self.seats[want.id].1 else {
                more += 1;
                continue;
            };
            let place = layout.places[place];
            let id = hash(want.id, &[]);
            let pose = match place.fixture {
                Fixture::DeskPair => Pose::Desk,
                Fixture::Drinks => Pose::Stand,
                Fixture::Game(game) => Pose::Play(game),
                Fixture::CouchSet => Pose::Couch,
            };
            let desk = pose == Pose::Desk;
            let figure = Figure {
                look: Look::of(id, want.robot),
                pose,
                facing: place.facing,
                frame: (beat.wrapping_add(id) % 4) as u8,
                selected: want.selected,
                act: (desk && want.working).then_some(Gesture::Type),
            };
            let sub = |v: f32| (v * SUB).round() as i32;
            let (x, y) = (sub(place.x), sub(place.y));
            agents.push(Drawn {
                path: want.id,
                id,
                figure,
                x,
                y,
            });
        }
        agents.sort_by_key(|a| (a.y, a.x, a.id));
        let fade = shown.fade(now);
        RoomFrame {
            layout,
            fade,
            count,
            more,
            agents,
        }
    }
}

/// The first free place among the first `places` in `room`: in a work room
/// the first in the agent's own order of desks, and in the Idle room the first.
fn free_place(id: &Path, room: Room, places: usize, taken: &HashSet<usize>) -> Option<usize> {
    let mut order: Vec<usize> = (0..places).collect();
    if let Room::Department(_) = room {
        order.sort_by_key(|&i| hash(id, &[room.index() as u64, i as u64]));
    }
    order.into_iter().find(|i| !taken.contains(i))
}

/// An FNV-1a hash of a transcript path, then of `more`.
pub fn hash(id: &Path, more: &[u64]) -> u64 {
    let step = |h: u64, b: u64| (h ^ b).wrapping_mul(0x0100_0000_01b3);
    let path = id.to_string_lossy();
    let bytes = path.bytes().map(u64::from);
    bytes
        .chain(more.iter().copied())
        .fold(0xcbf2_9ce4_8422_2325, step)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;

    const DEV: Room = Room::Department(Department::Dev);

    /// Each agent's room and place after a frame of `wanted` at `secs`, and
    /// whether a room is crossfading.
    fn step(floor: &mut Floor, wanted: &[(&str, Room)], secs: f32) -> (Vec<(Room, usize)>, bool) {
        let now = Duration::from_secs_f32(secs);
        let wanted: Vec<Wanted> = wanted
            .iter()
            .map(|&(id, room)| Wanted {
                id: Path::new(id),
                room,
                home: false,
                working: true,
                robot: false,
                selected: false,
            })
            .collect();
        floor.frame(&wanted, [(600, 300); 6], 0, now).expect("fits");
        let seats = wanted.iter().map(|w| floor.seats[w.id]);
        let seats = seats
            .map(|(room, place)| (room, place.expect("seated")))
            .collect();
        (seats, floor.fading(now))
    }

    #[test]
    fn agents_keep_their_desks_teleport_between_rooms_and_a_new_tier_crossfades() {
        let mut floor = Floor::default();
        let (a, b, c) = ("/t/a.jsonl", "/t/b.jsonl", "/t/c.jsonl");
        let test = Room::Department(Department::Test);

        let two = step(&mut floor, &[(a, DEV), (b, DEV)], 0.0);
        let moved = step(&mut floor, &[(a, DEV), (b, test)], 1.0);
        let three = step(&mut floor, &[(a, DEV), (b, DEV), (c, DEV)], 2.0);
        let settled = step(&mut floor, &[(a, DEV), (b, DEV), (c, DEV)], 2.5);

        assert_eq!(two, (vec![(DEV, 0), (DEV, 1)], false));
        assert_eq!(moved, (vec![(DEV, 0), (test, 0)], false));
        assert_eq!(three, (vec![(DEV, 0), (DEV, 3), (DEV, 2)], true));
        assert_eq!(settled, (vec![(DEV, 0), (DEV, 3), (DEV, 2)], false));
    }
}
