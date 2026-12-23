//! Where an agent stands at its place, the drink it fetches, and its visits
//! to the Idle room's props.
//!
//! An agent that has stayed at its place for `MIN_STAY` gets a chance to
//! visit a free prop stop every `VISIT_CHANCE`, at odds of one in
//! `VISIT_ODDS`, unless its fixture plays without a break, like a game. Each
//! agent's chances come up at their own times, from its key and the time.

use std::path::Path;
use std::time::Duration;

use crate::scene::acts::{Stay, acting, stand};
use crate::scene::avatar::Avatar;
use crate::scene::avatar::whereabouts::{Goal, Rooms, Seat, Spot, Visit, Whereabouts};
use crate::scene::layout::{Drink, Fixture, Layout, Place};
use crate::scene::props::Prop;
use crate::scene::route::Point;
use crate::scene::uses::{Play, uses};
use crate::scene::walk::Walk;

/// How long a guest takes to take a drink from a machine.
pub const GRAB: Duration = Duration::from_millis(1200);

/// How long an agent stays at its place before it may visit a prop.
const MIN_STAY: Duration = Duration::from_secs(300);

/// How often an agent gets a chance to visit a prop, and the odds of each.
const VISIT_CHANCE: Duration = Duration::from_secs(20);
const VISIT_ODDS: u64 = 6;

/// The shortest and longest visit, in whole seconds.
const VISIT_SHORTEST: u64 = 20;
const VISIT_LONGEST: u64 = 60;

/// An FNV-1a hash of a transcript's project folder and file name, as
/// `folder/file`. Neither the root above them nor the platform's separator
/// matters, so an agent looks and sits the same wherever the transcripts are.
pub fn key(id: &Path) -> u64 {
    let mut parts = id.iter().rev().take(2).collect::<Vec<_>>();
    parts.reverse();
    let names = parts.iter().map(|part| part.to_string_lossy());
    let names = names.collect::<Vec<_>>().join("/");
    rehash(0xcbf2_9ce4_8422_2325, names.bytes().map(u64::from))
}

/// `key` hashed on with `more`, as though `more` followed what it hashes.
pub fn rehash(key: u64, more: impl IntoIterator<Item = u64>) -> u64 {
    let step = |h: u64, b: u64| (h ^ b).wrapping_mul(0x0100_0000_01b3);
    more.into_iter().fold(key, step)
}

/// The half-second beat `now` falls on, which agents' animation frames step on.
pub fn beat(now: Duration) -> u64 {
    now.as_millis() as u64 / 500
}

/// The stay of the agent keyed `key` at a place, seeded from `since`.
pub fn stay(key: u64, since: Duration, arrived: Duration) -> Stay {
    Stay {
        seed: rehash(key, [since.as_millis() as u64]),
        arrived: beat(arrived),
    }
}

/// Where the agent keyed `key` stands at `place`, at rest, for a stay that
/// began at `since`: its solo move's spot, or the place itself.
pub fn solo(key: u64, place: &Place, since: Duration) -> Spot {
    let at = match stand(place.fixture, stay(key, since, since).seed) {
        Some(m) => acting(place, m),
        None => (place.x, place.y),
    };
    (at, place.piece)
}

/// What the agent keyed `key` drinks, always the same.
pub fn drink_for(key: u64) -> Drink {
    match key.is_multiple_of(2) {
        true => Drink::Coffee,
        false => Drink::Water,
    }
}

