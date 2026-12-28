//! Each room's tier over time, and the crossfade from its old picture.
//!
//! A room steps up as soon as it has more agents than places, straight to the
//! smallest tier that holds them. It drops once a smaller tier would still
//! leave its agents a whole tier of spare places, and that has held for
//! `SHRINK_AFTER`. It then drops straight to the smallest such tier, so a room
//! never flaps between two tiers, and never drops below its least tier.

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::camera::Camera;
use crate::scene::growth::Growth;
use crate::scene::view::View;

/// How long a room's agents must fit a smaller tier before the room drops to it.
const SHRINK_AFTER: Duration = Duration::from_mins(1);

/// How long a room's crossfade from its old picture to its new one takes, and in how many steps.
pub const CROSSFADE: Duration = Duration::from_millis(400);
pub const CROSSFADES: u8 = 3;

/// A room's old picture, part way through its crossfade to the new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Crossfade {
    pub width: u32,
    pub height: u32,
    pub tier: usize,
    pub view: View,

    /// From 0, mostly old, to `CROSSFADES - 1`, mostly new.
    pub step: u8,
}

impl Crossfade {
    /// The crossfade from `old`'s picture that began at `start`, at `now`, or
    /// `None` once it is over.
    pub fn at(old: &Camera, start: Duration, now: Duration) -> Option<Crossfade> {
        let done = now.saturating_sub(start).as_secs_f32() / CROSSFADE.as_secs_f32();
        let step = ((done * f32::from(CROSSFADES)) as u8).min(CROSSFADES - 1);
        (done < 1.0).then_some(Crossfade {
            width: old.width,
            height: old.height,
            tier: old.tier,
            view: old.view,
            step,
        })
    }
}

/// Each room's tier, and since when its agents have allowed a smaller one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tiers {
    /// Zero before the first update, which lifts each room to its least tier.
    shown: [usize; Room::ALL.len()],
    few_since: [Option<Duration>; Room::ALL.len()],
}

/// What `Tiers::update` decides for each room, indexed by `Room::index`.
pub struct Update {
    pub tiers: [usize; Room::ALL.len()],

    /// The smaller tier a room is due to drop to once its agents sit within its places.
    pub compact: [Option<usize>; Room::ALL.len()],
}

impl Tiers {
    /// The tiers at `now` for `counts`, each room's head count, as each room
    /// grows in `growths`. A room due to drop drops only when `settled(room,
    /// target)` says its agents already sit within the target's places.
    pub fn update(
        &mut self,
        counts: [usize; Room::ALL.len()],
        growths: &[Growth; Room::ALL.len()],
        settled: impl Fn(Room, usize) -> bool,
        now: Duration,
    ) -> Update {
        let mut compact = [None; Room::ALL.len()];
        for (i, room) in Room::ALL.into_iter().enumerate() {
            let growth = growths[i];

            // A resized panel grows its room another way, so the tier moves to its next tier up.
            let shown = growth.tier_for(self.shown[i]);
            self.shown[i] = shown;
            if counts[i] > shown {
                self.shown[i] = growth.tier_for(counts[i]);
                self.few_since[i] = None;
                continue;
            }
            let target = shrink_to(growth, counts[i]);
            if target >= shown {
                self.few_since[i] = None;
                continue;
            }
            let since = *self.few_since[i].get_or_insert(now);
            if now.saturating_sub(since) < SHRINK_AFTER {
                continue;
            }
            match settled(room, target) {
                true => (self.shown[i], self.few_since[i]) = (target, None),
                false => compact[i] = Some(target),
            }
        }
        Update {
            tiers: self.shown,
            compact,
        }
    }
}

/// The smallest tier whose smaller neighbour has a place for each of `count`
/// agents. The least tier's neighbour counts as half the least tier.
fn shrink_to(growth: Growth, count: usize) -> usize {
    let mut below = growth.least() / 2;
    for tier in growth.tiers() {
        if count <= below {
            return tier;
        }
        below = tier;
    }
    unreachable!("tiers never end")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;

    const DEV: usize = 2;

    fn dev_tier(tiers: &mut Tiers, count: usize, secs: u64, settled: bool) -> usize {
        let growths = Room::ALL.map(|room| Growth::new(room, 592, 288));
        let mut counts = [0; 6];
        counts[DEV] = count;
        let update = tiers.update(counts, &growths, |_, _| settled, Duration::from_secs(secs));
        update.tiers[DEV]
    }

    #[test]
    fn a_room_steps_up_at_once_and_drops_straight_to_the_tier_that_fits_after_a_minute() {
        let mut tiers = Tiers::default();
        let steps = [(3, 0), (9, 1), (2, 2), (2, 61), (2, 62)]
            .map(|(n, t)| dev_tier(&mut tiers, n, t, true));

        assert_eq!(steps, [4, 12, 12, 12, 4]);
    }

    #[test]
    fn a_room_waits_for_its_agents_to_sit_within_the_smaller_tier() {
        let mut tiers = Tiers::default();
        dev_tier(&mut tiers, 5, 0, true);
        dev_tier(&mut tiers, 1, 1, true);
        let growths = Room::ALL.map(|room| Growth::new(room, 592, 288));
        let mut counts = [0; 6];
        counts[DEV] = 1;
        let update = tiers.update(counts, &growths, |_, _| false, Duration::from_secs(61));

        assert_eq!(update.tiers[DEV], 8);
        assert_eq!(update.compact[DEV], Some(2));
        assert_eq!(Room::Department(Department::Dev).index(), DEV);
    }
}
