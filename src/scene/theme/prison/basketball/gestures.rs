//! How basketball players hold themselves. The ball itself is drawn by the
//! court, so these only place the hands.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::{Fuz, Shape};

/// Bouncing the ball beside the body, on the move or standing.
pub const DRIBBLE: Gesture = Gesture::bare("prison: dribble", |m| {
    let bob = if m.f % 2 == 0 { 0.0 } else { 0.04 };
    Shape::one((0.14, 0.3, 0.9 + bob))
});

/// A jump shot over four frames: the ball comes up, goes over the head,
/// leaves the hands and the wrist follows through.
pub const SHOOT: Gesture = Gesture::bare("prison: shoot", |m| match m.f {
    0 => Shape {
        crouch: 0.1,
        hands: [Some((0.14, 0.3, 0.95)), Some((0.1, -0.2, 0.9))],
        ..Shape::default()
    },
    1 => Shape::both([(0.18, 0.14, 1.5), (0.18, -0.14, 1.5)]),
    2 => Shape::both([(0.26, 0.1, 1.68), (0.26, -0.1, 1.68)]),
    _ => Shape::one((0.3, 0.08, 1.7)),
});

/// A fist raised after the ball goes in.
pub const CHEER: Gesture = Gesture::bare("prison: cheer", |m| {
    let lift = if m.f % 2 == 0 { 0.0 } else { 0.1 };
    Shape::one((0.08, 0.3, 1.4 + lift))
});

/// Both arms up and out, waving at the shooter.
pub const DEFEND: Gesture = Gesture::bare("prison: defend", |m| {
    let high = |f: usize| 1.3 + 0.14 * (f % 2) as f32;
    Shape::both([(0.12, 0.34, high(m.f)), (0.12, -0.34, high(m.f + 1))])
});

/// Hands low and open, ready for the ball.
pub const READY: Gesture = Gesture::bare("prison: ready", |_| {
    Shape::both([(0.22, 0.16, 0.7), (0.22, -0.16, 0.7)])
});

/// Bending to pick the ball up off the floor beside the feet, then standing with it.
pub const PICKUP: Gesture = Gesture::bare("prison: pick up", |m| match m.f {
    0 => Shape {
        crouch: 0.3,
        hands: [Some((0.08, 0.3, 0.14)), None],
        ..Shape::default()
    },
    1 => Shape {
        crouch: 0.12,
        hands: [Some((0.12, 0.3, 0.5)), None],
        ..Shape::default()
    },
    _ => Shape::one(HOLD),
});

/// The hand a player carries the ball in, at the top of a dribble.
pub const HOLD: Fuz = (0.14, 0.3, 0.9);

/// Following the ball with the head.
pub use crate::scene::gesture::WATCH;