/// Where to take `drink` on the way to `to`: the nearest machine that pours it.
pub fn nearest_station(layout: &Layout, drink: Drink, to: Point) -> Option<Point> {
    let distance = |&(x, y): &Point| (x - to.0).powi(2) + (y - to.1).powi(2);
    let pours = layout.stations.iter().filter(|(d, _)| *d == drink);
    pours
        .map(|&(_, at)| at)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

impl Avatar {
    /// The prop stop it is at or walking to.
    pub fn stop(&self) -> Option<usize> {
        match self.whereabouts {
            Whereabouts::Visiting { visit, .. }
            | Whereabouts::Walking {
                goal: Goal::Prop { visit, .. },
                ..
            } => Some(visit.stop),
            _ => None,
        }
    }

    /// Sends it back to its place once its visit is over, or off to one of
    /// the stops `taken` leaves free when a visit is due. Returns the stop
    /// it gives up or takes.
    pub fn visit(&mut self, now: Duration, rooms: &Rooms, taken: &[usize]) -> Option<usize> {
        let shown = &rooms[self.room.index()];
        let layout = &shown.layout;
        let (seat, from) = match self.whereabouts {
            Whereabouts::Visiting { seat, visit } if now >= visit.until => {
                let seat = Seat { since: now, ..seat };
                let from = (self.at_stop(shown, visit), None);
                let route = shown.walkway.route(from, self.at_seat(shown, seat));
                let walk = Walk { route, start: now };
                let goal = Goal::Place(seat);
                self.whereabouts = Whereabouts::Walking { walk, goal };
                return Some(visit.stop);
            }
            Whereabouts::Appeared(Some(seat)) | Whereabouts::Placed { seat, .. } => {
                (seat, self.at_seat(shown, seat))
            }
            _ => return None,
        };
        let length = self.due(seat.since, now)?;
        if uses(layout.places[seat.place].fixture).play == Play::Always {
            return None;
        }
        let props = layout.props.iter().enumerate();
        let free: Vec<(usize, &'static Prop)> = props
            .filter_map(|(i, p)| match p.fixture {
                Fixture::Prop(prop) if !taken.contains(&i) => Some((i, prop)),
                _ => None,
            })
            .collect();
        let chance = (now.as_millis() / VISIT_CHANCE.as_millis()) as u64;
        let pick = rehash(self.key, [chance, 1]) % (free.len().max(1) as u64);
        let &(stop, prop) = free.get(pick as usize)?;
        let to = solo(self.key, &layout.props[stop], now);
        let route = shown.walkway.route(from, (to.0, None));
        let walk = Walk { route, start: now };
        let visit = Visit {
            stop,
            prop,
            since: now,
            arrived: walk.end(),
            until: walk.end() + length,
        };
        self.whereabouts = Whereabouts::Walking {
            walk,
            goal: Goal::Prop { seat, visit },
        };
        Some(stop)
    }

    /// How long a visit starting at `now` lasts, for an agent at its place
    /// `since`, or `None` when it stays.
    fn due(&self, since: Duration, now: Duration) -> Option<Duration> {
        if now < since + MIN_STAY {
            return None;
        }
        let chance = (now.as_millis() / VISIT_CHANCE.as_millis()) as u64;
        let roll = rehash(self.key, [chance]);
        roll.is_multiple_of(VISIT_ODDS).then(|| {
            let spread = VISIT_LONGEST - VISIT_SHORTEST + 1;
            Duration::from_secs(VISIT_SHORTEST + roll / VISIT_ODDS % spread)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_ignores_the_folders_above_the_project() {
        let keys = [
            "/home/a/.claude/projects/-work-api/s1.jsonl",
            "/tmp/1/-work-api/s1.jsonl",
        ]
        .map(|path| key(Path::new(path)));

        assert_eq!(keys[0], keys[1]);
        assert_ne!(keys[0], key(Path::new("/tmp/1/-work-web/s1.jsonl")));
        assert_ne!(keys[0], key(Path::new("/tmp/1/-work-api/s2.jsonl")));
    }

    #[test]
    fn rehashing_a_key_hashes_on_from_the_key() {
        let whole = rehash(
            0xcbf2_9ce4_8422_2325,
            "-a/b.jsonl".bytes().map(u64::from).chain([7]),
        );

        assert_eq!(rehash(key(Path::new("/x/-a/b.jsonl")), [7]), whole);
    }
}
