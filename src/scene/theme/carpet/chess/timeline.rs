//! What each player of a chess game does on each beat, worked out from the
//! beat alone.
//!
//! The game runs in slots of `SLOT` beats from the beat it begins on, one
//! ply to a slot. The player to move thinks for the first beats, then reaches
//! over the piece, lifts it, carries it over the board, sets it down and draws
//! the hand back. The other player watches. After the mate the pair rest for
//! a slot before the game starts again.

use super::board::{Board, GAME, Kind, PLIES, Side, Square, mover};
use crate::scene::course::{self, Lead};

/// How many beats one ply takes.
pub const SLOT: u64 = 10;

/// How many slots the game runs for before it starts again.
const SLOTS: u64 = PLIES as u64 + 1;

/// How many beats the mover thinks for before it reaches out.
const THINKING: u64 = 4;

/// How many beats a pair stands ready for after meeting, before the first move.
const READY: u64 = 2;

/// A point over the board, as fractional `(file, rank)` squares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot(pub f32, pub f32);

impl Spot {
    fn of((file, rank): Square) -> Spot {
        Spot(f32::from(file), f32::from(rank))
    }

    fn middle(self, other: Spot) -> Spot {
        Spot((self.0 + other.0) / 2.0, (self.1 + other.1) / 2.0)
    }
}

/// What a player's body does on one beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Weighs the position with a hand to the chin.
    Think,

    /// Looks on while the other player moves.
    Watch,

    /// An empty hand over a piece it is about to take.
    Hover(Spot),

    /// The hand closes on the piece of `Kind`.
    Grasp(Kind, Spot),

    /// The hand lifts the piece over the board.
    Carry(Kind, Spot),

    /// The hand sets the piece down.
    Set(Kind, Spot),

    /// The hand lets go and rises.
    Release(Spot),
}

/// How far a move has gone, which says what the board shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Step {
    /// Every piece is on its square.
    Rest,

    /// The mover holds its piece.
    Lifted,

    /// The mover holds its piece over the square it takes, whose piece has
    /// gone from the board.
    Taken,
}

/// What the board shows: the position after `plies` plies, and how far the
/// next move has gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scene {
    pub plies: u8,
    pub step: Step,
}

impl Scene {
    pub const START: Scene = Scene {
        plies: 0,
        step: Step::Rest,
    };
}

/// What one player does and what the board shows on one beat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub act: Act,
    pub scene: Scene,
}

/// What the player on `side` does `beats` beats into the game.
pub fn play(side: Side, beats: u64) -> Beat {
    let (slot, at) = ((beats / SLOT) % SLOTS, beats % SLOT);
    let ply = slot as usize;
    if ply >= PLIES {
        return Beat {
            act: Act::Watch,
            scene: Scene {
                plies: PLIES as u8,
                step: Step::Rest,
            },
        };
    }
    let mv = GAME[ply];
    let (from, to) = (Spot::of(mv.from), Spot::of(mv.to));
    let piece = Board::after(ply)
        .at(mv.from)
        .expect("a move starts on a piece");
    let (plies, step) = match at {
        0..=4 => (ply, Step::Rest),
        5 | 6 => (ply, Step::Lifted),
        7 | 8 => (ply, Step::Taken),
        _ => (ply + 1, Step::Rest),
    };
    let act = match (mover(ply) == side, at) {
        (false, _) => Act::Watch,
        (true, 0..THINKING) => Act::Think,
        (true, 4) => Act::Hover(from),
        (true, 5) => Act::Grasp(piece.kind, from),
        (true, 6) => Act::Carry(piece.kind, from.middle(to)),
        (true, 7) => Act::Carry(piece.kind, to),
        (true, 8) => Act::Set(piece.kind, to),
        (true, _) => Act::Release(to),
    };
    Beat {
        act,
        scene: Scene {
            plies: plies as u8,
            step,
        },
    }
}

/// Whether a table's player has a game to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Match {
    /// A player with nobody to play stands holding a piece.
    Alone,

    /// Two players, who play from the beat `begins`. They stand ready until
    /// then.
    Playing { begins: u64 },
}

/// What a player follows.
pub type Course = course::Course<Match>;

/// What the player on `side` does on `beat` in `game`, or `None` when it
/// stands holding a piece.
pub fn turn(game: Match, side: Side, beat: u64) -> Option<Beat> {
    match game {
        Match::Playing { begins } if beat >= begins => Some(play(side, beat - begins)),
        Match::Playing { .. } | Match::Alone => None,
    }
}

