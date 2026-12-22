//! A framed trail map on the wall, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::theme::wood::art::{BARK, CREAM, PINE, RED, disc};
use crate::scene::uses::{Action, ONLOOKER_BACK, Uses, act, prop};

const LAND: Rgb = (150, 176, 104);
const HILL: Rgb = (120, 150, 86);
const LAKE: Rgb = (96, 156, 206);
const PENCIL: Rgb = (232, 168, 40);

/// The map's width, and how far its parchment is from the wall.
const WIDTH: f32 = 1.6;
const FACE: f32 = 0.14;

pub static PROP: Prop = Prop {
    name: "wood: trail map",
    size: (WIDTH, 0.15),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// A parchment map in a log frame, with a lake, hills, a red trail and a
/// compass.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + FACE;
    r.cuboid((x, x + WIDTH), (y + 0.06, face), (0.6, 1.62), BARK);
    r.on_front(face, (x + 0.07, x + WIDTH - 0.07), (0.67, 1.55), CREAM);
    r.on_front(face, (x + 0.12, x + 1.2), (0.72, 1.5), LAND);
    r.on_front(face, (x + 1.2, x + WIDTH - 0.12), (0.72, 1.5), dark(CREAM));
    r.on_front(face, (x + 1.2, x + 1.24), (0.72, 1.5), CREAM);
    disc(r, face + 0.001, (x + 0.5, 1.0), 0.17, LAKE);
    r.on_front(face + 0.001, (x + 0.45, x + 0.5), (1.0, 1.5), LAKE);

    // Hills, as steps of two greens.
    for (hx, hz) in [(0.82, 1.28), (0.96, 1.18), (0.74, 1.14)] {
        r.on_front(face + 0.001, (x + hx, x + hx + 0.2), (hz, hz + 0.06), HILL);
        r.on_front(
            face + 0.001,
            (x + hx + 0.04, x + hx + 0.16),
            (hz + 0.06, hz + 0.11),
            dark(HILL),
        );
    }

    // The trail, a line of red dashes from the bottom left to a cross at the top.
    for (i, (tx, tz)) in TRAIL.into_iter().enumerate() {
        let c = if i == TRAIL.len() - 1 { dark(RED) } else { RED };
        r.on_front(face + 0.002, (x + tx, x + tx + 0.05), (tz, tz + 0.05), c);
    }
    r.on_front(face + 0.002, (x + 0.2, x + 0.3), (0.78, 0.84), dark(PINE));

    // Legend lines on the right.
    for (i, z) in [1.4, 1.28, 1.16].into_iter().enumerate() {
        let w = 0.1 + 0.04 * i as f32;
        r.on_front(face + 0.001, (x + 1.28, x + 1.28 + w), (z, z + 0.035), BARK);
    }
    disc(r, face + 0.001, (x + 1.4, 0.92), 0.1, PINE);
    r.on_front(face + 0.002, (x + 1.385, x + 1.415), (0.8, 1.04), dark(RED));
    r.on_front(face + 0.002, (x + 1.3, x + 1.5), (0.905, 0.935), dark(RED));
}

/// The trail's dashes, from the map's left edge.
const TRAIL: [(f32, f32); 12] = [
    (0.25, 0.82),
    (0.32, 0.88),
    (0.4, 0.92),
    (0.5, 0.9),
    (0.6, 0.94),
    (0.68, 1.0),
    (0.76, 1.04),
    (0.86, 1.08),
    (0.92, 1.16),
    (0.98, 1.26),
    (1.02, 1.34),
    (1.06, 1.42),
];

const TRACE: gesture::Gesture =
    gesture::Gesture::new("wood trail map: trace", shape_trace, draw_trace);

/// How far from the face the map's reader stands, and where its pencil
/// is along the trail on each frame.
const BACK: f32 = 0.3;
const STOPS: [(f32, f32); 4] = [(-0.3, 1.0), (-0.12, 1.1), (0.08, 1.2), (0.28, 1.3)];

fn shape_trace(m: &Moment) -> Shape {
    let (u, z) = STOPS[m.f];
    Shape::one((m.back - 0.04, u, z)).leaning((0.03, 0.0))
}

fn draw_trace(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let hand = a.hand();
        a.rod(
            r,
            hand,
            (hand.0 + 0.04, hand.1, hand.2 + 0.1),
            0.015,
            PENCIL,
        );
    }
}

pub const USES: Uses = prop(
    &[0.5, 1.15],
    &[
        Action::Solo(act(TRACE, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, ONLOOKER_BACK)),
        Action::Paired(
            act(TRACE, 0.0, BACK),
            act(gesture::WATCH, 0.0, ONLOOKER_BACK),
        ),
    ],
);
