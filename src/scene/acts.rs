//! What an agent at a place does on each half-second beat, and where it stands to do it.
//!
//! Gestures spread over blocks of `BLOCK` beats: each agent, or pair, plays
//! one whole loop in each block, at a slot its key and the block pick.

use std::time::Duration;

use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::camera::SUB;
use crate::scene::gesture::Gesture;
use crate::scene::layout::{Facing, Fixture, Place};
use crate::scene::props::pool::game::{self, Game, Mode, Player, Turn};
use crate::scene::props::pool::positions::Stand;
use crate::scene::props::table_tennis;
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

/// What an agent at a place does and where it stands, as `shown` works it out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    /// The move that places it.
    pub m: Move,
    pub act: Option<Act>,

    /// For a pool player, the turn it takes, which also says where it stands
    /// and whether it is walking about the table.
    pub pool: Option<Turn>,
}

/// Whether an agent plays its fixture's action alone or in step with the
/// agent at the other place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Company {
    Alone,

    /// With the agent at the other place, the two sharing `shared`, and both
    /// there since the beat `since`.
    Paired {
        shared: u64,
        since: u64,
    },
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

/// What an agent at one of `fixture`'s places, which is at `at`, does at
/// `now`: the move that places it, and the act it is drawn doing. The act is
/// `None` when it stands at its place doing nothing. `first` says whether its
/// place is the fixture's lower-numbered one, and `partner` is the agent at
/// the other one.
pub fn shown(
    fixture: Fixture,
    at: Point,
    me: Stay,
    first: bool,
    partner: Option<Partner>,
    now: Duration,
) -> Option<Shown> {
    let beat = beat_of(now);
    let (m, act, company) = chosen(fixture, me, partner, beat)?;
    let mut pool = None;
    let act = match act.map(|a| a.gesture) {
        Some(Gesture::Pool(_)) => {
            let player = if first { Player::First } else { Player::Second };
            let game = pool_game(me, player, (company, partner), beat);
            let (x, y) = Stand::Shooting(player.place()).offset();
            let centre = (at.0 - x, at.1 - y);
            let turn = game::play(game, player, centre, now);
            pool = Some(turn);
            Some(Act {
                gesture: Gesture::Pool(turn.gesture),
                across: 0,
                back: 0,
                phase: Some(turn.phase),
            })
        }
        Some(Gesture::TableTennis(_)) => match company {
            Company::Paired { shared, .. } => {
                let end = if first {
                    table_tennis::game::End::First
                } else {
                    table_tennis::game::End::Second
                };
                let t = table_tennis::game::play(shared, end, beat);
                Some(Act {
                    gesture: Gesture::TableTennis(t.gesture),
                    across: 0,
                    back: 0,
                    phase: Some(((u64::from(t.frame) + LOOP - beat % LOOP) % LOOP) as u8),
                })
            }
            Company::Alone => act,
        },
        _ => act,
    };
    Some(Shown { m, act, pool })
}

