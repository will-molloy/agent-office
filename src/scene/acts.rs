//! What an agent at a place does on each half-second beat, and where it stands to do it.
//!
//! Gestures spread over blocks of `BLOCK` beats: each agent, or pair, plays
//! one whole loop in each block, at a slot its key and the block pick.

use crate::scene::camera::SUB;
use crate::scene::gesture::Gesture;
use crate::scene::layout::{Facing, Fixture, Place};
use crate::scene::route::Point;
use crate::scene::uses::{Action, Move, Play, uses};

/// How many beats one gesture lasts: a loop of its four frames.
pub const LOOP: u64 = 4;

/// How many beats each agent's gestures spread over, one in each block.
const BLOCK: u64 = 80;

/// How many beats two agents keep one pick of a continuous paired action.
const TURN: u64 = 60;

/// One agent's stay at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stay {
    /// Fixed for the stay. It picks where the agent stands and when it gestures.
    pub seed: u64,

    /// The beat it arrived on.
    pub arrived: u64,
}

/// The agent at a fixture's other place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partner {
    pub stay: Stay,

    /// The seed both agents share while they are both there.
    pub shared: u64,
}

/// What an agent at a place does, as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Act {
    pub gesture: Gesture,

    /// Its move's `across` and `back`, in `SUB`ths of a tile.
    pub across: i16,
    pub back: i16,

    /// How many frames into its loop it is on beat 0, or `None` for a loop
    /// on the agent's own beat.
    pub phase: Option<u8>,
}

/// Whether an agent plays its fixture's action alone or in step with the
/// agent at the other place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Company {
    Alone,
    Paired,
}

/// `m` as it is drawn, `phase` frames into its loop on beat 0.
pub fn drawn(m: Move, phase: Option<u8>) -> Act {
    Act {
        gesture: m.gesture,
        across: (m.across * SUB).round() as i16,
        back: (m.back * SUB).round() as i16,
        phase,
    }
}

/// Where an agent stands for its stay at `fixture`: the solo move `seed`
/// picks. `None` when the fixture has no solo action.
pub fn stand(fixture: Fixture, seed: u64) -> Option<Move> {
    let solo = solos(fixture, |_| true);
    (!solo.is_empty()).then(|| solo[(mix(seed) % solo.len() as u64) as usize])
}

/// What an agent at one of `fixture`'s places does on `beat`: the move that
/// places it, and the act it is drawn doing. `None` when it stands at its
/// place doing nothing. `first` says whether its place is the fixture's
/// lower-numbered one, and `partner` is the agent at the other one.
pub fn shown(
    fixture: Fixture,
    me: Stay,
    _first: bool,
    partner: Option<Partner>,
    beat: u64,
) -> Option<(Move, Option<Act>)> {
    let (m, act, _) = chosen(fixture, me, partner, beat)?;
    Some((m, act))
}

/// The move and act `shown` picks from `fixture`'s uses, before a game
/// picks its gesture, and whether the agent plays it with its partner.
fn chosen(
    fixture: Fixture,
    me: Stay,
    partner: Option<Partner>,
    beat: u64,
) -> Option<(Move, Option<Act>, Company)> {
    let u = uses(fixture);
    let mine = stand(fixture, me.seed);
    let paired = partner.and_then(|p| {
        let earlier = (me.arrived, me.seed) < (p.stay.arrived, p.stay.seed);
        let theirs = stand(fixture, p.stay.seed);
        Some((p.shared, roles(fixture, earlier, mine, theirs)?))
    });
    let together = |roll: u64, eligible: &[Move]| {
        let m = eligible[(roll % eligible.len() as u64) as usize];
        (m, Some(drawn(m, Some(m.phase))), Company::Paired)
    };
    let (rest, opener) = match u.play {
        Play::Always => {
            if let Some((shared, eligible)) = paired {
                let turn = (beat + shared % TURN) / TURN;
                return Some(together(mix(shared ^ turn), &eligible));
            }
            return mine.map(|m| (m, Some(drawn(m, None)), Company::Alone));
        }
        Play::Sometimes { rest, first } => (rest, first),
    };
    if let Some((shared, eligible)) = paired
        && let Some(block) = window(shared, beat)
        && mix(shared ^ block).is_multiple_of(u.pair_every)
    {
        return Some(together(mix(shared ^ block) / u.pair_every, &eligible));
    }
    let at = mine?;
    if beat >= me.arrived && beat < me.arrived + LOOP {
        let gesture = opener.unwrap_or(at.gesture);
        let m = Move { gesture, ..at };
        let phase = ((LOOP - me.arrived % LOOP) % LOOP) as u8;
        return Some((m, Some(drawn(m, Some(phase))), Company::Alone));
    }
    if let Some(block) = window(me.seed, beat)
        && let Some(m) = gesture_at(fixture, at, mix(me.seed ^ block))
    {
        return Some((m, Some(drawn(m, Some(0))), Company::Alone));
    }
    Some(match rest {
        Some(gesture) => {
            let m = Move { gesture, ..at };
            (m, Some(drawn(m, None)), Company::Alone)
        }
        None => (at, None, Company::Alone),
    })
}

