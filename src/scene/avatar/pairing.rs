//! What each avatar at a game table follows, kept from frame to frame so a
//! game begins and ends cleanly as players join and leave.
//!
//! A table's record holds the stay it is for, who the avatar plays with, and
//! its course of games. A record changes only when the avatar's partner
//! changes, and every game is a function of the record and the clock.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::acts::Stay;
use crate::scene::avatar::Avatar;
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::avatar::whereabouts::Rooms;
use crate::scene::floor::Wanted;
use crate::scene::layout::{Fixture, Game, Place};
use crate::scene::props::pool::game::{Game as PoolGame, Player};
use crate::scene::props::pool::handover as pool;
use crate::scene::props::pool::positions::Stand;
use crate::scene::props::table_tennis::game::{End, Game as TableTennisGame};
use crate::scene::props::table_tennis::handover as table_tennis;
use crate::scene::route::Point;
use crate::scene::settled::{Settled, Spot, partner, settled};

/// An avatar's record at a game table.
#[derive(Clone, Debug, PartialEq)]
pub struct Table<C> {
    /// The stay it is for.
    pub stay: Stay,

    /// What the avatar shares with the agent it plays with, when it has one.
    pub with: Option<u64>,
    pub course: C,
}

/// An avatar's record, by the game it plays.
#[derive(Clone, Debug, PartialEq)]
pub enum Seated {
    Pool(Table<pool::Course>),
    TableTennis(Table<table_tennis::Course>),
}

impl Seated {
    /// Where the avatar at `place` stands at `now`, when its game says.
    pub fn feet(&self, place: &Place, first: bool, now: Duration) -> Option<Point> {
        let Seated::Pool(table) = self else {
            return None;
        };
        let centre = pool_centre((place.x, place.y), first);
        Some(pool::play(&table.course, player(first), centre, now).at)
    }
}

/// The middle of the pool table whose player at the first or second place
/// arrives at `at`.
pub fn pool_centre(at: Point, first: bool) -> Point {
    let (x, y) = Stand::Shooting(player(first).place()).offset();
    (at.0 - x, at.1 - y)
}

fn player(first: bool) -> Player {
    match first {
        true => Player::First,
        false => Player::Second,
    }
}

fn end(first: bool) -> End {
    match first {
        true => End::First,
        false => End::Second,
    }
}

/// A game's course, as a table keeps it.
trait Followed: Copy + Sized {
    /// The course of a player at its place, alone, for `stay`.
    fn alone(stay: Stay, first: bool) -> Self;

    /// Whether the player is finishing an earlier game on `beat`.
    fn finishing(&self, beat: u64) -> bool;

    /// The course after the partner leaves on `beat`.
    fn part(self, first: bool, beat: u64) -> Self;

    /// The courses of the older and newer player after they meet on `beat`.
    fn join(older: (Self, bool), newer: (Self, bool), shared: u64, beat: u64) -> [Self; 2];

    fn seen(seated: &Seated) -> Option<&Table<Self>>;
    fn seat(table: Table<Self>) -> Seated;
}

impl Followed for pool::Course {
    fn alone(stay: Stay, first: bool) -> Self {
        pool::Course::new(PoolGame::practising(stay.seed, stay.arrived, player(first)))
    }

    fn finishing(&self, beat: u64) -> bool {
        self.leading(beat)
    }

    fn part(self, first: bool, beat: u64) -> Self {
        pool::part(self, player(first), beat)
    }

    fn join(older: (Self, bool), newer: (Self, bool), shared: u64, beat: u64) -> [Self; 2] {
        let players = |(course, first): (Self, bool)| (course, player(first));
        pool::join(players(older), players(newer), shared, beat)
    }

    fn seen(seated: &Seated) -> Option<&Table<Self>> {
        match seated {
            Seated::Pool(table) => Some(table),
            Seated::TableTennis(_) => None,
        }
    }

    fn seat(table: Table<Self>) -> Seated {
        Seated::Pool(table)
    }
}

impl Followed for table_tennis::Course {
    fn alone(_: Stay, _: bool) -> Self {
        table_tennis::Course::new(TableTennisGame::Alone)
    }

    fn finishing(&self, beat: u64) -> bool {
        self.leading(beat)
    }

    fn part(self, first: bool, beat: u64) -> Self {
        table_tennis::part(self, end(first), beat)
    }

