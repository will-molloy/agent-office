//! The avatars at rest at a room's places and prop stops, and the pairs they
//! make with the agent at their fixture's other place.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::acts::{Partner, Stay};
use crate::scene::avatar::Avatar;
use crate::scene::avatar::visit::{key, rehash, stay};
use crate::scene::avatar::whereabouts::{Goal, Seat, Whereabouts};
use crate::scene::layout::{Fixture, Layout, Place};

/// Where a settled avatar stays: a place, or a prop stop.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spot {
    Place(usize),
    Stop(usize),
}

/// A settled avatar's stay, and when it began for pairing with a partner.
#[derive(Clone, Copy)]
pub struct Settled<'a> {
    pub path: &'a Path,
    pub stay: Stay,
    pub since: Duration,
}

/// Every settled avatar in `room` at `now` by where it stays: at its place,
/// or at a prop stop it has reached. A desk pair's agent counts only while
/// working.
pub fn settled<'a>(
    avatars: &'a BTreeMap<PathBuf, Avatar>,
    working: &HashMap<&Path, bool>,
    layout: &Layout,
    (room, now): (Room, Duration),
) -> HashMap<Spot, Settled<'a>> {
    let mut out = HashMap::new();
    for (path, avatar) in avatars.iter().filter(|(_, b)| b.room == room) {
        let at_place = |seat: Seat, arrived: Duration| {
            let arrived = arrived.max(seat.since);
            (
                Spot::Place(seat.place),
                stay(avatar.key, seat.since, arrived),
                seat.since,
            )
        };
        let (spot, stay, since) = match &avatar.whereabouts {
            &Whereabouts::Appeared(Some(seat)) => at_place(seat, seat.since),
            &Whereabouts::Placed { seat, arrived } => at_place(seat, arrived),
            Whereabouts::Walking {
                walk,
                goal: Goal::Place(seat),
            } if walk.done(now) => at_place(*seat, walk.end()),
            Whereabouts::Visiting { visit, .. } => {
                let stay = stay(avatar.key, visit.since, visit.arrived);
                (Spot::Stop(visit.stop), stay, visit.arrived)
            }
            _ => continue,
        };
        let desk = matches!(spot, Spot::Place(p) if layout.places[p].fixture == Fixture::DeskPair);
        if desk && !working.get(path.as_path()).copied().unwrap_or(false) {
            continue;
        }
        out.insert(spot, Settled { path, stay, since });
    }
    out
}

/// The index of `spot`'s place or stop.
pub fn index(spot: Spot) -> usize {
    match spot {
        Spot::Place(i) | Spot::Stop(i) => i,
    }
}

/// The agent at the other place of `place`, which `me` holds at `spot`, as
/// `me` sees it, with the settled avatar it is.
pub fn partner<'a>(
    place: &Place,
    spot: Spot,
    me: Settled,
    others: &HashMap<Spot, Settled<'a>>,
) -> Option<(Partner, Settled<'a>)> {
    let other = |p| match spot {
        Spot::Place(_) => Spot::Place(p),
        Spot::Stop(_) => Spot::Stop(p),
    };
    let o = *others.get(&other(place.partner?))?;
    let (a, b) = if me.path < o.path {
        (me.path, o.path)
    } else {
        (o.path, me.path)
    };
    let since = me.since.max(o.since);
    let partner = Partner {
        stay: o.stay,
        shared: rehash(key(a), [key(b), since.as_millis() as u64]),
    };
    Some((partner, o))
}
