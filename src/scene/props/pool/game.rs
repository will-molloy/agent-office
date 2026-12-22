//! A game of pool as it plays: where each player stands and what it does,
//! worked out from the clock alone.
//!
//! The game runs in shots of `SHOT` beats. The shooter walks to its position
//! for the shot, lines up, strikes and rests while the balls roll. Two
//! players shoot in turn, and the one waiting stands at its own end of the
//! table, chalking its cue now and then. A player practising alone shoots
//! every shot, and walks to a new position between shots.
//!
//! Only one player walks at a time, and never through the other, so two
//! players never overlap.

use std::time::Duration;

use crate::scene::acts::mix;
use crate::scene::layout::Facing;
use crate::scene::props::pool::Gesture;
use crate::scene::props::pool::balls::{Balls, LAYOUTS, Roll};
use crate::scene::props::pool::positions::{Along, Edge, POSITIONS, Position, Stand, Wing, route};
use crate::scene::route::Point;
use crate::scene::walk::Walk;

/// How many beats one shot takes.
pub const SHOT: u64 = 20;

/// How many beats two players take to settle before their first shot, while
/// the second walks to its end of the table.
const OPEN: u64 = 8;

/// How long a beat is, in milliseconds.
const BEAT_MS: u64 = 500;

/// The beats of a shot each step starts on. The shooter walks to its
/// position, then lines up, holds its aim and shoots, and the cue ball is
/// struck on `STRIKE`. From `SETTLE` the balls have come to rest and the
/// shooter steps away.
const LINE_UP: u64 = 6;
const AIM: u64 = 10;
const SHOOT: u64 = 12;
const STRIKE: u64 = 14;
const SETTLE: u64 = 16;

/// Which of a table's two players. The first stands at the lower-numbered place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    First,
    Second,
}

impl Player {
    /// The position its place is at, where it arrives.
    pub fn place(self) -> Position {
        match self {
            Player::First => Position::new(Edge::Front, Along::Right),
            Player::Second => Position::new(Edge::Back, Along::Left),
        }
    }

    pub fn other(self) -> Player {
        match self {
            Player::First => Player::Second,
            Player::Second => Player::First,
        }
    }

    /// The end it waits at while the other shoots.
    fn wing(self) -> Stand {
        match self {
            Player::First => Stand::Waiting(Wing::Left),
            Player::Second => Stand::Waiting(Wing::Right),
        }
    }
}

/// Who is playing at a table, and where they stand when the game begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// One player practising, shooting every shot.
    Practising { opening: Position },

    /// Two players taking turns, the first player first. The openings are
    /// the first's and the second's.
    Playing { openings: [Position; 2] },
}

/// A game, which every player at its table works out the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Game {
    /// Picks the positions and when players chalk.
    pub seed: u64,
    pub mode: Mode,

    /// The beat the game begins on.
    pub begins: u64,
}

impl Game {
    /// A player that arrived at `opening` on the beat `arrived`, practising alone.
    pub fn practising(seed: u64, arrived: u64, opening: Position) -> Game {
        Game {
            seed,
            mode: Mode::Practising { opening },
            begins: arrived + 1,
        }
    }

    /// The beat its first shot begins on.
    fn first_shot(self) -> u64 {
        match self.mode {
            Mode::Practising { .. } => self.begins,
            Mode::Playing { .. } => self.begins + OPEN,
        }
    }

    fn opening(self, me: Player) -> Position {
        match self.mode {
            Mode::Practising { opening } => opening,
            Mode::Playing { openings } => openings[me as usize],
        }
    }

    fn shoots(self, k: u64, me: Player) -> bool {
        match self.mode {
            Mode::Practising { .. } => true,
            Mode::Playing { .. } => k.is_multiple_of(2) == (me == Player::First),
        }
    }

