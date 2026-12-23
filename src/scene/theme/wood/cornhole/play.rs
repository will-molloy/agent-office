//! A game of cornhole as it plays, worked out from the beat alone.
//!
//! Two players stand side by side at one end of the court and throw four
//! bags each at the board at the other end, taking turns. Then both walk
//! round the front of the court, collect their bags and throw back. A round
//! takes `ROUND` beats. Rounds are numbered from beat 0, so every player
//! stands where the round puts it whoever it plays with.
//!
//! Positions are in tiles, `y` growing towards the viewer.

use std::time::Duration;

use crate::scene::acts::mix;
use crate::scene::course::{self, Lead};
use crate::scene::layout::Facing;
use crate::scene::route::{Point, Route};
use crate::scene::walk::Walk;

/// How many beats one round takes.
pub const ROUND: u64 = 27;

/// How long a beat is, in milliseconds.
pub const BEAT_MS: u64 = 500;

/// How many bags a round throws, four for each player.
pub const BAGS: usize = 8;

/// The beat of a round the players set off on to the other end.
const WALK_AT: u64 = 17;

/// How far from the court's middle a player stands, along the court.
pub const END: f32 = 1.8;

/// How far a player stands from the court's middle line, across the court.
pub const LANE: f32 = 0.7;

/// Which of the two players.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    First,
    Second,
}

/// What a player follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Match {
    /// Throws its own bags alone, seeded by `0`.
    Solo(u64),

    /// Plays with a partner, seeded by `0`, which both share.
    Pair(u64),
}

pub type Course = course::Course<Match>;

/// What a player does on one beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    /// Stands with a bag in hand.
    Ready,

    /// Swings the bag back.
    Wind,

    /// Lets the bag go.
    Release,

    /// Stands or walks with empty hands.
    Empty,

    /// Bends to pick the bags up, then straightens with them.
    Collect { straightening: bool },
}

/// Where a bag is, and so what it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lie {
    /// At the top of its flight.
    Air,

    /// Just landed on the board at a spot.
    Landed(Spot),

    /// Tipping into the hole.
    Rim,

    /// At rest on the board.
    Rest(Spot),

    /// Fell short and lies on the floor at the foot of the board.
    Floor(u8),
}

/// How far up the board from its low end, and how far across, each from 0 to 3.
pub type Spot = (u8, u8);

/// A bag thrown this round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bag {
    pub thrower: Player,

    /// Whether it was thrown from the lane in front of the middle line.
    pub front: bool,

    /// Whether it was thrown at the right board.
    pub right: bool,
    pub lie: Lie,
}

/// The bags on the court, in the order they are thrown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scene {
    pub bags: [Option<Bag>; BAGS],
}

/// A player's moment of the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub moves: Move,

    /// The frame of the gesture's loop the player is on.
    pub frame: u8,
    pub at: Point,
    pub facing: Facing,
    pub stride: Option<u8>,
    pub scene: Scene,
}

fn thrower(j: usize) -> Player {
    match j % 2 {
        0 => Player::First,
        _ => Player::Second,
    }
}

/// Where `me` stands at the start of round `n`, relative to the court's
/// middle, and which way it faces. The pair swaps ends each round and keeps
/// to its own side of the boards.
pub fn stand(me: Player, n: u64) -> (Point, Facing) {
    let lane = match me {
        Player::First => -LANE,
        Player::Second => LANE,
    };
    match n.is_multiple_of(2) {
        true => ((-END, lane), Facing::Right),
        false => ((END, lane), Facing::Left),
    }
}

/// The beat of a round both players bend to the board for their bags.
fn bends(_: Player, _: u64) -> u64 {
    WALK_AT + 5
}

/// The beat of a round `me` winds up bag `j`.
fn winds(j: usize) -> u64 {
    2 * j as u64
}

fn walk(me: Player, n: u64) -> Walk {
    let (from, _) = stand(me, n);
    let (to, _) = stand(me, n + 1);
    Walk {
        route: Route::new(vec![from, to]),
        start: Duration::from_millis((n * ROUND + WALK_AT) * BEAT_MS),
    }
}

fn roll(seed: u64, n: u64, j: usize) -> u64 {
    mix(seed
        ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (j as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9))
}

/// Bag `j` of round `n`, `since` beats after its thrower started winding up.
fn bag(seed: u64, n: u64, j: usize, since: u64) -> Option<Bag> {
    if since < 2 {
        return None;
    }
    let (lane, _) = stand(thrower(j), n);
    let make = |lie| {
        Some(Bag {
            thrower: thrower(j),
            front: lane.1 > 0.0,
            right: n.is_multiple_of(2),
            lie,
        })
    };
    let r = roll(seed, n, j);
    let across = ((r >> 8) % 4) as u8;
    let lands = ((r >> 12) % 2) as u8;
    let slide = 1 + ((r >> 16) % 2) as u8;
    match (r % 8, since) {
        (_, 2) => make(Lie::Air),
        (0 | 1, 3) => make(Lie::Landed((1, across))),
        (0 | 1, 4) => make(Lie::Rim),
        (0 | 1, _) => None,
        (2, _) => make(Lie::Floor(across)),
        (_, 3) => make(Lie::Landed((lands, across))),
        _ => make(Lie::Rest(((lands + slide).min(3), across))),
    }
}