    fn join(_: (Self, bool), _: (Self, bool), shared: u64, beat: u64) -> [Self; 2] {
        [table_tennis::join(shared, beat); 2]
    }

    fn seen(seated: &Seated) -> Option<&Table<Self>> {
        match seated {
            Seated::TableTennis(table) => Some(table),
            Seated::Pool(_) => None,
        }
    }

    fn seat(table: Table<Self>) -> Seated {
        Seated::TableTennis(table)
    }
}

/// An avatar's table for `stay`, from its record when that is for the stay.
fn recorded<C: Followed>(avatar: Option<&Avatar>, stay: Stay, first: bool) -> Table<C> {
    let record = avatar.and_then(|a| a.seated.as_ref()).and_then(C::seen);
    match record {
        Some(table) if table.stay == stay => table.clone(),
        _ => Table {
            stay,
            with: None,
            course: C::alone(stay, first),
        },
    }
}

/// One side of a pair at a table.
struct Side<C> {
    table: Table<C>,
    first: bool,
}

/// Both sides brought up to `beat`: a side whose partner changed finishes
/// its game with the old one, and two sides free of old games begin a game.
fn advance<C: Followed>(
    sides: (Side<C>, Option<Side<C>>),
    shared: Option<u64>,
    beat: u64,
) -> (Table<C>, Option<Table<C>>) {
    let (mine, theirs) = sides;
    let agreed = shared.is_some()
        && mine.table.with == shared
        && theirs.as_ref().is_none_or(|t| t.table.with == shared);
    let parted = |side: Side<C>| match (agreed, side.table.with) {
        (false, Some(_)) => Side {
            table: Table {
                with: None,
                course: side.table.course.part(side.first, beat),
                ..side.table
            },
            ..side
        },
        _ => side,
    };
    let (mine, theirs) = (parted(mine), theirs.map(parted));
    let Some(theirs) = theirs else {
        return (mine.table, None);
    };
    let free = |s: &Side<C>| s.table.with.is_none() && !s.table.course.finishing(beat);
    let Some(shared) = shared.filter(|_| free(&mine) && free(&theirs)) else {
        return (mine.table, Some(theirs.table));
    };
    let rank = |s: &Side<C>| (s.table.stay.arrived, s.table.stay.seed);
    let mine_older = rank(&mine) <= rank(&theirs);
    let (older, newer) = match mine_older {
        true => (&mine, &theirs),
        false => (&theirs, &mine),
    };
    let joined = C::join(
        (older.table.course, older.first),
        (newer.table.course, newer.first),
        shared,
        beat,
    );
    let [mine_course, their_course] = match mine_older {
        true => joined,
        false => [joined[1], joined[0]],
    };
    let with = Some(shared);
    let mine = Table {
        with,
        course: mine_course,
        ..mine.table
    };
    let theirs = Table {
        with,
        course: their_course,
        ..theirs.table
    };
    (mine, Some(theirs))
}

/// Brings every avatar's record at a game table up to `now`: a new pair
/// begins a game, and a player whose partner left finishes its game.
pub fn track(
    avatars: &mut BTreeMap<PathBuf, Avatar>,
    rooms: &Rooms,
    wanted: &[Wanted],
    now: Duration,
) {
    let working: HashMap<&Path, bool> = wanted.iter().map(|w| (w.id, w.working)).collect();
    let mut changes: Vec<(PathBuf, Seated)> = Vec::new();
    for room in Room::ALL {
        let layout = &rooms[room.index()].layout;
        let here = settled(avatars, &working, layout, (room, now));
        for (&spot, &me) in &here {
            let Spot::Place(i) = spot else { continue };
            let place = &layout.places[i];
            let Fixture::Game(game) = place.fixture else {
                continue;
            };
            let other = partner(place, spot, me, &here);
            let first = place.partner.is_none_or(|q| i < q);
            if other.is_some() && !first {
                continue;
            }
            let theirs = other.map(|(p, o)| (p.shared, o));
            let found = match game {
                Game::Pool => advance_at::<pool::Course>(avatars, me, first, theirs, now),
                Game::TableTennis => {
                    advance_at::<table_tennis::Course>(avatars, me, first, theirs, now)
                }
            };
            changes.extend(found);
        }
    }
    for (path, seated) in changes {
        if let Some(avatar) = avatars.get_mut(&path) {
            avatar.seated = Some(seated);
        }
    }
}

