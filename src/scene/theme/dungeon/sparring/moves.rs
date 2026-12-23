//! What a fighter does with its body and sword on each frame of a move.
//!
//! A fighter faces its opponent, so a sword swings in the plane of forward
//! and up, on the hand nearest the viewer.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::raster::Raster;
use crate::scene::theme::dungeon::art::{GOLD, SPARK};
use crate::scene::theme::dungeon::sword;

/// How far a blade reaches past the grip, in tiles.
const BLADE: f32 = 0.7;

/// What a fighter does on one beat of a bout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    /// Sword up and forward, waiting and stepping in or out.
    Guard,

    /// The sword raised straight up before the face.
    Salute,

    /// Winds up, strikes, follows through and recovers, over four frames.
    Swing,

    /// The sword held upright in front to meet a strike.
    Block,

    /// Reels from a hit, the sword sagging and stars circling the head.
    Hurt,

    /// The sword held high over the head.
    Cheer,
}

/// How a fighter stands on one frame: where the sword hand is, which way the
/// blade points as degrees up from forward, how the body leans and where the
/// head turns.
struct Stance {
    hand: Fuz,
    angle: f32,
    lean: (f32, f32),
    head: f32,
}

const fn stance(hand: Fuz, angle: f32, lean: (f32, f32), head: f32) -> Stance {
    Stance {
        hand,
        angle,
        lean,
        head,
    }
}

impl Move {
    /// The gesture a fighter plays for this move.
    pub const fn played(self) -> Gesture {
        match self {
            Move::Guard => GUARD,
            Move::Salute => SALUTE,
            Move::Swing => SWING,
            Move::Block => BLOCK,
            Move::Hurt => HURT,
            Move::Cheer => CHEER,
        }
    }

    /// Whether the move's frames differ, so a fighter must show the frame it
    /// is given while it walks.
    pub fn framed(self) -> bool {
        !matches!(self, Move::Guard | Move::Salute)
    }

    fn stance(self, f: usize) -> Stance {
        let level = (0.0, 0.0);
        match (self, f) {
            (Move::Guard, _) => stance((0.2, 0.14, 0.8), 65.0, level, 0.0),
            (Move::Salute, 0) => stance((0.16, 0.14, 0.92), 88.0, level, 0.0),
            (Move::Salute, _) => stance((0.16, 0.14, 0.98), 90.0, level, 0.0),
            (Move::Swing, 0) => stance((0.0, 0.16, 1.12), 150.0, (-0.05, 0.0), 0.0),
            (Move::Swing, 1) => stance((0.42, 0.12, 0.98), -10.0, (0.1, 0.03), 0.0),
            (Move::Swing, 2) => stance((0.3, 0.12, 0.72), -60.0, (0.1, 0.06), 0.0),
            (Move::Swing, _) => stance((0.22, 0.14, 0.8), 40.0, (0.03, 0.0), 0.0),
            (Move::Block, 0) => stance((0.26, 0.12, 0.82), 80.0, level, 0.0),
            (Move::Block, _) => stance((0.3, 0.12, 0.84), 72.0, (0.03, 0.0), 0.0),
            (Move::Hurt, 0) => stance((0.0, 0.16, 0.62), -50.0, (-0.1, 0.04), 0.04),
            (Move::Hurt, 1) => stance((-0.04, 0.16, 0.6), -70.0, (-0.14, 0.08), -0.05),
            (Move::Hurt, 2) => stance((-0.04, 0.16, 0.6), -70.0, (-0.08, 0.05), 0.04),
            (Move::Hurt, _) => stance((0.0, 0.16, 0.64), -60.0, (-0.04, 0.02), -0.03),
            (Move::Cheer, 0 | 2) => stance((0.1, 0.14, 1.22), 80.0, level, 0.0),
            (Move::Cheer, _) => stance((0.12, 0.14, 1.28), 70.0, level, 0.0),
        }
    }
}

impl Stance {
    fn tip(&self) -> Fuz {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (f, u, z) = self.hand;
        (f + BLADE * cos, u, z + BLADE * sin)
    }
}

const GUARD: Gesture = Gesture::new(
    "dungeon: guard",
    |m| shape(Move::Guard, m),
    |a, r, layer| draw(Move::Guard, a, r, layer),
);

const SALUTE: Gesture = Gesture::new(
    "dungeon: salute",
    |m| shape(Move::Salute, m),
    |a, r, layer| draw(Move::Salute, a, r, layer),
);

const SWING: Gesture = Gesture::new(
    "dungeon: swing",
    |m| shape(Move::Swing, m),
    |a, r, layer| draw(Move::Swing, a, r, layer),
);

const BLOCK: Gesture = Gesture::new(
    "dungeon: block",
    |m| shape(Move::Block, m),
    |a, r, layer| draw(Move::Block, a, r, layer),
);

const HURT: Gesture = Gesture::new(
    "dungeon: hurt",
    |m| shape(Move::Hurt, m),
    |a, r, layer| draw(Move::Hurt, a, r, layer),
);

const CHEER: Gesture = Gesture::new(
    "dungeon: cheer",
    |m| shape(Move::Cheer, m),
    |a, r, layer| draw(Move::Cheer, a, r, layer),
);

fn shape(g: Move, m: &Moment) -> Shape {
    let s = g.stance(m.f);
    Shape {
        head: s.head,
        ..Shape::one(s.hand).leaning(s.lean)
    }
}

fn draw(g: Move, a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let s = g.stance(a.f());
    sword::draw(a, r, s.hand, s.tip());
    if g == Move::Hurt {
        stars(a, r);
    }
}

/// Stars circling a dazed fighter's head, a quarter turn on each frame.
fn stars(a: &Actor, r: &mut Raster) {
    let s = Move::Hurt.stance(a.f());
    let lean = s.lean.0;
    let top = a.neck + 0.52;
    for k in 0..3 {
        let turn = (a.f() as f32 * 0.25 + k as f32 / 3.0) * std::f32::consts::TAU;
        let (sin, cos) = turn.sin_cos();
        let at = (lean + 0.18 * cos, 0.1 * sin);
        let z = top + 0.03 * sin;
        a.card(
            r,
            at,
            (0.06, 0.04),
            (z, z + 0.06),
            if k == 0 { SPARK } else { GOLD },
        );
    }
}
