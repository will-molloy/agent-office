//! Works out each room's frame: every agent drawn as its avatar is seen,
//! doing at its place what it does on the current beat, with the agent at
//! its fixture's other place when there is one, and what its game tables show.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::acts::{Act, Shown, acting, shown};
use crate::scene::avatar::Avatar;
use crate::scene::avatar::draw::{Colours, Look, Pose};
use crate::scene::avatar::pairing::Seated;
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::avatar::whereabouts::{Rooms, Seen};
use crate::scene::camera::{Camera, SUB};
use crate::scene::floor::Wanted;
use crate::scene::game_table::{GameTable, OnTable, tables};
use crate::scene::glow;
use crate::scene::holiday::Holiday;
use crate::scene::layout::{Facing, Fixture, Layout, Place};
use crate::scene::props::pool::balls::Balls;
use crate::scene::props::pool::game::Turn;
use crate::scene::route::Point;
use crate::scene::settled::{Settled, Spot, index, partner, settled};
use crate::scene::tiers::Crossfade;

/// One agent drawn in a room, with its feet at `(x, y)` in `SUB`ths of a tile.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Drawn<'a> {
    pub path: &'a Path,

    /// A hash of its path, stable across frames.
    pub id: u64,
    pub look: Look,
    pub x: i32,
    pub y: i32,

    /// The balls the pool game it plays leaves on its table.
    pub pool: Option<Balls>,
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

    /// Each of the layout's game tables, with what it shows this frame.
    pub tables: Vec<(GameTable, Option<OnTable>)>,

    /// The beat the room's glows are on, which stays 0 for a room with none.
    pub glow_beat: u8,
}

/// Where the settled avatar `me` at `place`, in `spot`, stands and what it
/// does on the beat `now` falls on, with the agent at the fixture's other
/// place in `others`.
fn act_at(
    place: &Place,
    spot: Spot,
    me: Settled,
    others: &HashMap<Spot, Settled>,
    seated: Option<&Seated>,
    now: Duration,
) -> (Point, Option<Act>, Option<Turn>) {
    let partner = partner(place, spot, me, others).map(|(p, _)| p);
    let first = place.partner.is_none_or(|p| index(spot) < p);
    let at = (place.x, place.y);
    match shown(place.fixture, at, me.stay, first, partner, seated, now) {
        Some(Shown {
            pool: Some(turn),
            act,
            ..
        }) => (turn.at, act, Some(turn)),
        Some(Shown { m, act, pool: None }) => (acting(place, m), act, None),
        None => (at, None, None),
    }
}

fn pose(fixture: Fixture) -> Pose {
    match fixture {
        Fixture::DeskPair => Pose::Desk,
        Fixture::Drinks(_) | Fixture::Prop(_) => Pose::Stand,
        Fixture::Game(game) => Pose::Play(game),
        Fixture::CouchSet => Pose::Couch,
    }
}

/// Each room's frame of `wanted`, with each agent drawn as its avatar is seen
/// at `now`. Gestures step on the beat `now` falls on, and agents doing
/// nothing at their places blink on `beat`.
pub fn of<'a>(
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
        tables: Vec::new(),
        glow_beat: match shown.layout.glows.is_empty() {
            true => 0,
            false => (beat % u64::from(glow::BEATS)) as u8,
        },
    });
    let working: HashMap<&Path, bool> = wanted.iter().map(|w| (w.id, w.working)).collect();
    let settled =
        Room::ALL.map(|room| settled(avatars, &working, &rooms[room.index()].layout, (room, now)));
    for want in wanted {
        if !want.home {
            frames[want.room.index()].count += 1;
        }
        let Some(avatar) = avatars.get(want.id) else {
            continue;
        };
        let id = avatar.key;
        let layout = &rooms[avatar.room.index()].layout;
        let here = &settled[avatar.room.index()];
        let placed = |place: &Place, spot: Spot| {
            let (at, act, turn) = match here.get(&spot) {
                Some(&me) => act_at(place, spot, me, here, avatar.seated.as_ref(), now),
                None => ((place.x, place.y), None, None),
            };
            let start = act.and_then(|a| a.phase).map_or(id, u64::from);
            let beat = if act.is_some() { beat_of(now) } else { beat };
            let frame = (beat.wrapping_add(start) % 4) as u8;

            // A pool player walking about its table steps through the walk cycle.
            let (pose, facing, frame) = match turn {
                Some(Turn {
                    stride: Some(stride),
                    facing,
                    ..
                }) => (Pose::Walk, facing, stride),
                Some(Turn { facing, .. }) => (pose(place.fixture), facing, frame),
                None => (pose(place.fixture), place.facing, frame),
            };
            (
                avatar.room,
                pose,
                facing,
                frame,
                act,
                at,
                turn.and_then(|t| t.balls),
            )
        };
        let (room, pose, facing, frame, act, (x, y), pool) = match avatar.seen(now, rooms) {
            Some(Seen::At { seat, .. }) => {
                placed(&layout.places[seat.place], Spot::Place(seat.place))
            }
            Some(Seen::Visiting(visit)) => {
                placed(&layout.props[visit.stop], Spot::Stop(visit.stop))
            }
            Some(Seen::Grabbing { at, since }) => {
                let frame = (now.saturating_sub(since).as_millis() / 300 % 4) as u8;
                (avatar.room, Pose::Grab, Facing::Up, frame, None, at, None)
            }
            Some(Seen::Walking {
                room,
                at,
                facing,
                frame,
            }) => (room, Pose::Walk, facing, frame, None, at, None),
            None if want.home => continue,
            None => {
                frames[want.room.index()].more += 1;
                continue;
            }
        };
        let look = Look {
            colours: Colours::of(id, want.robot),
            pose,
            facing,
            frame,
            selected: want.selected,
            drink: avatar.drink,
            act,
            headwear: layout.camera.holiday.and_then(Holiday::headwear),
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
            pool,
        });
    }
    for frame in &mut frames {
        frame.agents.sort_by_key(|a| (a.y, a.x, a.id));
        frame.tables = tables(frame.layout)
            .into_iter()
            .map(|t| (t, t.shows(&frame.agents)))
            .collect();
    }
    frames
}

#[cfg(test)]
mod tests {
    use crate::domain::room::Department;
    use crate::scene::floor::Floor;
    use crate::scene::view::View;

    use super::*;

    #[test]
    fn an_acting_agent_steps_through_its_gesture_on_the_clock_with_the_blink_beat_held() {
        let mut floor = Floor::default();
        let id = PathBuf::from("/t/0.jsonl");
        let room = Room::Department(Department::Dev);
        let wanted = [Wanted {
            id: &id,
            room,
            home: false,
            working: true,
            robot: false,
            selected: false,
        }];
        let frames: Vec<u8> = (0..4)
            .map(|i| {
                let now = Duration::from_millis(500 * i);
                let rooms = floor
                    .frame(&wanted, [(600, 300); 6], View::FIT, 0, now)
                    .expect("fits");
                rooms[room.index()].agents[0].look.frame
            })
            .collect();

        let first = frames[0];
        assert_eq!(frames, [0, 1, 2, 3].map(|i| (first + i) % 4));
    }
}
