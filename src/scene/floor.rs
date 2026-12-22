//! The office over time: each room's tier and camera, each agent's avatar, and
//! the frame drawn from them.
//!
//! A work room agent takes the first free desk in its own order of desks, a
//! hash of its transcript path and room, so it gets its old desk back when it
//! returns. An Idle room guest takes the first free place.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::avatar::Avatar;
use crate::scene::avatar::draw::{Colours, Gesture, Look, Pose};
use crate::scene::avatar::whereabouts::{Rooms, Seen};
use crate::scene::camera::{Camera, SUB};
use crate::scene::growth::Growth;
use crate::scene::layout::{Fixture, Layout};
use crate::scene::tiers::{CROSSFADE, Crossfade, Tiers};
use crate::scene::walkway::Walkway;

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
    pub look: Look,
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

    /// The agents in the room, and of those the ones with no place to be drawn at.
    pub count: usize,
    pub more: usize,

    /// The agents drawn in the room, which may be walking out of it, nearest last.
    pub agents: Vec<Drawn<'a>>,
}

/// A room's camera for the tier and panel size it was made for, and where its agents walk.
pub struct Shown {
    made_for: (usize, u32, u32),
    pub layout: Layout,
    pub walkway: Walkway,

    /// The camera it is crossfading from, and when it began.
    fade: Option<(Camera, Duration)>,
}

impl Shown {
    fn new(made_for: (usize, u32, u32), camera: Camera, fade: Option<(Camera, Duration)>) -> Shown {
        let layout = Layout::new(camera);
        let walkway = Walkway::new(&layout);
        Shown {
            made_for,
            layout,
            walkway,
            fade,
        }
    }

    fn fade(&self, now: Duration) -> Option<Crossfade> {
        let (old, start) = self.fade?;
        Crossfade::at((old.width, old.height, old.tier), start, now)
    }
}

#[derive(Default)]
pub struct Floor {
    tiers: Tiers,

    /// `None` until the office first shows.
    rooms: Option<Box<Rooms>>,
    avatars: BTreeMap<PathBuf, Avatar>,
}

impl Floor {
    /// Brings every room and agent up to `wanted` at `now`, with each room's
    /// picture `sizes` pixels, and gives the frame. `None` when a panel is too
    /// small to show a desk pair. Agents at their places blink on `beat`.
    pub fn frame<'a>(
        &'a mut self,
        wanted: &[Wanted<'a>],
        sizes: [(u32, u32); Room::ALL.len()],
        beat: u64,
        now: Duration,
    ) -> Option<[RoomFrame<'a>; Room::ALL.len()]> {
        let growths = Room::ALL.map(|room| {
            let (w, h) = sizes[room.index()];
            Growth::new(room, w, h)
        });
        let mut counts = [0; Room::ALL.len()];
        wanted
            .iter()
            .filter(|w| !w.home)
            .for_each(|w| counts[w.room.index()] += 1);
        let avatars = &self.avatars;
        let settled = |room, smaller| {
            let mut here = avatars.values().filter(|b| b.room == room && !b.leaving());
            here.all(|b| b.place().is_none_or(|p| p < smaller))
        };
        let update = self.tiers.update(counts, &growths, settled, now);
        if !sizes.iter().all(|&(w, h)| Camera::fits(w, h)) {
            return None;
        }
        let first = self.rooms.is_none();
        let made_for = Room::ALL.map(|room| {
            let (w, h) = sizes[room.index()];
            (update.tiers[room.index()], w, h)
        });
        self.show(made_for, now);
        self.update(wanted, first, update.compact, now);
        let rooms = self.rooms.as_deref().expect("just shown");
        Some(frames(rooms, &self.avatars, wanted, beat, now))
    }

    /// Whether anything drawn changes with time after `now`.
    pub fn moving(&self, now: Duration) -> bool {
        let mut rooms = self.rooms.iter().flat_map(|rooms| rooms.iter());
        rooms.any(|shown| shown.fade(now).is_some()) || self.avatars.values().any(|b| b.moving(now))
    }

    /// Moves each room to the camera `made_for` gives. A new tier in the same
    /// panel crossfades, and its avatars follow its floor. A resized panel
    /// moves every place, so its agents appear at places again.
    fn show(&mut self, made_for: [(usize, u32, u32); Room::ALL.len()], now: Duration) {
        let camera = |room: Room| {
            let (tier, w, h) = made_for[room.index()];
            Camera::new(room, tier, w, h)
        };
        let mut fresh = [true; Room::ALL.len()];
        let mut retiers = Vec::new();
        let rooms = match self.rooms.take() {
            None => Room::ALL.map(|room| Shown::new(made_for[room.index()], camera(room), None)),
            Some(old) => (*old).map(|shown| {
                let room = shown.layout.camera.room;
                let (i, was) = (room.index(), shown.layout.camera);
                if shown.made_for == made_for[i] {
                    fresh[i] = false;
                    return shown;
                }
                let camera = camera(room);
                if camera == was {
                    fresh[i] = false;
                    let made_for = made_for[i];
                    return Shown { made_for, ..shown };
                }
                fresh[i] = (was.width, was.height) != (camera.width, camera.height);
                if !fresh[i] {
                    retiers.push((room, ((was.left, was.top), (camera.left, camera.top))));
                }
                Shown::new(made_for[i], camera, (!fresh[i]).then_some((was, now)))
            }),
        };
        let rooms = &**self.rooms.insert(Box::new(rooms));
        for (room, shift) in retiers {
            for avatar in self.avatars.values_mut() {
                avatar.retier(room, shift, now, rooms);
            }
        }
        self.avatars.retain(|_, avatar| avatar.refresh(fresh));
        for shown in self.rooms.as_deref_mut().into_iter().flatten() {
            shown.fade.take_if(|(_, start)| now >= *start + CROSSFADE);
        }
    }

