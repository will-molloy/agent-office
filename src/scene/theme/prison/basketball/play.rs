//! A game of basketball as it plays, worked out from the clock alone.
//!
//! Time here is in beats, half a second each, since the game began. Two
//! players take turns shooting in shots of `SHOT` beats. The shooter picks up
//! the ball where the last shot ended and dribbles to a spot, the other player
//! comes out to guard it, and the shot goes up on beat 8. Then the guard
//! turns, runs under the hoop and picks the ball up to shoot the next shot.
//! A player with nobody to play shoots on its own from its place, and the
//! ball comes back to its feet.

use crate::scene::acts::mix;
use crate::scene::layout::Facing;

use super::court::{BALL_BESIDE, Pt, REBOUND_IN, REBOUND_OFF, RIM, SPOTS};
use super::flight::{self, Ball, Shot, offset};
use super::gestures::{CHEER, DEFEND, DRIBBLE, PICKUP, READY, SHOOT, WATCH};
use crate::scene::gesture::Gesture;

/// How many beats a shot takes, whoever plays it.
pub const SHOT: f32 = 16.0;

/// The beats of a shot the shooter shoots on, and lets go of the ball on.
const SHOOTS: f32 = 6.0;
const RELEASE: f32 = 8.0;

/// The beat the guard leaves the shooter, to go under the hoop, and the beat
/// the player under the hoop bends to pick the ball up.
const TURNS: f32 = 8.4;
const PICKS: f32 = 14.0;

/// How fast players walk, with and without the ball, in tiles per beat.
const DRIBBLING: f32 = 0.65;
const RUNNING: f32 = 1.1;

/// How far in front of the shooter the guard stands, in tiles.
const GUARDING: f32 = 0.8;

/// A player of a pair, the one at the first place or the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    First,
    Second,
}

impl Who {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn other(self) -> Who {
        match self {
            Who::First => Who::Second,
            Who::Second => Who::First,
        }
    }

    /// Where its place is.
    pub fn place(self) -> Pt {
        SPOTS[self.index()][0]
    }
}

/// What a player is doing, as the gesture that shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doing {
    pub gesture: Gesture,

    /// The beat since the game began that the gesture's first frame is on.
    pub starts: f32,
}

fn doing(gesture: Gesture) -> Doing {
    Doing {
        gesture,
        starts: 0.0,
    }
}

/// Where a player is and what it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub at: Pt,
    pub facing: Facing,

    /// The frame of its walk cycle, when it is walking.
    pub stride: Option<u8>,
    pub doing: Doing,
}

/// A walk in a straight line, setting off on a beat.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    from: Pt,
    to: Pt,
    start: f32,
    speed: f32,
}

fn heading(from: Pt, to: Pt) -> Facing {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    match (dx.abs() > dy.abs(), dx > 0.0, dy > 0.0) {
        (true, true, _) => Facing::Right,
        (true, false, _) => Facing::Left,
        (false, _, true) => Facing::Down,
        (false, _, false) => Facing::Up,
    }
}

impl Leg {
    fn length(self) -> f32 {
        (self.to.0 - self.from.0).hypot(self.to.1 - self.from.1)
    }

    /// The beat it arrives on.
    fn end(self) -> f32 {
        self.start + self.length() / self.speed
    }

    /// Where the walker is on beat `t`, and its stride while it walks.
    fn at(self, t: f32) -> (Pt, Option<u8>) {
        let walked = ((t - self.start) * self.speed).clamp(0.0, self.length());
        let s = match self.length() {
            l if l > 0.0 => walked / l,
            _ => 1.0,
        };
        let at = (
            self.from.0 + (self.to.0 - self.from.0) * s,
            self.from.1 + (self.to.1 - self.from.1) * s,
        );
        let walking = t > self.start && t < self.end();
        (at, walking.then(|| ((walked / 0.25) as u64 % 4) as u8))
    }

    fn facing(self) -> Facing {
        heading(self.from, self.to)
    }
}

/// The player at `leg`'s end of a walk that stands on at `then`.
fn walking(leg: Leg, t: f32, then: Facing, gesture: Gesture) -> Player {
    let (at, stride) = leg.at(t);
    let facing = if stride.is_some() { leg.facing() } else { then };
    Player {
        at,
        facing,
        stride,
        doing: doing(gesture),
    }
}