/// The pool game `me`, as `player`, plays on `beat`. Two players practising
/// alone start playing together once both are standing at different
/// positions, so neither jumps.
fn pool_game(
    me: Stay,
    player: Player,
    (company, partner): (Company, Option<Partner>),
    beat: u64,
) -> Game {
    let practising =
        |stay: Stay, player: Player| Game::practising(stay.seed, stay.arrived, player.place());
    let alone = practising(me, player);
    let (Company::Paired { shared, since }, Some(partner)) = (company, partner) else {
        return alone;
    };
    let theirs = practising(partner.stay, player.other());
    let apart = |b: u64| {
        let both = alone.settled(b) && theirs.settled(b);
        both && alone.standing(b) != theirs.standing(b)
    };
    let begins = (since + 1..since + 1 + 50 * game::SHOT)
        .find(|&b| apart(b))
        .unwrap_or(since + 1);
    if beat < begins {
        return alone;
    }
    let (mine, theirs) = (alone.standing(begins), theirs.standing(begins));
    let openings = match player {
        Player::First => [mine, theirs],
        Player::Second => [theirs, mine],
    };
    Game {
        seed: shared,
        mode: Mode::Playing { openings },
        begins,
    }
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
        let since = me.arrived.max(p.stay.arrived);
        Some((p.shared, since, roles(fixture, earlier, mine, theirs)?))
    });
    let together = |(shared, since): (u64, u64), roll: u64, eligible: &[Move]| {
        let m = eligible[(roll % eligible.len() as u64) as usize];
        let company = Company::Paired { shared, since };
        (m, Some(drawn(m, Some(m.phase))), company)
    };
    let (rest, opener) = match u.play {
        Play::Always => {
            if let Some((shared, since, eligible)) = &paired {
                let turn = (beat + shared % TURN) / TURN;
                let roll = mix(shared ^ turn);
                return Some(together((*shared, *since), roll, eligible));
            }
            return mine.map(|m| (m, Some(drawn(m, None)), Company::Alone));
        }
        Play::Sometimes { rest, first } => (rest, first),
    };
    if let Some((shared, since, eligible)) = &paired
        && let Some(block) = window(*shared, beat)
        && mix(shared ^ block).is_multiple_of(u.pair_every)
    {
        return Some(together(
            (*shared, *since),
            mix(shared ^ block) / u.pair_every,
            eligible,
        ));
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
pub fn mix(seed: u64) -> u64 {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::layout::Drink;
    use crate::scene::props::{Prop, drinks};
    use Gesture::*;

    const FILL_CUP: Gesture = Drinks(drinks::Gesture::FillCup);

    #[test]
    fn window_plays_one_whole_loop_in_each_block() {
        let beats: Vec<u64> = (0..BLOCK * 3).filter(|&b| window(5, b).is_some()).collect();

        assert_eq!(
            beats,
            [28, 29, 30, 31, 116, 117, 118, 119, 156, 157, 158, 159]
        );
    }

    #[test]
    fn sipping_comes_up_a_third_as_often_as_each_other_desk_gesture() {
        let mut sips = 0;
        for roll in 0..1000 {
            let m = gesture_at(
                Fixture::DeskPair,
                solos(Fixture::DeskPair, |_| true)[0],
                roll,
            );
            sips += usize::from(m.map(|m| m.gesture) == Some(Sip));
        }

        assert_eq!(sips, 100);
    }

    #[test]
    fn roles_pair_only_agents_already_standing_where_the_moves_do() {
        let board = Fixture::Prop(Prop::Whiteboard);
        let [writer, onlooker] = [0, 1].map(|i| solos(board, |_| true)[i]);
        let gestures = |m: Option<Vec<Move>>| m.map(|v| v.iter().map(|m| m.gesture).collect());

        assert_eq!(
            gestures(roles(board, true, Some(onlooker), Some(writer))),
            Some(vec![Watch])
        );
        assert_eq!(
            gestures(roles(board, true, Some(writer), Some(writer))),
            None
        );
    }

    #[test]
    fn a_drinks_guest_fills_its_cup_on_arrival_then_rests_and_now_and_then_sips() {
        let cooler = Fixture::Drinks(Drink::Water);
        let me = Stay {
            seed: 7,
            arrived: 10,
        };
        let at = |beat: u64| {
            let now = Duration::from_millis(beat * 500);
            shown(cooler, (0.0, 0.0), me, true, None, now).and_then(|s| s.act)
        };
        let gestures: Vec<Option<Gesture>> = (10..10 + 10 * BLOCK)
            .map(|b| at(b).map(|a| a.gesture))
            .collect();
        let count = |g| gestures.iter().filter(|&&x| x == Some(g)).count();

        assert_eq!(
            at(11).map(|a| (a.gesture, a.phase)),
            Some((FILL_CUP, Some(2)))
        );
        assert_eq!((count(FILL_CUP), count(Sip)), (4, 40));
    }

    #[test]
    fn a_pool_player_joined_by_another_keeps_walking_without_a_jump() {
        let table = Fixture::Game(crate::scene::layout::Game::Pool);
        let centre = (10.0, 20.0);
        let place = |player: Player| {
            let (x, y) = Stand::Shooting(player.place()).offset();
            (centre.0 + x, centre.1 + y)
        };
        let first = Stay {
            seed: 7,
            arrived: 10,
        };
        for arrived in 40..70 {
            let second = Stay { seed: 9, arrived };
            let feet = |me: Stay, other: Stay, player: Player, ms: u64| {
                let now = Duration::from_millis(ms);
                let partner = (ms >= arrived * 500).then_some(Partner {
                    stay: other,
                    shared: 5,
                });
                let first = player == Player::First;
                let turn = shown(table, place(player), me, first, partner, now)
                    .and_then(|s| s.pool)
                    .expect("playing pool");
                turn.at
            };
            let steps = (arrived * 500..(arrived + 120) * 500).step_by(66);
            for (me, other, player) in [
                (first, second, Player::First),
                (second, first, Player::Second),
            ] {
                let path: Vec<Point> = steps
                    .clone()
                    .map(|ms| feet(me, other, player, ms))
                    .collect();
                let longest = path
                    .windows(2)
                    .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
                    .fold(0.0, f32::max);

                assert!(
                    longest < 0.2,
                    "{player:?} joined at {arrived} jumped {longest}"
                );
            }
        }
    }
}
