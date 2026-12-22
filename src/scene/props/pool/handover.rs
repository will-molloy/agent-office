//! How a pool player's course changes when a partner joins or leaves.
//!
//! Each player finishes the shot it is on, so it never jumps, and the next
//! game picks up from where it stands and from the balls on the table.

use std::time::Duration;

use crate::scene::course::{self, Lead};
use crate::scene::props::pool::game::{self, BEAT_MS, Game, Mode, Player, Turn};
use crate::scene::props::pool::positions::POSITIONS;
use crate::scene::props::pool::rest::Rest;
use crate::scene::route::Point;

/// What a pool player follows.
pub type Course = course::Course<Game>;

/// What `me` does at `now` on `course`, at a table whose middle is `centre`.
pub fn play(course: &Course, me: Player, centre: Point, now: Duration) -> Turn {
    let beat = now.as_millis() as u64 / BEAT_MS;
    game::play(course.at(beat), me, centre, now)
}

/// The courses of the older and the newer player after they met on the beat
/// `joined`, sharing `shared`. Each finishes its shot, and the pair begins
/// once both stand at rest, with the older player's balls still on the table.
pub fn join(
    older: (Course, Player),
    newer: (Course, Player),
    shared: u64,
    joined: u64,
) -> [Course; 2] {
    let rests = [older, newer].map(|(course, me)| course.at(joined).rest(me, joined));
    let begins = rests.iter().map(|r| r.at).max().unwrap_or(joined);
    let mut openings = [rests[0].stand; 2];
    openings[newer.1 as usize] = rests[1].stand;
    let pair = Game {
        seed: shared,
        mode: Mode::Playing {
            openings,
            keeper: older.1,
        },
        begins,
        first: rests[0].next,
        first_spot: Some(rests[0].spot),
    };
    let course = |(course, _): (Course, Player), rest: Rest| Course {
        lead: (rest.at > joined).then(|| Lead {
            game: course.at(joined),
            until: rest.at,
        }),
        game: pair,
    };
    [course(older, rests[0]), course(newer, rests[1])]
}