fn roll(seed: u64, k: u64, salt: u64) -> u64 {
    mix(seed ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ salt)
}

/// Where a guard stands to cover a shooter at `spot`: between it and the rim.
fn guard(spot: Pt) -> Pt {
    let (dx, dy) = (RIM.0 - spot.0, RIM.1 - spot.1);
    let length = dx.hypot(dy);
    let aside = if spot.0 < 0.0 { 0.35 } else { -0.35 };
    (
        spot.0 + dx / length * GUARDING + aside,
        spot.1 + dy / length * GUARDING,
    )
}

fn plus(a: Pt, b: Pt) -> Pt {
    (a.0 + b.0, a.1 + b.1)
}

/// Where the ball sits in a hand carried at `at`, facing `facing`.
fn hand(at: Pt, facing: Facing, z: f32) -> (f32, f32, f32) {
    let (x, y) = plus(at, offset(facing, 0.0, 0.3));
    (x, y, z)
}

/// How high a dribbled ball is, `t` beats into the dribble.
fn dribble(t: f32) -> f32 {
    let u = t.rem_euclid(1.0);
    flight::FLOOR + 0.8 * (1.0 - 2.0 * u).powi(2)
}

fn lerp3(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

/// Where a shooter at `at` lets the ball go, and holds it over its head just before.
fn lets_go(at: Pt) -> (f32, f32, f32) {
    let (x, y) = plus(at, offset(Facing::Up, 0.28, 0.02));
    (x, y, 1.52)
}

fn over_head(at: Pt) -> (f32, f32, f32) {
    let (x, y) = plus(at, offset(Facing::Up, 0.2, 0.0));
    (x, y, 1.42)
}

/// The ball in the shooter's hands from the end of its dribble to its release,
/// `t` beats into the shot, standing at `at`.
fn winding_up(at: Pt, t: f32) -> (f32, f32, f32) {
    let low = hand(at, Facing::Up, flight::FLOOR + 0.8);
    match t < SHOOTS + 1.0 {
        true => lerp3(low, over_head(at), t - SHOOTS),
        false => lerp3(over_head(at), lets_go(at), t - SHOOTS - 1.0),
    }
}

/// The ball resting by the feet of a player standing at `at`.
fn lying(stand: Pt) -> Pt {
    plus(stand, BALL_BESIDE)
}

/// The ball rising from the floor beside `stand` into the hand of the player who picked it up,
/// `u` of the way through.
fn lifted(stand: Pt, u: f32) -> (f32, f32, f32) {
    let lie = lying(stand);
    lerp3(
        (lie.0, lie.1, flight::FLOOR),
        hand(stand, Facing::Up, flight::FLOOR + 0.8),
        u,
    )
}

/// One shot of a pair.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Turn {
    shooter: Who,
    spot: Pt,
    made: bool,

    /// Where the player who picks the ball up stands.
    under: Pt,

    /// Where a miss meets the rim.
    off: Pt,
}

fn turn(seed: u64, opener: Who, k: u64) -> Turn {
    let shooter = match k.is_multiple_of(2) {
        true => opener,
        false => opener.other(),
    };
    let made = roll(seed, k, 2) % 100 < 58;
    let side = shooter.other().index();
    let under = match made {
        true => REBOUND_IN[side],
        false => REBOUND_OFF[side],
    };
    let offs = [(-0.1, 0.12), (0.1, 0.12), (0.0, 0.16)];
    Turn {
        shooter,
        spot: SPOTS[shooter.index()][(roll(seed, k, 1) % 3) as usize],
        made,
        under,
        off: offs[(roll(seed, k, 4) % 3) as usize],
    }
}

/// Where the shooter of shot `k` starts, and where the guard does.
fn starts(seed: u64, opener: Who, k: u64) -> (Pt, Pt) {
    match k.checked_sub(1) {
        None => (opener.place(), opener.other().place()),
        Some(last) => {
            let was = turn(seed, opener, last);
            (was.under, was.spot)
        }
    }
}

