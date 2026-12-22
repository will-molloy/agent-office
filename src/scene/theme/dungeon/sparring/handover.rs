//! How a fighter's course changes when a sparring partner joins or leaves.

use crate::scene::course::{self, Lead};
use crate::scene::theme::dungeon::sparring::bout::{Bout, EXCHANGE};

/// What a fighter follows.
pub type Course = course::Course<Bout>;

/// How many beats a pair stands ready for after meeting, before the first exchange.
const READY: u64 = 2;

/// The course of a fighter who has met a partner on the beat `joined`, the
/// two sharing `shared`.
pub fn join(shared: u64, joined: u64) -> Course {
    Course::new(Bout::Playing {
        shared,
        begins: joined + READY,
    })
}

/// `course` after the partner left on the beat `left`. An exchange that has
/// begun plays on to its end, where the fighter stands at its place, so
/// nobody is left fighting the air or jumps back to its place.
pub fn part(course: Course, left: u64) -> Course {
    let Bout::Playing { begins, .. } = course.game else {
        return course;
    };
    if left < begins {
        return Course {
            game: Bout::Alone,
            ..course
        };
    }
    let until = begins + (left - begins).div_ceil(EXCHANGE) * EXCHANGE;
    let lead = Lead {
        game: course.game,
        until,
    };
    Course {
        lead: Some(lead),
        game: Bout::Alone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::theme::dungeon::sparring::bout::{Fighter, play};

    #[test]
    fn a_pair_stands_ready_before_its_first_exchange() {
        let course = join(7, 10);

        assert_eq!(play(course.at(11), Fighter::First, 11), None);
        assert!(play(course.at(12), Fighter::First, 12).is_some());
    }

    #[test]
    fn a_fighter_whose_partner_leaves_mid_exchange_finishes_it_at_its_place() {
        let course = part(join(7, 10), 15);

        let until = course.lead.expect("finishing").until;
        assert_eq!(until, 12 + EXCHANGE);
        assert!(course.leading(until - 1));
        assert_eq!(course.at(until), Bout::Alone);
    }

    #[test]
    fn a_pair_that_leaves_before_its_first_exchange_never_plays() {
        assert_eq!(part(join(7, 10), 11), Course::new(Bout::Alone));
    }
}
