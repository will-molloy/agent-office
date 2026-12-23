//! An Idle room dartboard, and what agents do at it.

use std::f32::consts::TAU;

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

/// How many segments a dartboard's face shows.
const SEGMENTS: u8 = 8;
const THROW_BACK: f32 = 1.5;

/// How high the dartboard's bull is, and how far from the board its thrower
/// stands, in tiles.
const BULL_Z: f32 = 1.3;

/// A dartboard on a backing board on the wall, with the throw line on the floor in front.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.15;
    let bull = (x + 0.45, BULL_Z);
    r.cuboid(
        (x + 0.1, x + 0.8),
        (y, face - 0.04),
        (0.95, SHARED_Z),
        dark(p.wood),
    );
    disc(r, face, bull, 0.27, p.dark);

    // Segments alternate black and cream inside a red and green double ring.
    let (red, green) = ((200, 50, 50), (40, 140, 70));
    for i in 0..SEGMENTS {
        let (ring, segment) = match i % 2 {
            0 => (red, p.dark),
            _ => (green, (236, 226, 196)),
        };
        wedge(r, face, bull, (0.23, i), ring);
        wedge(r, face, bull, (0.19, i), segment);
    }
    disc(r, face, bull, 0.06, green);
    disc(r, face, bull, 0.03, red);

    // The throw line, at the thrower's toes.
    let line = face + THROW_BACK - 0.14;
    r.flat((x + 0.2, x + 0.7), (line, line + 0.04), 0.0, light(p.floor));
}

/// Segment `i` of `SEGMENTS`, `radius` tiles long, on the plane `y` about `(x, z)`.
fn wedge(r: &mut Raster, y: f32, (x, z): (f32, f32), (radius, i): (f32, u8), colour: Rgb) {
    let step = TAU / f32::from(SEGMENTS);
    let mut points = vec![r.projection.project((x, y, z))];
    points.extend((0..=2u8).map(|k| {
        let a = (f32::from(i) + f32::from(k) / 2.0 - 0.5) * step;
        r.projection
            .project((x + radius * a.cos(), y, z + radius * a.sin()))
    }));
    r.polygon(&points, colour);
}

/// A round shape `radius` tiles across on the plane `y`, centred on `(x, z)`.
fn disc(r: &mut Raster, y: f32, (x, z): (f32, f32), radius: f32, colour: Rgb) {
    let points: Vec<(f32, f32)> = (0..12)
        .map(|i| {
            let a = i as f32 * TAU / 12.0;
            r.projection
                .project((x + radius * a.cos(), y, z + radius * a.sin()))
        })
        .collect();
    r.polygon(&points, colour);
}

const FLIGHT: Rgb = (220, 60, 60);

/// How far left of the board a darts player stands to pull its darts out, in tiles.
const BESIDE_BOARD: f32 = 0.22;

/// A darts player's throwing hand on each frame, and whether it holds a dart.
const THROWS: [(Fuz, bool); 4] = [
    ((0.1, 0.26, 1.2), true),
    ((0.0, 0.27, 1.26), true),
    ((0.3, 0.2, 1.2), false),
    ((0.26, 0.2, 1.0), false),
];

/// Where the darts a player pulls out stand in the board, across and up, in tiles.
const DARTS: [(f32, f32); 3] = [
    (-0.06, BULL_Z + 0.05),
    (0.03, BULL_Z + 0.02),
    (0.08, BULL_Z - 0.06),
];

/// A gesture at the dartboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Throw,
    PullDarts,
}

pub static PROP: Prop = Prop {
    name: "dartboard",
    size: (0.9, 0.15),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

const THROW: gesture::Gesture = gesture::Gesture::new(
    "dartboard: throw",
    |m| shape(Gesture::Throw, m),
    |a, r, layer| draw(Gesture::Throw, a, r, layer),
);

const PULL_DARTS: gesture::Gesture = gesture::Gesture::new(
    "dartboard: pull darts",
    |m| shape(Gesture::PullDarts, m),
    |a, r, layer| draw(Gesture::PullDarts, a, r, layer),
);

pub const USES: Uses = prop(
    &[0.45],
    &[
        Action::Solo(act(THROW, 0.0, THROW_BACK)),
        Action::Solo(act(PULL_DARTS, -BESIDE_BOARD, REACH_BACK)),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::Throw => Shape::one(THROWS[m.f].0),
        Gesture::PullDarts => Shape::one(match m.f {
            0 | 1 => (m.back - 0.03, BESIDE_BOARD, BULL_Z),
            2 => (m.back - 0.14, BESIDE_BOARD + 0.02, BULL_Z - 0.08),
            _ => (0.08, 0.24, 1.0),
        }),
    }
}

/// Draws the darts `g` throws or pulls out that belong in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand, back) = (a.f(), a.hand(), a.back());
    let p = r.palette;
    match (g, layer) {
        (Gesture::Throw, Layer::Behind) if !THROWS[f].1 => {
            dart_in_board(a, r, back, (0.03, BULL_Z + 0.02))
        }
        (Gesture::Throw, Layer::Body) if THROWS[f].1 => {
            let tip = (hand.0 + 0.12, hand.1, hand.2 + 0.02);
            a.rod(r, hand, tip, 0.015, p.metal);
            let zs = (hand.2, hand.2 + 0.05);
            a.card(r, (hand.0, hand.1), (0.05, 0.03), zs, FLIGHT);
        }
        (Gesture::PullDarts, Layer::Behind) if f < 2 => {
            for (u, z) in DARTS {
                dart_in_board(a, r, back, (u + BESIDE_BOARD, z));
            }
        }
        (Gesture::PullDarts, Layer::Body) if f >= 2 => {
            for (i, du) in [-0.03, 0.0, 0.03].into_iter().enumerate() {
                let z = hand.2 + 0.03 + 0.01 * i as f32;
                let (from, to) = (
                    (hand.0, hand.1 + du, z),
                    (hand.0 + 0.1, hand.1 + du, z + 0.04),
                );
                a.rod(r, from, to, 0.012, p.metal);
                a.card(
                    r,
                    (hand.0, hand.1 + du),
                    (0.03, 0.03),
                    (z, z + 0.04),
                    FLIGHT,
                );
            }
        }
        _ => {}
    }
}

/// A dart stuck in the board `back` tiles in front of `a`, at `(u, z)`.
fn dart_in_board(a: &Actor, r: &mut Raster, back: f32, (u, z): (f32, f32)) {
    let shaft = ((u - 0.012, u + 0.012), (z - 0.012, z + 0.012));
    a.block(r, (back - 0.08, back), shaft.0, shaft.1, r.palette.metal);
    let flight = ((u - 0.025, u + 0.025), (z - 0.01, z + 0.03));
    a.block(r, (back - 0.1, back - 0.07), flight.0, flight.1, FLIGHT);
}