/// The shot the ball leaves the hands in, for a shooter standing at `spot`.
fn shot_from(t: &Turn) -> Shot {
    Shot {
        from: lets_go(t.spot),
        rest: lying(t.under),
        made: t.made,
        off: t.off,
    }
}

/// What `me` does `t` beats after a pair began, shooting first if it is `opener`.
pub fn pair(seed: u64, opener: Who, me: Who, t: f32) -> Player {
    let k = (t / SHOT) as u64;
    let begun = k as f32 * SHOT;
    let (s, tau) = (turn(seed, opener, k), t - begun);
    let (came, guard_came) = starts(seed, opener, k);
    let at = |beat: f32| begun + beat;
    if s.shooter == me {
        let walk = Leg {
            from: came,
            to: s.spot,
            start: at(0.0),
            speed: DRIBBLING,
        };
        if t < walk.end() {
            return walking(walk, t, Facing::Up, DRIBBLE);
        }
        return Player {
            at: s.spot,
            facing: Facing::Up,
            stride: None,
            doing: shooting(&s, begun, tau),
        };
    }
    let near = guard(s.spot);
    let to_guard = Leg {
        from: guard_came,
        to: near,
        start: at(2.5),
        speed: RUNNING,
    };
    let to_ball = Leg {
        from: near,
        to: s.under,
        start: at(TURNS),
        speed: RUNNING,
    };
    match tau {
        ..2.5 => walking(to_guard, t, Facing::Up, WATCH),
        _ if t < to_guard.end() => walking(to_guard, t, Facing::Up, WATCH),
        ..TURNS => Player {
            at: near,
            facing: heading(near, s.spot),
            stride: None,
            doing: doing(DEFEND),
        },
        _ if t < to_ball.end() => walking(to_ball, t, Facing::Up, WATCH),
        ..PICKS => walking(to_ball, t, Facing::Up, READY),
        _ => Player {
            at: s.under,
            facing: Facing::Up,
            stride: None,
            doing: Doing {
                gesture: PICKUP,
                starts: at(PICKS),
            },
        },
    }
}

/// What a shooter standing at its spot does `tau` beats into shot `s`, which began on beat `begun`.
fn shooting(s: &Turn, begun: f32, tau: f32) -> Doing {
    let at = |gesture, starts: f32| Doing {
        gesture,
        starts: begun + starts,
    };
    match tau {
        ..SHOOTS => doing(DRIBBLE),
        ..10.0 => at(SHOOT, SHOOTS),
        ..13.0 if s.made => at(CHEER, 10.0),
        ..PICKS => at(WATCH, 13.0),
        _ => at(PICKUP, PICKS),
    }
}

/// Where the ball is `t` beats after a pair began.
pub fn pair_ball(seed: u64, opener: Who, t: f32) -> Ball {
    let k = (t / SHOT) as u64;
    let tau = t - k as f32 * SHOT;
    let s = turn(seed, opener, k);
    let shooter = pair(seed, opener, s.shooter, t);
    ball_in(&s, (shooter.at, shooter.facing), tau)
}

/// Where the ball is `tau` beats into shot `s`, with its shooter at `shooter` for as long as it dribbles.
fn ball_in(s: &Turn, shooter: (Pt, Facing), tau: f32) -> Ball {
    let held = |at: (f32, f32, f32)| Ball {
        at,
        in_net: false,
        spin: 0,
    };
    if tau < SHOOTS {
        return held(hand(shooter.0, shooter.1, dribble(tau)));
    }
    if tau < RELEASE {
        return held(winding_up(s.spot, tau));
    }
    let shot = shot_from(s);
    let since = (tau - RELEASE) * 0.5;
    if tau < PICKS + 1.0 {
        return flight::ball(shot, since);
    }
    held(lifted(s.under, tau - PICKS - 1.0))
}

