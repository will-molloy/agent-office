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
pub(super) const BEAT_MS: u64 = 500;

/// The beats of a shot each step starts on. The shooter walks to its
/// position, then lines up, holds its aim and shoots, and the cue ball is
/// struck on `STRIKE`. From `SETTLE` the balls have come to rest and the
/// shooter steps away.
const LINE_UP: u64 = 6;
const AIM: u64 = 10;
const SHOOT: u64 = 12;
pub(super) const STRIKE: u64 = 14;
pub(super) const SETTLE: u64 = 16;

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
    pub(super) fn wing(self) -> Stand {
        match self {
            Player::First => Stand::Waiting(Wing::Left),
            Player::Second => Stand::Waiting(Wing::Right),
        }
    }
}

/// Who is playing at a table, and where they stand when the game begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// One player practising, shooting every shot, from the stand it begins
    /// at. Its walks go round `clear`, where the other player arrives.
    Practising { opening: Stand, clear: Position },

    /// Two players taking turns, the first player first. The openings are
    /// the first's and the second's stands. Before the game begins the
    /// `keeper` shows the balls the table already held.
    Playing {
        openings: [Stand; 2],
        keeper: Player,
    },
}

/// A game, which every player at its table works out the same. Its shots
/// are numbered from `first`, so the balls carry on from the game before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Game {
    /// Picks the positions and when players chalk.
    pub seed: u64,
    pub mode: Mode,

    /// The beat the game begins on. Its players stand at their openings
    /// until then.
    pub begins: u64,

    /// The number of its first shot, and where that shot is taken from when
    /// the table already holds the cue ball there.
    pub first: u64,
    pub first_spot: Option<Position>,
}

impl Game {
    /// `me` arrived at its place on the beat `arrived`, practising alone.
    pub fn practising(seed: u64, arrived: u64, me: Player) -> Game {
        Game {
            seed,
            mode: Mode::Practising {
                opening: Stand::Shooting(me.place()),
                clear: me.other().place(),
            },
            begins: arrived + 1,
            first: 0,
            first_spot: Some(me.place()),
        }
    }

    /// The beat its first shot begins on.
    pub(super) fn first_shot(self) -> u64 {
        match self.mode {
            Mode::Practising { .. } => self.begins,
            Mode::Playing { .. } => self.begins + OPEN,
        }
    }

    pub(super) fn opening(self, me: Player) -> Stand {
        match self.mode {
            Mode::Practising { opening, .. } => opening,
            Mode::Playing { openings, .. } => openings[me as usize],
        }
    }

    /// Whether `me` takes the game's `k`th shot, counting from its first.
    pub(super) fn shoots(self, k: u64, me: Player) -> bool {
        match self.mode {
            Mode::Practising { .. } => true,
            Mode::Playing { .. } => k.is_multiple_of(2) == (me == Player::First),
        }
    }

    /// Where shot number `n` is taken from. Apart from the first shot, which
    /// may be where the table already holds the cue ball, it is never a
    /// player's place, so a player that arrives or stays there is never stood on.
    pub(super) fn spot(self, n: u64) -> Position {
        let places = [Player::First, Player::Second].map(Player::place);
        let free = || POSITIONS.iter().filter(|p| !places.contains(p));
        match self.first_spot {
            Some(spot) if n == self.first => spot,
            _ => *free()
                .nth((self.roll(n, 0) % free().count() as u64) as usize)
                .expect("a free position"),
        }
    }

    /// Whether the player not shooting shot `n` chalks its cue, or a player
    /// practising alone does after the shot.
    fn chalks(self, n: u64) -> bool {
        self.roll(n, 1).is_multiple_of(2)
    }

    fn roll(self, n: u64, salt: u64) -> u64 {
        mix(self.seed ^ n.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt)
    }

    /// The balls before shot number `n`.
    fn balls(self, n: u64, roll: Roll) -> Balls {
        Balls {
            layout: (n % u64::from(LAYOUTS)) as u8,
            from: self.spot(n),
            to: self.spot(n + 1),
            roll,
        }
    }