/// The records `me` and its partner `theirs`, with what they share, have
/// at `now`, when they differ from what the avatars hold. `first` says
/// whether `me` is at the lower-numbered place.
fn advance_at<C: Followed>(
    avatars: &BTreeMap<PathBuf, Avatar>,
    me: Settled,
    first: bool,
    theirs: Option<(u64, Settled)>,
    now: Duration,
) -> Vec<(PathBuf, Seated)> {
    let side = |s: Settled, first| Side {
        table: recorded::<C>(avatars.get(s.path), s.stay, first),
        first,
    };
    let sides = (side(me, first), theirs.map(|(_, o)| side(o, !first)));
    let shared = theirs.map(|(shared, _)| shared);
    let (mine, others) = advance(sides, shared, beat_of(now));
    let mut changed = Vec::new();
    let mut keep = |s: Settled, table: Table<C>| {
        let seated = C::seat(table);
        let held = avatars.get(s.path).and_then(|a| a.seated.as_ref());
        if held != Some(&seated) {
            changed.push((s.path.to_path_buf(), seated));
        }
    };
    keep(me, mine);
    if let (Some((_, o)), Some(table)) = (theirs, others) {
        keep(o, table);
    }
    changed
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::scene::floor::Floor;
    use crate::scene::view::View;

    use super::*;

    /// Who is at the office at one moment.
    struct Cast {
        from_secs: u64,
        present: &'static [&'static str],
        home: &'static [&'static str],
    }

    /// Every agent's feet, in tiles, on each 66 ms frame of the idle room.
    fn feet(casts: &[Cast], until_secs: u64) -> Vec<BTreeMap<String, Point>> {
        let mut floor = Floor::default();
        let mut frames = Vec::new();
        for ms in (0..until_secs * 1000).step_by(66) {
            let secs = ms / 1000;
            let cast = casts.iter().rfind(|c| c.from_secs <= secs).expect("a cast");
            let ids: Vec<PathBuf> = cast.present.iter().map(PathBuf::from).collect();
            let wanted: Vec<Wanted> = ids
                .iter()
                .map(|id| Wanted {
                    id,
                    room: Room::Idle,
                    home: cast.home.iter().any(|h| id.as_path() == Path::new(h)),
                    working: false,
                    robot: false,
                    selected: false,
                })
                .collect();
            let now = Duration::from_millis(ms);
            let rooms = floor
                .frame(&wanted, [(1600, 800); 6], Some(View::FIT), 0, now)
                .expect("fits");
            let idle = &rooms[Room::Idle.index()];
            let at = |a: &crate::scene::room_frame::Drawn| {
                let scale = crate::scene::camera::SUB;
                (a.x as f32 / scale, a.y as f32 / scale)
            };
            let seen = idle.agents.iter();
            frames.push(
                seen.map(|a| (a.path.to_string_lossy().into_owned(), at(a)))
                    .collect(),
            );
        }
        frames
    }

    fn longest_step(frames: &[BTreeMap<String, Point>]) -> (f32, String, usize) {
        let mut worst = (0.0, String::new(), 0);
        for (i, w) in frames.windows(2).enumerate() {
            for (id, &(x, y)) in &w[1] {
                let Some(&(px, py)) = w[0].get(id) else {
                    continue;
                };
                let step = (x - px).hypot(y - py);
                if step > worst.0 {
                    worst = (step, id.clone(), i + 1);
                }
            }
        }
        worst
    }

    #[test]
    fn nobody_jumps_as_players_join_and_leave_the_games() {
        const START: [&str; 8] = ["a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7"];
        const THEN: [&str; 9] = ["a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8"];
        const LATER: [&str; 10] = ["a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"];
        let casts = [
            Cast {
                from_secs: 0,
                present: &START,
                home: &[],
            },
            Cast {
                from_secs: 20,
                present: &START,
                home: &["a5"],
            },
            Cast {
                from_secs: 60,
                present: &THEN,
                home: &["a5"],
            },
            Cast {
                from_secs: 100,
                present: &THEN,
                home: &["a5", "a3"],
            },
            Cast {
                from_secs: 140,
                present: &LATER,
                home: &["a5", "a3"],
            },
        ];
        let frames = feet(&casts, 200);

        let (step, id, frame) = longest_step(&frames);
        assert!(step < 0.2, "{id} jumped {step} tiles on frame {frame}");
    }
}