/// What a player shooting alone does, and where the ball is, `t` beats after
/// its cycle began, standing at `place`. It shoots the same shots a pair
/// does, picking up its own rebound beside its feet.
pub fn solo(seed: u64, place: Pt, t: f32) -> (Player, Ball) {
    let k = (t / SHOT) as u64;
    let s = Turn {
        shooter: Who::First,
        spot: place,
        made: roll(seed, k, 2) % 100 < 58,
        under: place,
        off: [(-0.1, 0.12), (0.1, 0.12), (0.0, 0.16)][(roll(seed, k, 4) % 3) as usize],
    };
    let begun = k as f32 * SHOT;
    let tau = t - begun;
    let player = Player {
        at: place,
        facing: Facing::Up,
        stride: None,
        doing: shooting(&s, begun, tau),
    };
    (player, ball_in(&s, (place, Facing::Up), tau))
}

/// A player walking to `place` from `from` with the ball, `t` beats after it
/// set off. It takes `beats` whole beats.
pub fn back(place: Pt, from: Pt, t: f32) -> (Player, Ball) {
    let leg = back_leg(place, from);
    let player = walking(leg, t, Facing::Up, DRIBBLE);
    let ball = Ball {
        at: hand(player.at, player.facing, dribble(t)),
        in_net: false,
        spin: 0,
    };
    (player, ball)
}

fn back_leg(place: Pt, from: Pt) -> Leg {
    let beats = back_beats(place, from);
    let length = (place.0 - from.0).hypot(place.1 - from.1);
    Leg {
        from,
        to: place,
        start: 0.0,
        speed: length.max(0.01) / beats as f32,
    }
}

/// How many whole beats a walk back to `place` from `from` takes.
pub fn back_beats(place: Pt, from: Pt) -> u64 {
    let length = (place.0 - from.0).hypot(place.1 - from.1);
    (length / RUNNING).ceil().max(1.0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One drawn frame, in beats.
    const FRAME: f32 = 0.066 / 0.5;

    fn frames(beats: f32) -> impl Iterator<Item = f32> {
        (0..(beats / FRAME) as u32).map(|i| i as f32 * FRAME)
    }

    fn apart(a: Pt, b: Pt) -> f32 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    #[test]
    fn players_never_jump_and_never_stand_on_each_other() {
        for seed in 0..40 {
            for opener in [Who::First, Who::Second] {
                let mut last: Option<[Pt; 2]> = None;
                for t in frames(SHOT * 8.0) {
                    let at = [Who::First, Who::Second].map(|w| pair(seed, opener, w, t).at);
                    if let Some(before) = last {
                        for i in 0..2 {
                            assert!(apart(before[i], at[i]) < 0.16, "seed {seed} t {t}");
                        }
                    }
                    assert!(
                        apart(at[0], at[1]) > 0.26,
                        "seed {seed} t {t} {at:?} {opener:?}"
                    );
                    last = Some(at);
                }
            }
        }
    }

    #[test]
    fn the_ball_moves_smoothly_from_hand_to_hoop_to_floor_to_hand() {
        for seed in 0..40 {
            let mut last: Option<Ball> = None;
            for t in frames(SHOT * 8.0) {
                let ball = pair_ball(seed, Who::First, t);
                if let Some(before) = last {
                    let (a, b) = (before.at, ball.at);
                    let step = (a.0 - b.0).hypot(a.1 - b.1).hypot(a.2 - b.2);
                    assert!(step < 0.75, "seed {seed} t {t} jumped {step}");
                }
                last = Some(ball);
            }
        }
    }

    #[test]
    fn the_ball_lies_still_before_it_is_picked_up() {
        for seed in 0..40 {
            for k in 0..8 {
                let s = turn(seed, Who::First, k);
                let settled = 8.0 + flight::settles(shot_from(&s)) * 2.0;

                assert!(
                    settled < PICKS,
                    "seed {seed} shot {k} settles on beat {settled}"
                );
            }
        }
    }

    #[test]
    fn a_solo_player_stays_at_its_place_and_gets_the_ball_back() {
        let place = Who::First.place();
        for seed in 0..20 {
            let mut last: Option<Ball> = None;
            for t in frames(SHOT * 4.0) {
                let (player, ball) = solo(seed, place, t);
                assert_eq!(player.at, place);
                if let Some(before) = last {
                    let (a, b) = (before.at, ball.at);
                    let step = (a.0 - b.0).hypot(a.1 - b.1).hypot(a.2 - b.2);
                    assert!(step < 0.75, "seed {seed} t {t} jumped {step}");
                }
                last = Some(ball);
            }
        }
    }
}