    /// Where shot `k` is taken from. A practising player's first shot is
    /// from where it arrived.
    fn spot(self, k: u64) -> Position {
        match (self.mode, k) {
            (Mode::Practising { opening }, 0) => opening,
            _ => POSITIONS[(self.roll(k, 0) % POSITIONS.len() as u64) as usize],
        }
    }

    /// Whether the player not shooting `k` chalks its cue, or a player
    /// practising alone does after the shot.
    fn chalks(self, k: u64) -> bool {
        self.roll(k, 1).is_multiple_of(2)
    }

    fn roll(self, k: u64, salt: u64) -> u64 {
        mix(self.seed ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt)
    }

    /// Whether a practising player is standing at its position on `beat`
    /// rather than walking to it.
    pub fn settled(self, beat: u64) -> bool {
        beat.saturating_sub(self.begins) % SHOT >= LINE_UP
    }

    /// The position a practising player takes its shot from, or walks to,
    /// on `beat`.
    pub fn standing(self, beat: u64) -> Position {
        self.spot(beat.saturating_sub(self.begins) / SHOT)
    }
}

/// What a player does and where it is at one moment of a game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub gesture: Gesture,

    /// How many frames into the gesture's loop it is on beat 0.
    pub phase: u8,

    /// Its feet, in tiles.
    pub at: Point,
    pub facing: Facing,

    /// The frame of its walk cycle, when it is walking.
    pub stride: Option<u8>,

    /// What the table holds.
    pub balls: Balls,
}

/// A walk from one stand to another round a player standing at `around`,
/// setting off on a beat. The player stays put when the stands are the same.
struct Leg {
    from: Stand,
    to: Stand,
    around: Option<Stand>,
    start: u64,
}

impl Leg {
    fn stay(at: Stand) -> Leg {
        Leg {
            from: at,
            to: at,
            around: None,
            start: 0,
        }
    }
}

/// What `me` does at `now` in `game`, at a table whose middle is `centre`.
pub fn play(game: Game, me: Player, centre: Point, now: Duration) -> Turn {
    let beat = now.as_millis() as u64 / BEAT_MS;
    let first = game.first_shot();
    let since = beat.saturating_sub(first);
    let (k, b) = (since / SHOT, since % SHOT);
    let opening = matches!(game.mode, Mode::Playing { .. }) && beat < first;
    let leg = match opening {
        true => opening_leg(game, me),
        false => leg(game, me, k, b),
    };
    let walk = Walk {
        route: route(leg.from, leg.to, leg.around, centre),
        start: Duration::from_millis(leg.start * BEAT_MS),
    };
    let (at, facing, stride) = if leg.from == leg.to || walk.done(now) {
        let (x, y) = leg.to.offset();
        ((centre.0 + x, centre.1 + y), leg.to.facing(), None)
    } else {
        let (at, facing) = walk.at(now);
        (at, facing, Some(walk.frame(now)))
    };
    let practising = matches!(game.mode, Mode::Practising { .. });
    let (gesture, loop_starts) = match (game.shoots(k, me), b) {
        (true, LINE_UP..AIM) => (Gesture::LineUp, LINE_UP),
        (true, AIM..SHOOT) => (Gesture::Aim, AIM),
        (true, SHOOT..SETTLE) => (Gesture::Shoot, SHOOT),
        (true, SETTLE..) if practising && stride.is_none() && game.chalks(k) => {
            (Gesture::Chalk, SETTLE)
        }
        (false, LINE_UP..AIM) if game.chalks(k) => (Gesture::Chalk, LINE_UP),
        _ => (Gesture::Wait, 0),
    };
    let roll = match b {
        ..STRIKE => Roll::Before,
        STRIKE => Roll::Contact,
        _ => Roll::After,
    };
    Turn {
        gesture,
        phase: ((4 - (first + k * SHOT + loop_starts) % 4) % 4) as u8,
        at,
        facing,
        stride,
        balls: Balls {
            layout: (k % u64::from(LAYOUTS)) as u8,
            from: game.spot(k),
            to: game.spot(k + 1),
            roll,
        },
    }
}

