//! A round axe-throwing target on a plank wall, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::theme::wood::art::{BARK, BLUE, CREAM, IRON, PINE, RED, disc};
use crate::scene::uses::{Action, Uses, act, prop};

const STEEL: Rgb = (176, 182, 190);
const BULL: (f32, f32) = (0.55, 1.1);
const FACE: f32 = 0.15;
const THROW_BACK: f32 = 1.6;

pub static PROP: Prop = Prop {
    name: "wood: axe target",
    size: (1.1, 0.16),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// A bullseye of painted rings on a backing of planks, with two axes stuck
/// in it.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + FACE;
    r.cuboid((x, x + 1.1), (y, face), (0.58, 1.66), dark(BARK));
    for px in [0.275, 0.55, 0.825] {
        r.on_front(
            face,
            (x + px - 0.006, x + px + 0.006),
            (0.58, 1.66),
            dark(dark(BARK)),
        );
    }
    let at = (x + BULL.0, BULL.1);
    for (radius, colour) in [
        (0.47, PINE),
        (0.4, RED),
        (0.32, CREAM),
        (0.24, BLUE),
        (0.15, RED),
        (0.07, IRON),
    ] {
        disc(r, face + 0.001, at, radius, colour);
    }
    stuck(r, (x + 0.34, y + FACE), 1.28);
    stuck(r, (x + 0.7, y + FACE), 0.92);
}

/// An axe buried in the target at `(x, z)`, its handle coming out towards the viewer.
fn stuck(r: &mut Raster, (x, face): (f32, f32), z: f32) {
    r.cuboid(
        (x - 0.012, x + 0.012),
        (face, face + 0.3),
        (z - 0.012, z + 0.012),
        PINE,
    );
    r.cuboid(
        (x - 0.016, x + 0.016),
        (face, face + 0.06),
        (z - 0.09, z + 0.09),
        STEEL,
    );
}

const THROW: gesture::Gesture =
    gesture::Gesture::new("wood axe target: throw", shape_throw, draw_throw);

pub const USES: Uses = prop(&[0.55], &[Action::Solo(act(THROW, 0.0, THROW_BACK))]);

/// The thrower's hand on each frame, and whether it still holds the axe:
/// raised over the head, releasing, following through, and lowered.
const THROWS: [(Fuz, bool); 4] = [
    ((-0.02, 0.12, 1.6), true),
    ((0.2, 0.12, 1.48), true),
    ((0.32, 0.1, 1.18), false),
    ((0.2, 0.14, 0.9), false),
];

fn shape_throw(m: &Moment) -> Shape {
    Shape::one(THROWS[m.f].0).leaning(if m.f == 2 { (0.08, 0.05) } else { (0.0, 0.0) })
}

fn draw_throw(a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand, back) = (a.f(), a.hand(), a.back());
    match layer {
        Layer::Body if THROWS[f].1 => {
            let (head, tip) = match f {
                0 => ((-0.1, 0.14), (0.08, -0.02)),
                _ => ((0.26, 0.1), (0.08, 0.02)),
            };
            let top = (hand.0 + head.0, hand.1, hand.2 + head.1);
            a.rod(r, (hand.0 - 0.03, hand.1, hand.2), top, 0.014, PINE);
            a.card(
                r,
                (top.0 + tip.0, top.1),
                (0.04, 0.14),
                (top.2 - 0.08, top.2 + 0.08),
                STEEL,
            );
        }
        Layer::Behind if !THROWS[f].1 => {
            let (u, z) = (hand.1 * 0.0, BULL.1);
            a.block(
                r,
                (back - 0.34, back - 0.04),
                (u - 0.015, u + 0.015),
                (z - 0.015, z + 0.015),
                PINE,
            );
            a.block(
                r,
                (back - 0.06, back),
                (u - 0.02, u + 0.02),
                (z - 0.09, z + 0.09),
                STEEL,
            );
        }
        _ => {}
    }
}