/// What the court shows on beat `t` of round `n`. Bags go once their owner
/// has bent to collect them. A solo player shows only its own.
pub fn scene(game: Match, me: Player, n: u64, t: u64) -> Scene {
    let (seed, solo) = match game {
        Match::Solo(seed) => (seed, true),
        Match::Pair(seed) => (seed, false),
    };
    let mut bags = [None; BAGS];
    for (j, slot) in bags.iter_mut().enumerate() {
        let mine = !solo || thrower(j) == me;
        let gone = t > bends(thrower(j), n);
        if mine && !gone {
            *slot = t
                .checked_sub(winds(j))
                .and_then(|since| bag(seed, n, j, since));
        }
    }
    Scene { bags }
}

/// What `me` does on beat `t` of round `n`, and its frame.
fn doing(me: Player, n: u64, t: u64) -> (Move, u8) {
    let own = |j: usize| thrower(j) == me;
    if (0..BAGS).any(|j| own(j) && winds(j) == t) {
        return (Move::Wind, 0);
    }
    if (0..BAGS).any(|j| own(j) && winds(j) + 1 == t) {
        return (Move::Release, 1);
    }
    let bend = bends(me, n);
    match t {
        t if t == bend => (
            Move::Collect {
                straightening: false,
            },
            0,
        ),
        t if t == bend + 1 => (
            Move::Collect {
                straightening: true,
            },
            1,
        ),
        t if t < bend && (0..BAGS).any(|j| own(j) && winds(j) > t) => (Move::Ready, 0),
        t if t > bend + 1 => (Move::Ready, 0),
        _ => (Move::Empty, 0),
    }
}

/// What `me` does at `now` in `game`, at a court whose middle is `centre`.
pub fn play(game: Match, me: Player, centre: Point, now: Duration) -> Turn {
    let beat = now.as_millis() as u64 / BEAT_MS;
    let (n, t) = (beat / ROUND, beat % ROUND);
    let place = |(at, facing): (Point, Facing)| ((centre.0 + at.0, centre.1 + at.1), facing);
    let walking = walk(me, n);
    let ((at, facing), stride) = if t < WALK_AT {
        (place(stand(me, n)), None)
    } else if walking.done(now) {
        (place(stand(me, n + 1)), None)
    } else {
        (place(walking.at(now)), Some(walking.frame(now)))
    };
    let (moves, frame) = doing(me, n, t);
    Turn {
        moves,
        frame,
        at,
        facing,
        stride,
        scene: scene(game, me, n, t),
    }
}

/// The first beat of the next round after `beat`.
fn next_round(beat: u64) -> u64 {
    (beat / ROUND + 1) * ROUND
}

/// The courses of two players who meet on `beat`. Each finishes the round it
/// is in and the pair begins on the next.
pub fn join(older: Course, newer: Course, shared: u64, beat: u64) -> [Course; 2] {
    let until = next_round(beat);
    [older, newer].map(|c| Course {
        lead: Some(Lead {
            game: c.at(beat),
            until,
        }),
        game: Match::Pair(shared),
    })
}