/// The walk `me` is on before the first shot of two players: the second
/// goes to its end of the table while the first stands where it is.
fn opening_leg(game: Game, me: Player) -> Leg {
    let from = Stand::Shooting(game.opening(me));
    match game.shoots(0, me) {
        true => Leg::stay(from),
        false => Leg {
            from,
            to: me.wing(),
            around: Some(Stand::Shooting(game.opening(me.other()))),
            start: game.begins,
        },
    }
}

/// The walk `me` is on, or has finished, `b` beats into shot `k`.
fn leg(game: Game, me: Player, k: u64, b: u64) -> Leg {
    if !game.shoots(k, me) {
        return Leg::stay(me.wing());
    }
    let began = game.first_shot() + k * SHOT;
    let spot = Stand::Shooting(game.spot(k));
    let wing = me.other().wing();
    match (game.mode, k) {
        (Mode::Practising { .. }, _) => {
            let came = match k {
                0 => game.opening(me),
                _ => game.spot(k - 1),
            };
            Leg {
                from: Stand::Shooting(came),
                to: spot,
                around: None,
                start: began,
            }
        }
        (Mode::Playing { .. }, _) if b >= SETTLE => Leg {
            from: spot,
            to: me.wing(),
            around: Some(wing),
            start: began + SETTLE,
        },
        (Mode::Playing { .. }, 0) => Leg {
            from: Stand::Shooting(game.opening(me)),
            to: spot,
            around: Some(wing),
            start: began,
        },
        (Mode::Playing { .. }, _) => Leg {
            from: me.wing(),
            to: spot,
            around: Some(wing),
            start: began,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CENTRE: Point = (10.0, 20.0);

    /// The first beat of the first shot of two players.
    const START: u64 = OPEN;

    /// The interval between drawn frames, and how many cover ten shots.
    const FRAME_MS: u64 = 66;
    const STEPS: u64 = (OPEN + 10 * SHOT) * BEAT_MS / FRAME_MS;

    /// A game of two players that start at their places.
    fn playing(seed: u64) -> Game {
        let openings = [Player::First, Player::Second].map(Player::place);
        Game {
            seed,
            mode: Mode::Playing { openings },
            begins: 0,
        }
    }

    fn at(game: Game, me: Player, ms: u64) -> Turn {
        play(game, me, CENTRE, Duration::from_millis(ms))
    }

    fn on_beat(game: Game, me: Player, beat: u64) -> Turn {
        at(game, me, beat * BEAT_MS + BEAT_MS / 2)
    }

    /// Every game of two players, from each pair of starting positions.
    fn every_game() -> Vec<Game> {
        let mut games = Vec::new();
        for seed in 0..8 {
            for &a in &POSITIONS {
                for &b in POSITIONS.iter().filter(|&&b| b != a) {
                    let mode = Mode::Playing { openings: [a, b] };
                    games.push(Game {
                        seed,
                        mode,
                        begins: 0,
                    });
                }
            }
        }
        games
    }

    #[test]
    fn a_shot_walks_lines_up_holds_its_aim_strikes_and_steps_away() {
        use Gesture::*;
        let shooter = |k: u64, me| -> Vec<Gesture> {
            (0..SHOT)
                .map(|b| on_beat(playing(3), me, START + k * SHOT + b).gesture)
                .collect()
        };
        let shot = [
            vec![Wait; 6],
            vec![LineUp; 4],
            vec![Aim; 2],
            vec![Shoot; 4],
            vec![Wait; 4],
        ]
        .concat();

        assert_eq!(shooter(0, Player::First), shot);
        assert_eq!(shooter(1, Player::Second), shot);
    }

    #[test]
    fn the_waiting_player_chalks_while_the_shooter_lines_up_in_some_shots() {
        let waiting: Vec<Vec<Gesture>> = (0..20)
            .map(|k| {
                (LINE_UP..AIM)
                    .map(|b| on_beat(playing(3), Player::Second, START + k * 2 * SHOT + b).gesture)
                    .collect()
            })
            .collect();

        assert!(waiting.contains(&vec![Gesture::Chalk; 4]));
        assert!(waiting.contains(&vec![Gesture::Wait; 4]));
        assert!(
            waiting
                .iter()
                .all(|g| *g == [Gesture::Chalk; 4] || *g == [Gesture::Wait; 4])
        );
    }

    #[test]
    fn the_shooter_stands_at_its_position_facing_the_table_in_front_of_the_cue_ball() {
        let game = playing(3);
        for k in 0..12 {
            let (me, other) = match k % 2 {
                0 => (Player::First, Player::Second),
                _ => (Player::Second, Player::First),
            };
            let line_up = on_beat(game, me, START + k * SHOT + LINE_UP);
            let stand = Stand::Shooting(line_up.balls.from);
            let (x, y) = stand.offset();
            let (wing, _) = other.wing().offset();

            assert_eq!(line_up.at, (CENTRE.0 + x, CENTRE.1 + y));
            assert_eq!(line_up.facing, stand.facing());
            assert_eq!(
                on_beat(game, other, START + k * SHOT + LINE_UP).at,
                (CENTRE.0 + wing, CENTRE.1)
            );
        }
    }

    #[test]
    fn the_cue_ball_is_struck_on_the_strike_beat_then_rests_where_the_next_shot_is_taken_from() {
        let rolls: Vec<Roll> = (0..SHOT)
            .map(|b| on_beat(playing(3), Player::First, START + b).balls.roll)
            .collect();
        let first = on_beat(playing(3), Player::First, START).balls;
        let second = on_beat(playing(3), Player::Second, START + SHOT).balls;

        assert_eq!(rolls[..STRIKE as usize], [Roll::Before; STRIKE as usize]);
        assert_eq!(rolls[STRIKE as usize], Roll::Contact);
        assert_eq!(rolls[STRIKE as usize + 1..], [Roll::After; 5]);
        assert_eq!((first.layout, second.layout), (0, 1));
        assert_eq!(first.to, second.from);
    }

    #[test]
    fn players_walk_between_positions_without_jumping() {
        let practising = (0..8).map(|seed| Game::practising(seed, 0, Player::First.place()));
        for game in every_game().into_iter().chain(practising) {
            for me in [Player::First, Player::Second] {
                let path: Vec<Point> = (0..STEPS).map(|i| at(game, me, i * FRAME_MS).at).collect();
                let longest = path
                    .windows(2)
                    .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
                    .fold(0.0, f32::max);

                assert!(longest < 0.2, "{game:?} {me:?} jumped {longest} tiles");
            }
        }
    }

    #[test]
    fn a_walk_finishes_before_the_player_lines_up() {
        for game in every_game() {
            let settled = on_beat(game, Player::Second, START - 1);
            assert_eq!(settled.stride, None, "{game:?} opening");
            for k in 0..6 {
                let me = if k % 2 == 0 {
                    Player::First
                } else {
                    Player::Second
                };
                let turn = on_beat(game, me, START + k * SHOT + LINE_UP);

                assert_eq!(turn.stride, None, "{game:?} shot {k}");
            }
        }
    }

    #[test]
    fn players_keep_clear_of_each_other() {
        for game in every_game() {
            let nearest = (0..STEPS)
                .map(|i| {
                    let ms = i * FRAME_MS;
                    let (a, b) = (at(game, Player::First, ms), at(game, Player::Second, ms));
                    (a.at.0 - b.at.0).hypot(a.at.1 - b.at.1)
                })
                .fold(f32::MAX, f32::min);

            assert!(nearest > 0.5, "{game:?} came within {nearest} tiles");
        }
    }
}
