//! What a basketball player follows, and how it changes when a partner
//! joins or leaves.
//!
//! A player alone shoots from its place. When a partner arrives, the player
//! finishes its cycle, with the ball back in its hands, and the pair begins
//! from there. When a partner leaves, the player walks back to its place
//! with the ball and goes on alone.

use std::time::Duration;

use crate::scene::acts::mix;
use crate::scene::course::{self, Lead};

use super::court::Pt;
use super::flight::Ball;
use super::play::{self, Player, SHOT, Who};

/// What a basketball player follows.
pub type Course = course::Course<Game>;

/// A game a player takes part in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    /// A player shooting alone from its place. Its cycle begins on the beat
    /// `begins`, after a walk back from `from`, in sixty-fourths of a tile
    /// from the court's back-middle, when it comes from elsewhere.
    Solo {
        me: Who,
        begins: u64,
        from: Option<(i16, i16)>,
    },

    /// Two players, who share `shared` to play, taking turns to shoot from
    /// the beat `begins`, the `opener` first. They stand ready until then.
    Pair {
        shared: u64,
        begins: u64,
        opener: Who,
    },
}

/// What a player does at one moment, and where the ball is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub player: Player,
    pub ball: Ball,

    /// The beat the player's gesture's loop starts counting frames from.
    pub origin: u64,
}

const SIXTY_FOURTH: f32 = 64.0;

fn place(me: Who) -> Pt {
    me.place()
}

fn quantised((x, y): Pt) -> (i16, i16) {
    let q = |v: f32| (v * SIXTY_FOURTH).round() as i16;
    (q(x), q(y))
}

fn walked_from((x, y): (i16, i16)) -> Pt {
    (f32::from(x) / SIXTY_FOURTH, f32::from(y) / SIXTY_FOURTH)
}

/// How many beats a solo player's walk back takes.
fn lead(me: Who, from: Option<(i16, i16)>) -> u64 {
    from.map_or(0, |f| play::back_beats(place(me), walked_from(f)))
}

/// The beat on which `beats` beats after `begins` falls, as a number.
fn beats_since(now: Duration, begins: u64) -> f32 {
    (now.as_millis() as f64 / 500.0 - begins as f64) as f32
}

/// What `me` does at `now` in `game`, or `None` while a pair stands ready.
pub fn play(game: Game, me: Who, now: Duration) -> Option<Turn> {
    match game {
        Game::Pair {
            shared,
            begins,
            opener,
        } => {
            let t = beats_since(now, begins);
            (t >= 0.0).then(|| Turn {
                player: play::pair(shared, opener, me, t),
                ball: play::pair_ball(shared, opener, t),
                origin: begins,
            })
        }
        Game::Solo { begins, from, .. } => {
            let t = beats_since(now, begins).max(0.0);
            let walk = lead(me, from);
            match from {
                Some(f) if t < walk as f32 => {
                    let (player, ball) = play::back(place(me), walked_from(f), t);
                    Some(Turn {
                        player,
                        ball,
                        origin: begins,
                    })
                }
                _ => {
                    let seed = mix(begins ^ (me.index() as u64) << 40);
                    let (player, ball) = play::solo(seed, place(me), t - walk as f32);
                    Some(Turn {
                        player,
                        ball,
                        origin: begins + walk,
                    })
                }
            }
        }
    }
}

/// The first beat from `beat` on that a player in `game` starts a cycle with the ball in its hands.
fn rests(game: Game, beat: u64) -> u64 {
    match game {
        Game::Pair { begins, .. } => beat.max(begins),
        Game::Solo { me, begins, from } => {
            let first = begins + lead(me, from);
            match beat.saturating_sub(first) {
                0 => first,
                later => first + (later as f32 / SHOT).ceil() as u64 * SHOT as u64,
            }
        }
    }
}

/// The courses of the older and newer player after they met on the beat `joined`,
/// sharing `shared`. Each finishes its cycle, and the pair begins once both stand
/// ready, the older player with the ball.
pub fn join(older: (Course, Who), newer: (Course, Who), shared: u64, joined: u64) -> [Course; 2] {
    let until = |(course, _): (Course, Who)| rests(course.at(joined), joined + 1);
    let begins = until(older).max(until(newer));
    let pair = Game::Pair {
        shared,
        begins,
        opener: older.1,
    };
    let course = |side: (Course, Who)| {
        let ends = until(side);
        Course {
            lead: (ends > joined + 1).then_some(Lead {
                game: side.0.at(joined),
                until: ends,
            }),
            game: pair,
        }
    };
    [course(older), course(newer)]
}

/// `course` for the player `me` after its partner left on the beat `left`. A pair
/// that has begun plays on for a beat, and then the player walks back to its
/// place from wherever that leaves it.
pub fn part(course: Course, me: Who, left: u64) -> Course {
    let Game::Pair {
        shared,
        begins,
        opener,
    } = course.game
    else {
        return course;
    };
    if let Some(lead) = course.lead.filter(|l| left < l.until) {
        return Course::new(lead.game);
    }
    let solo = |begins, from| Game::Solo { me, begins, from };
    if left < begins {
        return Course::new(solo(left, None));
    }
    let until = left + 1;
    let at = play::pair(shared, opener, me, (until - begins) as f32).at;
    Course {
        lead: Some(Lead {
            game: course.game,
            until,
        }),
        game: solo(until, Some(quantised(at))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(game: Game, me: Who, ms: u64) -> Pt {
        play(game, me, Duration::from_millis(ms))
            .expect("playing")
            .player
            .at
    }

    #[test]
    fn a_pair_begins_when_both_players_have_finished_their_cycle() {
        let solo = |me| {
            Course::new(Game::Solo {
                me,
                begins: 0,
                from: None,
            })
        };
        let [older, newer] = join(
            (solo(Who::First), Who::First),
            (solo(Who::Second), Who::Second),
            7,
            5,
        );

        let Game::Pair { begins, opener, .. } = older.game else {
            panic!("a pair");
        };
        assert_eq!((begins, opener), (16, Who::First));
        assert_eq!(newer.lead.map(|l| l.until), Some(16));
        assert_eq!(
            older.at(10),
            Game::Solo {
                me: Who::First,
                begins: 0,
                from: None
            }
        );
        assert_eq!(older.at(16), older.game);
    }

    #[test]
    fn a_player_whose_partner_leaves_walks_on_from_where_it_stands() {
        let pair = Game::Pair {
            shared: 3,
            begins: 0,
            opener: Who::First,
        };
        let left = 30;
        let course = part(Course::new(pair), Who::Second, left);

        let before = at(course.at(left), Who::Second, (left + 1) * 500 - 1);
        let after = at(course.at(left + 1), Who::Second, (left + 1) * 500 + 1);
        assert!((before.0 - after.0).hypot(before.1 - after.1) < 0.02);
    }
}
