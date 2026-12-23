//! A bout of sparring as it plays, worked out from the beat alone.
//!
//! A bout is a run of exchanges of `EXCHANGE` beats. In each, one fighter
//! attacks and the other either parries or takes the hit, and both start and
//! end standing at their places. Every fourth exchange opens with a salute.

use crate::scene::acts::mix;
use crate::scene::theme::dungeon::sparring::moves::Move;

/// How many beats one exchange takes.
pub const EXCHANGE: u64 = 8;

/// The beat of an exchange the attacker's blade lands on.
pub const STRIKE: u64 = 3;

/// How far both fighters have stepped in as the strike starts, together, in tiles.
#[cfg(test)]
pub const CLOSE: f32 = 1.7;

/// How many exchanges make a round, which opens with a salute.
const ROUND: u64 = 4;

/// A fighter's end of the ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fighter {
    /// The fighter at the fixture's lower-numbered place.
    First,
    Second,
}

/// Whether a bout has two fighters to play it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bout {
    /// A fighter with nobody to spar stands with its sword at its side.
    Alone,

    /// Two fighters, who share `shared` to play, whose first exchange starts
    /// on the beat `begins`. They stand ready until then.
    Playing { shared: u64, begins: u64 },
}

/// How an exchange ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Parried,
    Hit,
}

/// What a fighter does on one beat: its move and the frame of it, and how
/// far it has stepped in from its place at the start and the end of the beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub mv: Move,
    pub frame: u8,
    pub from: f32,
    pub to: f32,

    /// How the exchange ends, on the beat the attacker's blade lands.
    pub landing: Option<Outcome>,
}

/// Who attacks in exchange `n` of the bout sharing `shared`, and how it ends.
pub fn exchange(shared: u64, n: u64) -> (Fighter, Outcome) {
    let roll = mix(shared ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let attacker = match roll.is_multiple_of(2) {
        true => Fighter::First,
        false => Fighter::Second,
    };
    let outcome = match (roll >> 1) % 3 {
        0 => Outcome::Hit,
        _ => Outcome::Parried,
    };
    (attacker, outcome)
}

/// How far the attacker has stepped in at the start of each beat of an
/// exchange, and at its end.
const ATTACK: [f32; 9] = [0.0, 0.45, 0.8, 0.95, 1.0, 1.0, 0.75, 0.3, 0.0];
const ATTACK_HIT: [f32; 9] = [0.0, 0.45, 0.8, 0.95, 1.0, 1.0, 0.85, 0.35, 0.0];

/// The same for the defender, who steps back at once when hit.
const DEFEND: [f32; 9] = [0.0, 0.4, 0.65, 0.75, 0.75, 0.7, 0.4, 0.15, 0.0];
const DEFEND_HIT: [f32; 9] = [0.0, 0.4, 0.65, 0.75, 0.45, 0.3, 0.15, 0.05, 0.0];

/// What the player at `me` does on beat `at` of exchange `n` of the bout
/// sharing `shared`.
pub fn step(shared: u64, me: Fighter, n: u64, at: u64) -> Step {
    let (attacker, outcome) = exchange(shared, n);
    let attacking = me == attacker;
    let opening = n.is_multiple_of(ROUND);
    let (mv, frame) = match (attacking, outcome, at) {
        (_, _, 0 | 1) if opening => (Move::Salute, at as u8),
        (_, _, 0 | 1) => (Move::Guard, 0),
        (true, _, 2..=4) => (Move::Swing, (at - 2) as u8),
        (true, Outcome::Hit, 5 | 6) => (Move::Cheer, (at - 5) as u8),
        (false, Outcome::Parried, 2..=4) => (Move::Block, (at - 2).min(1) as u8),
        (false, Outcome::Hit, 3..=5) => (Move::Hurt, (at - 3) as u8),
        _ => (Move::Guard, 0),
    };
    let course = match (attacking, outcome) {
        (true, Outcome::Parried) => &ATTACK,
        (true, Outcome::Hit) => &ATTACK_HIT,
        (false, Outcome::Parried) => &DEFEND,
        (false, Outcome::Hit) => &DEFEND_HIT,
    };
    let i = at as usize;
    Step {
        mv,
        frame,
        from: course[i],
        to: course[i + 1],
        landing: (attacking && at == STRIKE).then_some(outcome),
    }
}

/// What the player at `me` does on `beat` in `bout`, or `None` when it
/// stands with its sword at its side.
pub fn play(bout: Bout, me: Fighter, beat: u64) -> Option<Step> {
    match bout {
        Bout::Playing { shared, begins } if beat >= begins => {
            let since = beat - begins;
            Some(step(shared, me, since / EXCHANGE, since % EXCHANGE))
        }
        Bout::Playing { .. } | Bout::Alone => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHARED: u64 = 7;

    impl Fighter {
        fn other(self) -> Fighter {
            match self {
                Fighter::First => Fighter::Second,
                Fighter::Second => Fighter::First,
            }
        }
    }

    fn exchange_of(me: Fighter, n: u64) -> Vec<Step> {
        (0..EXCHANGE).map(|at| step(SHARED, me, n, at)).collect()
    }

    #[test]
    fn both_fighters_start_and_end_an_exchange_at_their_places_and_never_jump_between_beats() {
        for n in 0..40 {
            for me in [Fighter::First, Fighter::Second] {
                let steps = exchange_of(me, n);

                assert_eq!(steps[0].from, 0.0);
                assert_eq!(steps[7].to, 0.0);
                assert!(steps.windows(2).all(|w| w[0].to == w[1].from));
            }
        }
    }

    #[test]
    fn the_fighters_meet_on_the_strike_beat() {
        for n in 0..40 {
            let (attacker, _) = exchange(SHARED, n);
            let step = |me| step(SHARED, me, n, STRIKE);

            let together = step(attacker).from + step(attacker.other()).from;
            assert!((together - CLOSE).abs() < 1e-6, "{n}: {together}");
        }
    }

    #[test]
    fn the_attacker_swings_and_the_defender_blocks_or_reels() {
        let mut seen = [false; 2];
        for n in 0..40 {
            let (attacker, outcome) = exchange(SHARED, n);
            let swings: Vec<Move> = exchange_of(attacker, n)[2..5]
                .iter()
                .map(|s| s.mv)
                .collect();
            let defends: Vec<Move> = exchange_of(attacker.other(), n)
                .iter()
                .map(|s| s.mv)
                .collect();

            assert_eq!(swings, [Move::Swing; 3]);
            match outcome {
                Outcome::Parried => {
                    assert!(defends.contains(&Move::Block) && !defends.contains(&Move::Hurt));
                    seen[0] = true;
                }
                Outcome::Hit => {
                    assert!(defends.contains(&Move::Hurt) && !defends.contains(&Move::Block));
                    seen[1] = true;
                }
            }
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn a_round_opens_with_a_salute() {
        let first = |n| step(SHARED, Fighter::First, n, 0).mv;

        assert_eq!(
            [0, 1, 3, 4].map(first),
            [Move::Salute, Move::Guard, Move::Guard, Move::Salute]
        );
    }

    #[test]
    fn fighters_stand_at_their_sides_until_the_bout_begins() {
        let bout = Bout::Playing {
            shared: SHARED,
            begins: 10,
        };

        assert_eq!(play(bout, Fighter::First, 9), None);
        assert!(play(bout, Fighter::First, 10).is_some());
        assert_eq!(play(Bout::Alone, Fighter::First, 50), None);
    }
}
