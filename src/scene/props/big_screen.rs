//! A Dev room big screen, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::Raster;
use crate::scene::uses::{Action, ONLOOKER_BACK, Uses, act, prop};

/// A big screen on a stand, showing a bar chart and code.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for lx in [x + 0.3, x + 1.45] {
        r.cuboid((lx, lx + 0.06), (y + 0.12, y + 0.18), (0.0, 0.75), p.metal);
    }
    r.cuboid((x, x + 1.8), (y + 0.18, y + 0.28), (0.7, 1.6), p.dark);
    let face = y + 0.28;
    r.on_front(face, (x + 0.06, x + 1.74), (0.76, 1.54), p.screen);
    for (i, bar) in [0.3, 0.5, 0.4, 0.62, 0.52].into_iter().enumerate() {
        let bx = x + 0.15 + i as f32 * 0.16;
        r.on_front(face, (bx, bx + 0.1), (0.85, 0.85 + bar), p.green);
    }
    for (i, code) in p.code.into_iter().enumerate() {
        let lz = 1.42 - i as f32 * 0.14;
        let end = x + 1.15 + ((i * 3) % 4) as f32 * 0.12;
        r.on_front(face, (x + 1.0, end), (lz - 0.05, lz), code);
    }
}

/// A gesture at the big screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Point,
}

const POINT: gesture::Gesture = gesture::Gesture::new(
    "big screen: point",
    |m| shape(Gesture::Point, m),
    |a, r, layer| draw(Gesture::Point, a, r, layer),
);

pub static PROP: Prop = Prop {
    name: "big screen",
    size: (1.8, 0.3),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

pub const USES: Uses = prop(
    &[0.3, 1.0],
    &[
        Action::Solo(act(POINT, 0.0, 0.5)),
        Action::Solo(act(gesture::WATCH, 0.0, ONLOOKER_BACK)),
        Action::Paired(
            act(POINT, 0.0, 0.5),
            act(gesture::WATCH, 0.0, ONLOOKER_BACK),
        ),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::Point => {
            let at = [
                (0.34, 0.26, 1.36),
                (0.36, 0.3, 1.3),
                (0.34, 0.22, 1.4),
                (0.36, 0.28, 1.34),
            ];
            Shape::one(at[m.f])
        }
    }
}

/// Draws the pointing finger, in the body's layer.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let hand = a.hand();
    match (g, layer) {
        (Gesture::Point, Layer::Body) => {
            let tip = (hand.0 + 0.06, hand.1, hand.2 + 0.05);
            a.rod(r, hand, tip, 0.02, a.skin);
        }
        (Gesture::Point, Layer::Behind | Layer::Front) => {}
    }
}
