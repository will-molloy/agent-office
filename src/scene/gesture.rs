//! The short loops of four frames agents play at their places: how each
//! holds the body, and what it holds or uses.
//!
//! A gesture is one plain value, a name with the two functions that play
//! it. Each fixture's own gestures live with it, and a few, like sipping a
//! drink, are played at several. A theme's own props define their own.

pub mod actor;
pub mod shape;

use std::hash::{Hash, Hasher};

use crate::scene::acts::Act;
use crate::scene::camera::SUB;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::{Drink, Facing};
use crate::scene::raster::Raster;

/// A short loop of four frames an agent plays while it does an action.
///
/// A gesture is identified by its name, so two gestures are equal when their
/// names are, and a theme must not give two different gestures one name.
#[derive(Clone, Copy)]
pub struct Gesture {
    pub name: &'static str,

    /// How it holds the body on a frame.
    pub shape: fn(&Moment) -> Shape,

    /// Draws what it holds or uses that belongs in a layer of the avatar.
    pub draw: fn(&Actor, &mut Raster, Layer),
}

impl Gesture {
    pub const fn new(
        name: &'static str,
        shape: fn(&Moment) -> Shape,
        draw: fn(&Actor, &mut Raster, Layer),
    ) -> Gesture {
        Gesture { name, shape, draw }
    }

    /// A gesture that holds nothing in its hands.
    pub const fn bare(name: &'static str, shape: fn(&Moment) -> Shape) -> Gesture {
        Gesture::new(name, shape, |_, _, _| {})
    }
}

impl PartialEq for Gesture {
    fn eq(&self, other: &Gesture) -> bool {
        self.name == other.name
    }
}

impl Eq for Gesture {}

impl Hash for Gesture {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl std::fmt::Debug for Gesture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Gesture({})", self.name)
    }
}

/// Sipping its drink, at a drinks machine, a desk or a couch.
pub const SIP: Gesture = Gesture::new("sip", sip_shape, sip_draw);

/// Watching a board, screen or tank, turning its head now and then.
pub const WATCH: Gesture = Gesture::bare("watch", |m| Shape {
    head: [0.0, 0.03, 0.0, -0.03][m.f],
    ..Shape::default()
});

/// Talking with the agent opposite, at a desk or a couch.
pub const CHAT: Gesture = Gesture::bare("chat", |m| match m.f {
    0 => Shape::one((0.16, 0.22, m.neck - 0.12)),
    1 => Shape::one((0.17, 0.24, m.neck - 0.04)),
    _ => Shape::default(),
});

/// How `act` holds the body on `frame`. `sitting` says whether the agent sits.
pub fn shape(act: Act, facing: Facing, frame: u8, sitting: bool) -> Shape {
    let m = Moment {
        f: usize::from(frame % 4),
        facing,
        neck: if sitting { 1.05 } else { 0.96 },
        back: f32::from(act.back) / SUB,
        across: f32::from(act.across) / SUB,
    };
    (act.gesture.shape)(&m)
}

/// A sip: the cup raised to the mouth in the middle of the loop, and held low either side.
fn sip_shape(m: &Moment) -> Shape {
    Shape::one(match (m.f, m.side()) {
        (1 | 2, true) => (0.16, 0.1, m.neck + 0.02),
        (1 | 2, false) => (0.16, 0.08, m.neck + 0.02),
        (_, true) => (0.13, 0.12, m.neck - 0.3),
        (_, false) => (0.13, 0.2, m.neck - 0.3),
    })
}

fn sip_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let hand = a.hand();
        let drink = a.drink.unwrap_or(Drink::Coffee);
        a.cup(r, (hand.0 + 0.02, hand.1, hand.2 - 0.03), drink);
    }
}

/// Draws what `a`'s gesture holds or uses that belongs in `layer`.
pub fn draw(a: &Actor, r: &mut Raster, layer: Layer) {
    (a.act.gesture.draw)(a, r, layer);
}