/// The course of the player left when its partner leaves on `beat`. It
/// finishes the round with both players' bags, then throws on alone.
pub fn part(course: Course, beat: u64) -> Course {
    let alone = |game| match game {
        Match::Pair(seed) => Match::Solo(seed),
        solo => solo,
    };
    match course.lead.filter(|l| beat < l.until) {
        Some(lead) => Course {
            lead: Some(lead),
            game: alone(course.game),
        },
        None => match course.game {
            Match::Pair(seed) => Course {
                lead: Some(Lead {
                    game: course.game,
                    until: next_round(beat),
                }),
                game: Match::Solo(seed),
            },
            solo => Course::new(solo),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTRE: Point = (10.0, 20.0);
    const PAIR: Match = Match::Pair(7);

    fn at(game: Match, me: Player, ms: u64) -> Turn {
        play(game, me, CENTRE, Duration::from_millis(ms))
    }

    fn mid(beat: u64) -> u64 {
        beat * BEAT_MS + BEAT_MS / 2
    }

    fn relative(t: &Turn) -> Point {
        let hundredth = |v: f32| (v * 100.0).round() / 100.0;
        (hundredth(t.at.0 - CENTRE.0), hundredth(t.at.1 - CENTRE.1))
    }

    #[test]
    fn the_players_take_turns_winding_up_and_releasing_four_bags_each() {
        let moves = |me| {
            (0..ROUND)
                .map(|b| at(PAIR, me, mid(b)).moves)
                .collect::<Vec<_>>()
        };
        let (first, second) = (moves(Player::First), moves(Player::Second));
        let count = |m: &[Move], k: Move| m.iter().filter(|&&x| x == k).count();

        assert_eq!(count(&first, Move::Wind), 4);
        assert_eq!(count(&first, Move::Release), 4);
        assert_eq!(count(&second, Move::Wind), 4);
        assert_eq!(count(&second, Move::Release), 4);
        assert_eq!((first[0], first[1]), (Move::Wind, Move::Release));
        assert_eq!((second[2], second[3]), (Move::Wind, Move::Release));
        let swinging = |m: Move| matches!(m, Move::Wind | Move::Release);
        assert!((0..ROUND as usize).all(|b| !(swinging(first[b]) && swinging(second[b]))));
    }

    #[test]
    fn a_bag_flies_then_comes_to_rest_drops_in_the_hole_or_falls_short() {
        let mut ends = std::collections::HashSet::new();
        for n in 0..40 {
            for j in 0..BAGS {
                assert_eq!(bag(3, n, j, 1), None);
                assert_eq!(bag(3, n, j, 2).map(|b| b.lie), Some(Lie::Air));
                ends.insert(match bag(3, n, j, 8).map(|b| b.lie) {
                    Some(Lie::Rest(_)) => "rest",
                    Some(Lie::Floor(_)) => "floor",
                    None => "hole",
                    other => panic!("{other:?}"),
                });
            }
        }

        assert_eq!(ends.len(), 3);
    }

    #[test]
    fn a_players_bags_go_once_it_has_bent_to_collect_them() {
        for n in 0..2 {
            for me in [Player::First, Player::Second] {
                let bend = bends(me, n);
                let shown = |t| {
                    let bags = scene(PAIR, me, n, t).bags;
                    bags.iter().flatten().filter(|b| b.thrower == me).count()
                };

                assert!(shown(bend) > 0, "{me:?} round {n}");
                assert_eq!(shown(bend + 1), 0, "{me:?} round {n}");
                assert_eq!(
                    at(PAIR, me, mid(n * ROUND + bend)).moves,
                    Move::Collect {
                        straightening: false
                    }
                );
            }
        }
    }

    #[test]
    fn a_solo_player_shows_only_its_own_bags() {
        let turn = at(Match::Solo(7), Player::Second, mid(14));

        let bags: Vec<_> = turn.scene.bags.iter().flatten().collect();
        assert!(!bags.is_empty());
        assert!(bags.iter().all(|b| b.thrower == Player::Second));
    }

    #[test]
    fn the_pair_trades_ends_and_lanes_each_round_without_jumping_or_meeting() {
        let step = 66;
        let mut last = [Player::First, Player::Second].map(|me| relative(&at(PAIR, me, 0)));
        for ms in (step..ROUND * BEAT_MS * 5).step_by(step as usize) {
            let now = [Player::First, Player::Second].map(|me| relative(&at(PAIR, me, ms)));
            for (a, b) in now.iter().zip(&last) {
                assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.2, "jumped at {ms} ms");
            }
            let gap = (now[0].0 - now[1].0).hypot(now[0].1 - now[1].1);
            assert!(gap > 0.45, "came within {gap} tiles at {ms} ms");
            last = now;
        }
        let place = |me, round| relative(&at(PAIR, me, mid(round * ROUND)));
        assert_eq!(place(Player::First, 0), (-END, -LANE));
        assert_eq!(place(Player::Second, 0), (-END, LANE));
        assert_eq!(place(Player::First, 1), (END, -LANE));
        assert_eq!(place(Player::Second, 1), (END, LANE));
    }

    #[test]
    fn a_newcomer_and_the_player_it_meets_begin_the_pair_on_the_next_round() {
        let older = Course::new(Match::Solo(1));
        let newer = Course::new(Match::Solo(2));

        let [a, b] = join(older, newer, 9, ROUND + 3);

        assert_eq!(a.at(2 * ROUND - 1), Match::Solo(1));
        assert_eq!(b.at(2 * ROUND - 1), Match::Solo(2));
        assert_eq!([a.at(2 * ROUND), b.at(2 * ROUND)], [Match::Pair(9); 2]);
    }

    #[test]
    fn the_player_left_finishes_the_pair_s_round_then_throws_alone() {
        let pair = Course::new(Match::Pair(9));

        let left = part(pair, ROUND + 3);

        assert_eq!(left.at(2 * ROUND - 1), Match::Pair(9));
        assert_eq!(left.at(2 * ROUND), Match::Solo(9));
    }
}
