//! A whiteboard, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::{Raster, Rgb};
use crate::scene::uses::{Action, ONLOOKER_BACK, Uses, act, prop};

/// A whiteboard on legs, with sticky notes and a line of marker.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for lx in [x + 0.1, x + 1.84] {
        r.cuboid(
            (lx, lx + 0.06),
            (y + 0.1, y + 0.16),
            (0.0, SHARED_Z),
            p.metal,
        );
    }
    r.cuboid((x, x + 2.0), (y + 0.16, y + 0.22), (0.55, 1.55), p.frame);
    r.on_front(y + 0.22, (x + 0.05, x + 1.95), (0.6, 1.5), p.paper);
    let notes = [
        (250, 220, 90),
        (250, 150, 190),
        (130, 200, 250),
        (160, 230, 140),
    ];
    for (i, note) in notes.into_iter().enumerate() {
        let nx = x + 0.2 + i as f32 * 0.43;
        let nz = 1.05 + (i % 2) as f32 * 0.15;
        r.on_front(y + 0.22, (nx, nx + 0.3), (nz, nz + 0.25), note);
    }
    r.on_front(y + 0.22, (x + 0.25, x + 1.6), (0.85, 0.9), p.ink[0]);
}

const PEN: Rgb = (40, 70, 170);

/// A gesture at the whiteboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Write,
}

const WRITE: gesture::Gesture = gesture::Gesture::new(
    "whiteboard: write",
    |m| shape(Gesture::Write, m),
    |a, r, layer| draw(Gesture::Write, a, r, layer),
);

pub static PROP: Prop = Prop {
    name: "whiteboard",
    size: (2.0, 0.25),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

pub const USES: Uses = prop(
    &[0.35, 1.05],
    &[
        Action::Solo(act(WRITE, 0.0, 0.3)),
        Action::Solo(act(gesture::WATCH, 0.0, ONLOOKER_BACK)),
        Action::Paired(
            act(WRITE, 0.0, 0.3),
            act(gesture::WATCH, 0.0, ONLOOKER_BACK),
        ),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::Write => Shape::one((
            0.25,
            [0.12, 0.18, 0.24, 0.3][f],
            [1.22, 1.25, 1.21, 1.24][f],
        )),
    }
}

/// Draws what `g` holds that belongs in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (hand, back) = (a.hand(), a.back());
    let dark = r.palette.dark;
    match (g, layer) {
        (Gesture::Write, Layer::Behind) => {
            // The line being written grows towards the pen.
            let board = back + 0.03;
            a.block(r, (board - 0.01, board), (0.04, hand.1), (1.2, 1.24), PEN);
        }
        (Gesture::Write, Layer::Body) => {
            let pen = (hand.0, hand.1, hand.2 + 0.02);
            a.rod(r, pen, (back + 0.03 - 0.01, hand.1, 1.22), 0.025, dark);
        }
        (Gesture::Write, Layer::Front) => {}
    }
}