/// The paired moves two agents at `fixture` can play without either moving:
/// those whose two moves stand where the two agents already do, as this
/// agent's part. `earlier` breaks the tie when both moves stand alike.
fn roles(
    fixture: Fixture,
    earlier: bool,
    mine: Option<Move>,
    theirs: Option<Move>,
) -> Option<Vec<Move>> {
    let at = |m: Option<Move>| m.map_or((0.0, 0.0), |m| (m.across, m.back));
    let (me, them) = (at(mine), at(theirs));
    let pairs = uses(fixture).actions.iter().filter_map(|a| match *a {
        Action::Paired(a, b) => Some((a, b)),
        Action::Solo(_) => None,
    });
    let out: Vec<Move> = pairs
        .filter_map(|(a, b)| {
            let (pa, pb) = (at(Some(a)), at(Some(b)));
            match (me == pa && them == pb, me == pb && them == pa) {
                (true, true) => Some(if earlier { a } else { b }),
                (true, false) => Some(a),
                (false, true) => Some(b),
                (false, false) => None,
            }
        })
        .collect();
    (!out.is_empty()).then_some(out)
}

/// The solo moves of `fixture` that `keep` keeps.
fn solos(fixture: Fixture, keep: impl Fn(&Move) -> bool) -> Vec<Move> {
    let solo = uses(fixture).actions.iter().filter_map(|a| match *a {
        Action::Solo(m) => Some(m),
        Action::Paired(..) => None,
    });
    solo.filter(keep).collect()
}

/// The gesture `roll` picks among the solo moves that stand at `at`. Sipping
/// comes up a third as often as the others.
fn gesture_at(fixture: Fixture, at: Move, roll: u64) -> Option<Move> {
    let there = solos(fixture, |m| (m.across, m.back) == (at.across, at.back));
    let weight = |m: &Move| if m.gesture == Gesture::Sip { 1 } else { 3 };
    let total: u64 = there.iter().map(weight).sum();
    let mut left = roll % total.max(1);
    there.into_iter().find(|m| {
        let w = weight(m);
        let hit = left < w;
        left = left.saturating_sub(w);
        hit
    })
}

/// The block `beat` falls in for the agent or pair keyed by `key`, when
/// `beat` is inside that block's gesture. Each key's blocks start at their
/// own offset, and every gesture starts on a whole loop.
fn window(key: u64, beat: u64) -> Option<u64> {
    let slots = BLOCK / LOOP;
    let shifted = beat + (key % slots) * LOOP;
    let block = shifted / BLOCK;
    let start = (mix(key ^ block.wrapping_mul(0x9e37_79b9_7f4a_7c15)) % slots) * LOOP;
    (start..start + LOOP)
        .contains(&(shifted % BLOCK))
        .then_some(block)
}

/// SplitMix64's finaliser, so seeds that differ only in high bits still
/// pick different actions.
fn mix(seed: u64) -> u64 {
    let z = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Where an agent at `place` stands to make `m`: `back` out from the
/// fixture and `across` along it, each to a `SUB`th of a tile.
pub fn acting(place: &Place, m: Move) -> Point {
    let (out, along) = match place.facing {
        Facing::Up => ((0.0, 1.0), (1.0, 0.0)),
        Facing::Down => ((0.0, -1.0), (1.0, 0.0)),
        Facing::Left => ((1.0, 0.0), (0.0, 1.0)),
        Facing::Right => ((-1.0, 0.0), (0.0, 1.0)),
    };
    let snap = |v: f32| (v * SUB).round() / SUB;
    let (back, across) = (snap(m.back), snap(m.across));
    (
        place.x + out.0 * back + along.0 * across,
        place.y + out.1 * back + along.1 * across,
    )
}
