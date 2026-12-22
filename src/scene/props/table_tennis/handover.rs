//! How a table tennis player's course changes when a partner joins or leaves.

use crate::scene::course::{self, Lead};
use crate::scene::props::table_tennis::Gesture;
use crate::scene::props::table_tennis::game::{End, Game, POINT, play};

/// What a table tennis player follows.
pub type Course = course::Course<Game>;

/// How many beats a pair stands ready for after meeting, before the first serve.
const READY: u64 = 2;

/// The course of a player who has met a partner on the beat `joined`, the two
/// sharing `shared`.
pub fn join(shared: u64, joined: u64) -> Course {
    Course::new(Game::Playing {
        shared,
        begins: joined + READY,
    })
}

/// `course` for the player at end `me` after its partner left on the beat
/// `left`. A game that has begun plays on until the player is next holding
/// its paddle ready, so no ball vanishes in its hand or mid-serve.
pub fn part(course: Course, me: End, left: u64) -> Course {
    let game = match course.game {
        Game::Alone => return course,
        Game::Playing { begins, .. } if left < begins => {
            return Course {
                game: Game::Alone,
                ..course
            };
        }
        game @ Game::Playing { .. } => game,
    };
    let ready = |b: &u64| play(game, me, *b).is_none_or(|t| t.gesture == Gesture::Ready);
    let until = (left..left + POINT).find(ready).unwrap_or(left + POINT);
    Course {
        lead: Some(Lead { game, until }),
        game: Game::Alone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHARED: u64 = 7;

    fn gestures(course: Course, me: End, beats: std::ops::Range<u64>) -> Vec<Option<Gesture>> {
        let turn = |b| play(course.at(b), me, b).map(|t| t.gesture);
        beats.map(turn).collect()
    }

    #[test]
    fn a_pair_stands_ready_then_one_of_them_serves() {
        let course = join(SHARED, 10);
        let [first, second] = [End::First, End::Second].map(|me| gestures(course, me, 10..16));

        assert_eq!(first[..2], [None, None]);
        assert_eq!(second[..2], [None, None]);
        let serves = |g: &[Option<Gesture>]| g[2..].starts_with(&[Some(Gesture::Serve)]);
        assert_ne!(serves(&first), serves(&second));
    }

    #[test]
    fn a_player_whose_partner_leaves_mid_fetch_finishes_it_then_stands_ready() {
        let game = Game::Playing {
            shared: SHARED,
            begins: 0,
        };
        let fetching =
            |b: u64| play(game, End::First, b).map(|t| t.gesture) == Some(Gesture::Fetch);
        let left = (0..POINT * 4).find(|&b| fetching(b)).expect("a fetch");
        let course = part(Course::new(game), End::First, left);

        let until = course.lead.expect("finishing").until;
        assert!((left..until).all(fetching));
        assert_eq!(play(course.at(until), End::First, until), None);
    }

    #[test]
    fn a_pair_that_leaves_before_its_first_serve_never_plays() {
        let course = part(join(SHARED, 10), End::First, 11);

        assert_eq!(course, Course::new(Game::Alone));
    }
}
