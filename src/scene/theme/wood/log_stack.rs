//! A pile of stacked firewood, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::wood::art::{BARK, PINE, RED, carried, log};
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "wood: log stack",
    size: (1.5, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.55),
        draw: side,
    }),
    uses: USES,
};

/// A log's radius, and how far a row's centre is above the last, in tiles.
const RADIUS: f32 = 0.115;
const RISE: f32 = 0.2;

/// Rows of firewood ends from `x`, `row_logs` logs in the lowest row and one
/// fewer in each above, between the depths `y0` and `y1`.
fn pile(r: &mut Raster, x: f32, (y0, y1): (f32, f32), row_logs: usize) {
    let width = 2.0 * RADIUS;
    let span = row_logs as f32 * width;
    r.cuboid(
        (x, x + span),
        (y0 + 0.02, y1 - 0.02),
        (0.0, 0.18),
        dark(BARK),
    );
    for row in 0..row_logs {
        for i in 0..row_logs - row {
            let cx = x + RADIUS + (i as f32 + row as f32 / 2.0) * width;
            let cz = RADIUS + row as f32 * RISE;
            log(r, (cx, cz), RADIUS, (y0, y1));
        }
    }
}

/// A woodpile of five rows, each one log shorter than the row below.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    pile(r, x + 0.06, (y + 0.05, y + 0.5), 6);

    // A hatchet leans on the end of the pile, and a bundle of kindling lies at its foot.
    r.cuboid((x + 1.34, x + 1.4), (y + 0.4, y + 0.46), (0.0, 0.7), PINE);
    r.cuboid(
        (x + 1.3, x + 1.44),
        (y + 0.4, y + 0.46),
        (0.64, 0.78),
        (176, 182, 190),
    );
    for k in 0..3 {
        let kz = 0.02 + 0.04 * k as f32;
        r.cuboid(
            (x + 1.1, x + 1.3),
            (y + 0.3, y + 0.34),
            (kz, kz + 0.04),
            light(PINE),
        );
    }
    r.cuboid((x + 1.18, x + 1.22), (y + 0.29, y + 0.35), (0.0, 0.12), RED);
}

/// The pile side on, with the ends of its logs towards the viewer.
pub fn side(r: &mut Raster, w: Against) {
    let (a, _) = w.out(0.0, 0.0);
    let (b, _) = w.out(1.0, 1.0);
    pile(r, a.min(b), (w.foot.y1 - 0.5, w.foot.y1 - 0.05), 4);
}

const CARRY: gesture::Gesture =
    gesture::Gesture::new("wood log stack: carry", shape_carry, draw_log);

/// How far from the pile's face its users stand, in tiles.
const BACK: f32 = 0.4;

pub const USES: Uses = prop(
    &[0.35, 0.9],
    &[
        Action::Solo(act(CARRY, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, BACK)),
    ],
);

/// A log fetched from the pile, lifted against the chest, carried and
/// swung aside.
fn shape_carry(m: &Moment) -> Shape {
    match m.f {
        0 => Shape::both([(m.back - 0.1, 0.12, 0.56), (m.back - 0.1, -0.12, 0.56)])
            .leaning((0.04, 0.12)),
        1 => Shape::both([(0.22, 0.14, 0.76), (0.22, -0.14, 0.76)]).leaning((0.02, 0.04)),
        _ => Shape::both([(0.16, 0.15, 0.78), (0.16, -0.15, 0.78)]),
    }
}

fn draw_log(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == carried(a) {
        let hand = a.hand();
        let (f, z) = (hand.0 + 0.02, hand.2 - 0.04);
        a.block(r, (f - 0.07, f + 0.07), (-0.3, 0.3), (z, z + 0.14), BARK);
        a.block(r, (f - 0.07, f + 0.07), (0.26, 0.3), (z, z + 0.14), PINE);
    }
}
