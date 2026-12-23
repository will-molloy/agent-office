//! A game of table tennis as it plays, worked out from the beat alone.
//!
//! The game runs in points of `POINT` beats from the beat it begins on. A
//! point is a serve, a rally of two to six returns at one hit every two
//! beats, a miss, a pause while the player who missed fetches the ball, and a
//! rest before the next point. The player who missed serves the next point.

use crate::scene::acts::mix;
use crate::scene::props::table_tennis::Gesture;

/// How many beats one point takes, whatever its rally.
pub const POINT: u64 = 24;

/// How many returns after the serve a rally holds, by who misses: the
/// server after an odd number, the receiver after an even one.
const ODD_RALLIES: [u64; 2] = [3, 5];
const EVEN_RALLIES: [u64; 3] = [2, 4, 6];

/// The beat of a point the serve strikes on.
const STRIKE: u64 = 3;

/// A player's end of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum End {
    /// The end of the fixture's lower-numbered place.
    First,
    Second,
}

impl End {
    fn other(self) -> End {
        match self {
            End::First => End::Second,
            End::Second => End::First,
        }
    }
}

/// What a player does on one beat, and which frame of the gesture it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Turn {
    pub gesture: Gesture,
    pub frame: u8,
}

const fn turn(gesture: Gesture, frame: u8) -> Turn {
    Turn { gesture, frame }
}

/// Whether a table's player has a game to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    /// A player with nobody to play stands holding its paddle ready.
    Alone,

    /// Two players, who share `shared` to play, serving the first point on
    /// the beat `begins`. They stand ready until then.
    Playing { shared: u64, begins: u64 },
}

/// What the player at end `me` does on `beat` in `game`, or `None` when it
/// stands holding its paddle ready.
pub fn play(game: Game, me: End, beat: u64) -> Option<Turn> {
    match game {
        Game::Playing { shared, begins } if beat >= begins => {
            Some(point_of(shared, me, beat - begins))
        }
        Game::Playing { .. } | Game::Alone => None,
    }
}

/// What the player at end `me` does on `beat` of the game that two players
/// sharing `shared` play.
fn point_of(shared: u64, me: End, beat: u64) -> Turn {
    let point = beat / POINT;
    let roll = |point: u64| mix(shared ^ point.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let loser = |point: u64| match roll(point).is_multiple_of(2) {
        true => End::First,
        false => End::Second,
    };

    // The player who missed the last point serves. The server misses after
    // an odd number of returns, so the rally's length follows this point's loser.
    let (server, missed) = (loser(point.wrapping_sub(1)), loser(point));
    let lengths: &[u64] = match server == missed {
        true => &ODD_RALLIES,
        false => &EVEN_RALLIES,
    };
    let returns = lengths[((roll(point) >> 1) % lengths.len() as u64) as usize];
    at(me, server, returns, beat % POINT)
}

/// What the player at end `me` does `at` beats into a point served by
/// `server` that holds `returns` returns.
fn at(me: End, server: End, returns: u64, at: u64) -> Turn {
    let hitter = |k: u64| {
        if k.is_multiple_of(2) {
            server
        } else {
            server.other()
        }
    };
    let miss = STRIKE + 2 * (returns + 1);
    let missed = hitter(returns + 1);
    if at <= STRIKE && me == server {
        turn(Gesture::Serve, at as u8)
    } else if (STRIKE..miss).contains(&at) {
        let (k, flying) = ((at - STRIKE) / 2, (at - STRIKE) % 2 == 1);
        match me == hitter(k) {
            true => turn(Gesture::Hit, u8::from(flying)),
            false => turn(Gesture::Ready, 0),
        }
    } else if at == miss && me == missed {
        turn(Gesture::Miss, 0)
    } else if (miss + 1..miss + 5).contains(&at) && me == missed {
        turn(Gesture::Fetch, (at - miss - 1) as u8)
    } else {
        turn(Gesture::Ready, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Gesture::*;

    fn line(me: End, server: End, returns: u64) -> Vec<(Gesture, u8)> {
        (0..POINT)
            .map(|b| {
                let t = at(me, server, returns, b);
                (t.gesture, t.frame)
            })
            .collect()
    }

    #[test]
    fn a_point_serves_rallies_misses_fetches_and_rests() {
        let server = line(End::First, End::First, 2);
        let receiver = line(End::Second, End::First, 2);

        let mut expected = vec![(Serve, 0), (Serve, 1), (Serve, 2), (Serve, 3), (Hit, 1)];
        expected.extend([(Ready, 0), (Ready, 0), (Hit, 0), (Hit, 1)]);
        expected.extend([(Ready, 0); 15]);
        assert_eq!(server, expected);

        let mut expected = vec![(Ready, 0); 5];
        expected.extend([(Hit, 0), (Hit, 1), (Ready, 0), (Ready, 0)]);
        expected.extend([(Miss, 0), (Fetch, 0), (Fetch, 1), (Fetch, 2), (Fetch, 3)]);
        expected.extend([(Ready, 0); 10]);
        assert_eq!(receiver, expected);
    }

    #[test]
    fn the_server_misses_when_the_rally_has_an_odd_number_of_returns() {
        let server = line(End::First, End::First, 3);

        assert_eq!(server[3 + 2 * 4], (Miss, 0));
        assert_eq!(server[3 + 2 * 4 + 4], (Fetch, 3));
    }

    #[test]
    fn the_player_who_misses_serves_the_next_point_and_both_players_agree_on_the_rally() {
        let did = |point: u64, g| {
            [End::First, End::Second]
                .map(|me| (0..POINT).any(|b| point_of(7, me, point * POINT + b).gesture == g))
        };

        for point in 0..20 {
            let missed = did(point, Miss);
            assert!(missed == [true, false] || missed == [false, true]);
            assert_eq!(missed, did(point + 1, Serve));
        }
        for beat in 0..POINT * 4 {
            let hits = |me| point_of(7, me, beat).gesture == Hit;
            assert!(!(hits(End::First) && hits(End::Second)));
        }
    }
}