    /// The balls it shows before it begins, if `me` shows any.
    fn held_balls(self, me: Player) -> Option<Balls> {
        let shows = match self.mode {
            Mode::Practising { .. } => true,
            Mode::Playing { keeper, .. } => keeper == me,
        };
        shows.then(|| self.balls(self.first, Roll::Before))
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

    /// What the table holds, when this player shows it.
    pub balls: Option<Balls>,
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
    let held = beat < game.begins;
    let opening = matches!(game.mode, Mode::Playing { .. }) && beat < first;
    let leg = match (held, opening) {
        (true, _) => Leg::stay(game.opening(me)),
        (false, true) => opening_leg(game, me),
        (false, false) => leg(game, me, k, b),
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
    let n = game.first + k;
    let (gesture, loop_starts) = match (held, game.shoots(k, me), b) {
        (true, ..) => (Gesture::Wait, 0),
        (_, true, LINE_UP..AIM) => (Gesture::LineUp, LINE_UP),
        (_, true, AIM..SHOOT) => (Gesture::Aim, AIM),
        (_, true, SHOOT..SETTLE) => (Gesture::Shoot, SHOOT),
        (_, true, SETTLE..) if practising && stride.is_none() && game.chalks(n) => {
            (Gesture::Chalk, SETTLE)
        }
        (_, false, LINE_UP..AIM) if game.chalks(n) => (Gesture::Chalk, LINE_UP),
        _ => (Gesture::Wait, 0),
    };
    let roll = match b {
        ..STRIKE => Roll::Before,
        STRIKE => Roll::Contact,
        _ => Roll::After,
    };
    let balls = match held {
        true => game.held_balls(me),
        false => Some(game.balls(n, roll)),
    };
    Turn {
        gesture,
        phase: ((4 - (first + k * SHOT + loop_starts) % 4) % 4) as u8,
        at,
        facing,
        stride,
        balls,
    }
}

/// The walk `me` is on before the first shot of two players: the second
/// goes to its end of the table while the first stands where it is.
fn opening_leg(game: Game, me: Player) -> Leg {
    let from = game.opening(me);
    match game.shoots(0, me) {
        true => Leg::stay(from),
        false => Leg {
            from,
            to: me.wing(),
            around: Some(game.opening(me.other())),
            start: game.begins,
        },
    }
}

/// The walk `me` is on, or has finished, `b` beats into shot `k` of the game.
fn leg(game: Game, me: Player, k: u64, b: u64) -> Leg {
    if !game.shoots(k, me) {
        return Leg::stay(me.wing());
    }
    let began = game.first_shot() + k * SHOT;
    let spot = Stand::Shooting(game.spot(game.first + k));
    let wing = me.other().wing();
    match (game.mode, k) {
        (Mode::Practising { clear, .. }, _) => {
            let came = match k {
                0 => game.opening(me),
                _ => Stand::Shooting(game.spot(game.first + k - 1)),
            };
            Leg {
                from: came,
                to: spot,
                around: Some(Stand::Shooting(clear)),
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
            from: game.opening(me),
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
        pair(seed, [Player::First, Player::Second].map(Player::place))
    }

    /// A game of two players that start at `openings`.
    fn pair(seed: u64, openings: [Position; 2]) -> Game {
        Game {
            seed,
            mode: Mode::Playing {
                openings: openings.map(Stand::Shooting),
                keeper: Player::First,
            },
            begins: 0,
            first: 0,
            first_spot: None,
        }
    }

    fn balls(turn: Turn) -> Balls {
        turn.balls.expect("shows the balls")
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
                    games.push(pair(seed, [a, b]));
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
            let stand = Stand::Shooting(balls(line_up).from);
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
            .map(|b| balls(on_beat(playing(3), Player::First, START + b)).roll)
            .collect();
        let first = balls(on_beat(playing(3), Player::First, START));
        let second = balls(on_beat(playing(3), Player::Second, START + SHOT));

        assert_eq!(rolls[..STRIKE as usize], [Roll::Before; STRIKE as usize]);
        assert_eq!(rolls[STRIKE as usize], Roll::Contact);
        assert_eq!(rolls[STRIKE as usize + 1..], [Roll::After; 5]);
        assert_eq!((first.layout, second.layout), (0, 1));
        assert_eq!(first.to, second.from);
    }

    #[test]
    fn players_walk_between_positions_without_jumping() {
        let practising = (0..8).map(|seed| Game::practising(seed, 0, Player::First));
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