/// `course` for the player `me` after its partner left on the beat `left`.
/// It finishes the shot it is on and then practises alone, walking from
/// where it stands, with the balls the pair left on the table.
pub fn part(course: Course, me: Player, left: u64) -> Course {
    let Mode::Playing { .. } = course.game.mode else {
        return course;
    };
    let pair = course.game;
    let clear = me.other().place();
    let carry = |rest: Rest| {
        // A cue ball resting at the other place moves on to the next position.
        let at = POSITIONS.iter().position(|&p| p == rest.spot).unwrap_or(0);
        let spot = match rest.spot == clear {
            true => POSITIONS[(at + 1) % POSITIONS.len()],
            false => rest.spot,
        };
        Game {
            seed: pair.seed,
            mode: Mode::Practising {
                opening: rest.stand,
                clear,
            },
            begins: rest.at,
            first: rest.next,
            first_spot: Some(spot),
        }
    };
    if left < pair.begins {
        return match course.lead.filter(|lead| left < lead.until) {
            Some(lead) => Course {
                lead: Some(lead),
                game: carry(lead.game.rest(me, left)),
            },
            None => Course::new(carry(pair.rest(me, left))),
        };
    }
    let rest = pair.rest(me, left);
    Course {
        lead: (rest.at > left).then_some(Lead {
            game: pair,
            until: rest.at,
        }),
        game: carry(rest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::props::pool::balls::{LAYOUTS, Roll};
    use crate::scene::props::pool::game::SHOT;
    use crate::scene::props::pool::positions::{Position, Stand};

    const CENTRE: Point = (10.0, 20.0);
    const FRAME_MS: u64 = 66;

    fn solo(seed: u64, arrived: u64, me: Player) -> Course {
        Course::new(Game::practising(seed, arrived, me))
    }

    /// Every drawn frame from two beats before `switch` to `beats` after it,
    /// following `before` until `switch` and `after` from it.
    fn path(before: &Course, after: &Course, me: Player, switch: u64, beats: u64) -> Vec<Turn> {
        let from = switch.saturating_sub(2) * BEAT_MS;
        (from..(switch + beats) * BEAT_MS)
            .step_by(FRAME_MS as usize)
            .map(|ms| {
                let course = if ms < switch * BEAT_MS { before } else { after };
                play(course, me, CENTRE, Duration::from_millis(ms))
            })
            .collect()
    }

    fn longest_step(turns: &[Turn]) -> f32 {
        let step = |w: &[Turn]| (w[1].at.0 - w[0].at.0).hypot(w[1].at.1 - w[0].at.1);
        turns.windows(2).map(step).fold(0.0, f32::max)
    }

    /// The layout and the cue ball's place that `balls` leaves at rest.
    fn picture(balls: Balls) -> Option<(u8, Position)> {
        let next = (balls.layout + 1) % LAYOUTS;
        match balls.roll {
            Roll::Before => Some((balls.layout, balls.from)),
            Roll::After => Some((next, balls.to)),
            Roll::Contact => None,
        }
    }

    use crate::scene::props::pool::balls::Balls;

    /// The pictures `turns` show of the table at rest, in order, with
    /// repeats dropped.
    fn pictures(turns: &[Turn]) -> Vec<(u8, Position)> {
        let mut shown: Vec<_> = turns
            .iter()
            .filter_map(|t| t.balls.and_then(picture))
            .collect();
        shown.dedup();
        shown
    }

    /// Asserts the table moves on one shot at a time.
    fn assert_advances(pictures: Vec<(u8, Position)>, context: &str) {
        let advances = |w: &[(u8, Position)]| w[1].0 == (w[0].0 + 1) % LAYOUTS;
        assert!(pictures.windows(2).all(advances), "{context}: {pictures:?}");
    }

    #[test]
    fn a_player_joined_by_a_newcomer_finishes_its_shot_and_the_pair_begins_from_its_balls() {
        for seed in 0..6 {
            for joined in 40..40 + SHOT {
                let older = solo(seed, 0, Player::First);
                let newer = solo(seed + 100, joined, Player::Second);
                let [mine, theirs] =
                    join((older, Player::First), (newer, Player::Second), 9, joined);
                let first = path(&older, &mine, Player::First, joined, 3 * SHOT);
                let second = path(&newer, &theirs, Player::Second, joined, 3 * SHOT);
                let context = format!("seed {seed} joined {joined}");

                assert!(longest_step(&first) < 0.2, "first, {context}");
                assert!(longest_step(&second) < 0.2, "second, {context}");
                assert_eq!(theirs.lead, None);
                assert_advances(pictures(&first), &context);
                let met = (2 * BEAT_MS).div_ceil(FRAME_MS) as usize;
                let both = first.iter().zip(&second).skip(met);
                let balls = both.filter_map(|(a, b)| Some((a.balls?, b.balls?)));
                assert!(balls.into_iter().all(|(a, b)| a == b), "{context}");
            }
        }
    }

    #[test]
    fn a_newcomer_joining_a_carried_game_never_comes_within_half_a_tile_of_its_player() {
        for (me, new) in [
            (Player::First, Player::Second),
            (Player::Second, Player::First),
        ] {
            for seed in 0..8 {
                let older = solo(seed, 0, me.other());
                let first = solo(seed + 50, 40, me);
                let [_, pair] = join((older, me.other()), (first, me), seed, 40);
                for left in (60..60 + 2 * SHOT).step_by(2) {
                    let carried = part(pair, me, left);
                    for joined in (left..left + SHOT).step_by(2) {
                        if carried.leading(joined) {
                            continue;
                        }
                        let newer = solo(seed + 100, joined, new);
                        let [mine, theirs] = join((carried, me), (newer, new), seed, joined);
                        let first = path(&carried, &mine, me, joined, 4 * SHOT);
                        let second = path(&newer, &theirs, new, joined, 4 * SHOT);
                        let met = (2 * BEAT_MS).div_ceil(FRAME_MS) as usize;
                        let nearest = first
                            .iter()
                            .zip(&second)
                            .skip(met)
                            .map(|(a, b)| (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1))
                            .fold(f32::MAX, f32::min);

                        assert!(
                            nearest > 0.5,
                            "{me:?} seed {seed} left {left} joined {joined}: {nearest}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_joined_pair_never_comes_within_half_a_tile_of_each_other() {
        for (old, new) in [
            (Player::First, Player::Second),
            (Player::Second, Player::First),
        ] {
            for seed in 0..25 {
                for joined in 40..40 + 2 * SHOT {
                    let older = solo(seed, 0, old);
                    let newer = solo(seed + 100, joined, new);
                    let [mine, theirs] = join((older, old), (newer, new), seed, joined);
                    let first = path(&older, &mine, old, joined, 6 * SHOT);
                    let second = path(&newer, &theirs, new, joined, 6 * SHOT);
                    let met = (2 * BEAT_MS).div_ceil(FRAME_MS) as usize;
                    let nearest = first
                        .iter()
                        .zip(&second)
                        .skip(met)
                        .map(|(a, b)| (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1))
                        .fold(f32::MAX, f32::min);

                    assert!(
                        nearest > 0.5,
                        "{old:?} seed {seed} joined {joined}: {nearest}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_player_whose_partner_leaves_finishes_its_shot_then_practises_alone_from_where_it_stands() {
        for seed in 0..6 {
            let pair = |openings: [Position; 2]| {
                let openings = openings.map(Stand::Shooting);
                Game {
                    seed,
                    mode: Mode::Playing {
                        openings,
                        keeper: Player::First,
                    },
                    begins: 0,
                    first: 0,
                    first_spot: None,
                }
            };
            let both = pair([Player::First, Player::Second].map(Player::place));
            for left in 0..3 * SHOT + 12 {
                for me in [Player::First, Player::Second] {
                    let before = Course::new(both);
                    let after = part(before, me, left);
                    let turns = path(&before, &after, me, left, 3 * SHOT);
                    let context = format!("seed {seed} {me:?} left {left}");

                    assert!(longest_step(&turns) < 0.2, "{context}");
                    assert_advances(pictures(&turns), &context);
                }
            }
        }
    }
}