    /// Brings every avatar up to `wanted` at `now`: walks and exits end, room
    /// changes start, everyone without a place gets one, and those past a
    /// room's `compact` target move inside it.
    fn update(
        &mut self,
        wanted: &[Wanted],
        first: bool,
        compact: [Option<usize>; Room::ALL.len()],
        now: Duration,
    ) {
        let rooms = self.rooms.as_deref().expect("shown");
        let ids: HashSet<&Path> = wanted.iter().map(|w| w.id).collect();
        let avatars = &mut self.avatars;
        avatars.retain(|id, avatar| ids.contains(id.as_path()) && avatar.step(now, rooms));
        let mut order: Vec<&Wanted> = wanted.iter().collect();
        order.sort_by_key(|w| w.id);
        for want in order {
            let Some(avatar) = avatars.get_mut(want.id) else {
                if !want.home {
                    avatars.insert(want.id.to_path_buf(), Avatar::new(want.room, first, now));
                }
                continue;
            };
            if want.home {
                if !avatar.leaving() && !avatar.go_home(now, rooms) {
                    avatars.remove(want.id);
                }
            } else if avatar.leaving() || avatar.room != want.room {
                avatar.change_room(want.room, now, rooms);
            }
        }
        let mut taken: [HashSet<usize>; Room::ALL.len()] = Default::default();
        for avatar in avatars.values() {
            taken[avatar.room.index()].extend(avatar.place());
        }
        let placeless = avatars
            .iter_mut()
            .filter(|(_, b)| !b.leaving() && b.place().is_none());
        for (id, avatar) in placeless {
            let room = avatar.room;
            let places = rooms[room.index()].layout.places.len();
            if let Some(place) = free_place(id, room, places, &taken[room.index()]) {
                taken[room.index()].insert(place);
                avatar.seat(place, now, rooms);
            }
        }
        for (room, smaller) in Room::ALL.into_iter().zip(compact) {
            let Some(smaller) = smaller else { continue };
            let here = |b: &Avatar| b.room == room && !b.leaving();
            let mut taken: HashSet<usize> = avatars
                .values()
                .filter(|b| here(b))
                .filter_map(Avatar::place)
                .collect();
            let movers = avatars
                .iter_mut()
                .filter(|(_, b)| here(b) && b.place().is_some_and(|p| p >= smaller));
            for (id, avatar) in movers {
                if let Some(place) = free_place(id, room, smaller, &taken) {
                    taken.insert(place);
                    avatar.move_to(place, now, rooms);
                }
            }
        }
    }
}

/// Each room's frame of `wanted`, with each agent drawn as its avatar is seen at `now`.
fn frames<'a>(
    rooms: &'a Rooms,
    avatars: &BTreeMap<PathBuf, Avatar>,
    wanted: &[Wanted<'a>],
    beat: u64,
    now: Duration,
) -> [RoomFrame<'a>; Room::ALL.len()] {
    let mut frames = rooms.each_ref().map(|shown| RoomFrame {
        layout: &shown.layout,
        fade: shown.fade(now),
        count: 0,
        more: 0,
        agents: Vec::new(),
    });
    for want in wanted {
        if !want.home {
            frames[want.room.index()].count += 1;
        }
        let Some(avatar) = avatars.get(want.id) else {
            continue;
        };
        let id = hash(want.id, &[]);
        let look = |pose, facing, frame| Look {
            colours: Colours::of(id, want.robot),
            pose,
            facing,
            frame,
            selected: want.selected,
            act: (pose == Pose::Desk && want.working).then_some(Gesture::Type),
        };
        let (room, look, (x, y)) = match avatar.seen(now, rooms) {
            Some(Seen::Place(place)) => {
                let place = rooms[avatar.room.index()].layout.places[place];
                let pose = match place.fixture {
                    Fixture::DeskPair => Pose::Desk,
                    Fixture::Drinks(_) | Fixture::Prop(_) => Pose::Stand,
                    Fixture::Game(game) => Pose::Play(game),
                    Fixture::CouchSet => Pose::Couch,
                };
                let frame = (beat.wrapping_add(id) % 4) as u8;
                (
                    avatar.room,
                    look(pose, place.facing, frame),
                    (place.x, place.y),
                )
            }
            Some(Seen::Walking {
                room,
                at,
                facing,
                frame,
            }) => (room, look(Pose::Walk, facing, frame), at),
            None if want.home => continue,
            None => {
                frames[want.room.index()].more += 1;
                continue;
            }
        };
        let sub = |v: f32| (v * SUB).round() as i32;
        let (x, y) = (sub(x), sub(y));
        let path = want.id;
        frames[room.index()].agents.push(Drawn {
            path,
            id,
            look,
            x,
            y,
        });
    }
    for frame in &mut frames {
        frame.agents.sort_by_key(|a| (a.y, a.x, a.id));
    }
    frames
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
