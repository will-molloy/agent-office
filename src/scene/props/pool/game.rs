//! A game of pool as it plays: whose shot it is, worked out from the beat alone.
//!
//! Even loops are shots and odd loops rests. Two players shoot in turn, the
//! one in front first, and the balls move on one layout a shot.

use crate::scene::acts::LOOP;
use crate::scene::props::pool::Gesture;
use crate::scene::props::pool::balls::{Balls, LAYOUTS};

/// A pool player's end of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum End {
    Front,
    Back,
}

/// Who is playing at a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Players {
    /// One player practising at its end.
    Practising(End),

    /// Two players taking turns, the one in front first.
    Playing,
}

/// One loop of a game, and whose shot it holds.
struct Loop {
    n: u64,
    shooting: bool,
    striker: End,
    next: End,
}

fn loop_at(players: Players, beat: u64) -> Loop {
    let k = beat / LOOP;
    let (n, shooting) = (k / 2, k.is_multiple_of(2));
    let end = |player: u64| match player.is_multiple_of(2) {
        true => End::Front,
        false => End::Back,
    };
    let (striker, next) = match players {
        Players::Playing => (end(n), end(n + 1)),
        Players::Practising(me) => (me, me),
    };
    Loop {
        n,
        shooting,
        striker,
        next,
    }
}

/// What the player at end `me` does in the loop `beat` falls in.
pub fn turn(players: Players, me: End, beat: u64) -> Gesture {
    let Loop {
        shooting,
        striker,
        next,
        ..
    } = loop_at(players, beat);
    match (shooting, players) {
        (true, _) if striker == me => Gesture::Shoot,
        (false, Players::Playing) if next == me => Gesture::LineUp,
        (false, Players::Practising(_)) => Gesture::Chalk,
        _ => Gesture::Wait,
    }
}

/// Where the table's balls are over the loop `beat` falls in.
pub fn balls(players: Players, beat: u64) -> Balls {
    let Loop {
        n,
        shooting,
        striker,
        next,
    } = loop_at(players, beat);
    Balls {
        layout: ((n + u64::from(!shooting)) % u64::from(LAYOUTS)) as u8,
        from: if shooting { striker } else { next },
        shot: shooting.then_some(next),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_players_shoot_in_turn_and_the_balls_move_on_each_shot() {
        let turns = |players, me| (0..4).map(|k| turn(players, me, k * 4)).collect::<Vec<_>>();
        let layouts: Vec<u8> = (0..4)
            .map(|k| balls(Players::Playing, k * 4).layout)
            .collect();

        use Gesture::*;
        assert_eq!(
            turns(Players::Playing, End::Front),
            [Shoot, Wait, Wait, LineUp]
        );
        assert_eq!(
            turns(Players::Playing, End::Back),
            [Wait, LineUp, Shoot, Wait]
        );
        assert_eq!(
            turns(Players::Practising(End::Back), End::Back),
            [Shoot, Chalk, Shoot, Chalk]
        );
        assert_eq!(layouts, [0, 1, 1, 2]);
    }
}