/// The course of a player who has met a partner on the beat `joined`.
pub fn join(joined: u64) -> Course {
    Course::new(Match::Playing {
        begins: joined + READY,
    })
}

/// `course` after the partner left on the beat `left`. A game that has begun
/// plays on until the slot's move is done, so no piece vanishes from a hand.
pub fn part(course: Course, left: u64) -> Course {
    let begins = match course.game {
        Match::Alone => return course,
        Match::Playing { begins } if left < begins => {
            return Course {
                game: Match::Alone,
                ..course
            };
        }
        Match::Playing { begins } => begins,
    };
    let until = begins + ((left - begins) / SLOT + 1) * SLOT;
    Course {
        lead: Some(Lead {
            game: Match::Playing { begins },
            until,
        }),
        game: Match::Alone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot_of(ply: u64, side: Side) -> Vec<Act> {
        (0..SLOT).map(|b| play(side, ply * SLOT + b).act).collect()
    }

    #[test]
    fn the_player_to_move_thinks_then_reaches_lifts_carries_sets_down_and_lets_go() {
        let acts = slot_of(0, Side::White);

        let (e2, e4) = (Spot(4.0, 1.0), Spot(4.0, 3.0));
        let pawn = Kind::Pawn;
        let expected = [
            Act::Think,
            Act::Think,
            Act::Think,
            Act::Think,
            Act::Hover(e2),
            Act::Grasp(pawn, e2),
            Act::Carry(pawn, Spot(4.0, 2.0)),
            Act::Carry(pawn, e4),
            Act::Set(pawn, e4),
            Act::Release(e4),
        ];
        assert_eq!(acts, expected);
    }

    #[test]
    fn the_other_player_watches_the_whole_move() {
        assert_eq!(slot_of(0, Side::Black), [Act::Watch; 10]);
        assert_eq!(slot_of(1, Side::White), [Act::Watch; 10]);
    }

    #[test]
    fn the_board_shows_the_piece_lifted_and_a_taken_piece_gone_until_it_is_set_down() {
        let scenes: Vec<Scene> = (0..SLOT)
            .map(|b| play(Side::White, 6 * SLOT + b).scene)
            .collect();

        let at = |plies, step| Scene { plies, step };
        assert_eq!(scenes[4], at(6, Step::Rest));
        assert_eq!(scenes[5], at(6, Step::Lifted));
        assert_eq!(scenes[7], at(6, Step::Taken));
        assert_eq!(scenes[8], at(6, Step::Taken));
        assert_eq!(scenes[9], at(7, Step::Rest));
    }

    #[test]
    fn the_players_rest_after_the_mate_then_start_again() {
        let rest = play(Side::White, PLIES as u64 * SLOT + 3);
        let again = play(Side::White, SLOTS * SLOT);

        assert_eq!(rest.act, Act::Watch);
        assert_eq!(
            rest.scene,
            Scene {
                plies: PLIES as u8,
                step: Step::Rest
            }
        );
        assert_eq!(again.scene, Scene::START);
    }

    #[test]
    fn the_black_player_moves_in_the_second_slot() {
        let acts = slot_of(1, Side::Black);

        let (e7, e5) = (Spot(4.0, 6.0), Spot(4.0, 4.0));
        assert_eq!(acts[4], Act::Hover(e7));
        assert_eq!(acts[8], Act::Set(Kind::Pawn, e5));
    }

    #[test]
    fn a_pair_stands_ready_before_its_first_move() {
        let course = join(10);

        assert_eq!(turn(course.at(11), Side::White, 11), None);
        assert!(turn(course.at(12), Side::White, 12).is_some());
    }

    #[test]
    fn a_pair_that_leaves_before_its_first_move_never_plays() {
        assert_eq!(part(join(10), 11), Course::new(Match::Alone));
    }

    #[test]
    fn a_player_whose_partner_leaves_finishes_the_move_in_hand() {
        let course = part(join(0), 2 + 2 * SLOT + 6);

        let until = course.lead.expect("finishing").until;
        assert_eq!(until, 2 + 3 * SLOT);
        assert!(turn(course.at(until - 1), Side::White, until - 1).is_some());
        assert_eq!(turn(course.at(until), Side::White, until), None);
    }
}
