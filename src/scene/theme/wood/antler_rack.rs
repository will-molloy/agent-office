//! A bench under a coat rack, topped with mounted antlers, and what agents
//! do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{
    BARK, BLUE, BRASS, CREAM, GREEN, IRON, PINE, RED, bar, carried, plaid_front,
};
use crate::scene::uses::{Action, Uses, act, prop};

const BONE: Rgb = (236, 226, 198);
const LEATHER: Rgb = (150, 96, 54);

pub static PROP: Prop = Prop {
    name: "wood: antler rack",
    size: (1.5, 0.45),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// A plank with a bench below it. Mounted antlers crown the plank, and a
/// plaid jacket, a hat, a satchel and a scarf hang from its brass hooks.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.1;
    r.cuboid((x + 0.05, x + 1.45), (y, face), (0.78, 1.56), PINE);
    r.on_front(face, (x + 0.05, x + 1.45), (1.5, 1.56), dark(PINE));
    antlers(r, face, x + 0.75);

    // Hooks, and what hangs from them.
    for hx in [0.25, 0.6, 0.95, 1.3] {
        r.cuboid(
            (x + hx - 0.02, x + hx + 0.02),
            (face, face + 0.06),
            (1.36, 1.4),
            BRASS,
        );
    }
    let f = face + 0.07;
    r.on_front(f, (x + 0.12, x + 0.4), (0.8, 1.34), dark(RED));
    plaid_front(r, f + 0.001, (x + 0.12, x + 0.4), (0.8, 1.34), 0.1, RED);
    r.on_front(f + 0.002, (x + 0.2, x + 0.32), (1.28, 1.34), CREAM);
    r.cuboid(
        (x + 0.5, x + 0.7),
        (face + 0.04, face + 0.14),
        (1.18, 1.34),
        GREEN,
    );
    r.cuboid(
        (x + 0.46, x + 0.74),
        (face + 0.02, face + 0.18),
        (1.12, 1.18),
        dark(GREEN),
    );
    r.on_front(f, (x + 0.85, x + 1.05), (0.9, 1.3), LEATHER);
    r.on_front(f + 0.001, (x + 0.85, x + 1.05), (1.1, 1.2), dark(LEATHER));
    r.on_front(f + 0.002, (x + 0.92, x + 0.98), (1.08, 1.14), BRASS);
    r.on_front(f, (x + 1.22, x + 1.38), (0.88, 1.34), BLUE);
    plaid_front(r, f + 0.001, (x + 1.22, x + 1.38), (0.88, 1.3), 0.08, BLUE);

    // The bench: a plank seat on two log stumps, with boots beneath.
    for bx in [x + 0.1, x + 1.2] {
        r.cuboid((bx, bx + 0.2), (y + 0.1, y + 0.4), (0.0, 0.34), BARK);
    }
    r.cuboid(
        (x, x + 1.5),
        (y + 0.06, y + 0.45),
        (0.34, 0.42),
        light(PINE),
    );
    r.on_front(y + 0.45, (x, x + 1.5), (0.34, 0.36), dark(PINE));
    for bx in [x + 0.45, x + 0.65] {
        r.cuboid((bx, bx + 0.14), (y + 0.2, y + 0.4), (0.0, 0.16), IRON);
        r.cuboid(
            (bx + 0.02, bx + 0.12),
            (y + 0.2, y + 0.3),
            (0.16, 0.26),
            dark(LEATHER),
        );
    }
}

/// A skull plate with antlers sweeping out each side and up into tines,
/// centred on `x`.
fn antlers(r: &mut Raster, face: f32, x: f32) {
    let f = face + 0.001;
    r.on_front(f, (x - 0.1, x + 0.1), (1.6, 1.72), BONE);
    r.on_front(f, (x - 0.06, x + 0.06), (1.56, 1.6), dark(BONE));
    for side in [-1.0, 1.0] {
        let p = |dx: f32, z: f32| (x + side * dx, z);
        let beam = [p(0.08, 1.7), p(0.26, 1.78), p(0.42, 1.96), p(0.5, 2.1)];
        for pair in beam.windows(2) {
            bar(r, f, pair[0], pair[1], 0.05, BONE);
        }
        for (from, to) in [
            (p(0.22, 1.76), p(0.22, 1.98)),
            (p(0.34, 1.86), p(0.38, 2.08)),
            (p(0.44, 2.0), p(0.62, 2.04)),
            (p(0.14, 1.72), p(0.1, 1.9)),
        ] {
            bar(r, f, from, to, 0.035, light(BONE));
        }
    }
}

const HANG: gesture::Gesture =
    gesture::Gesture::new("wood antler rack: hang up", shape_hang, draw_jacket);

/// How far from the plank its users stand, in tiles.
const BACK: f32 = 0.45;

pub const USES: Uses = prop(
    &[0.4, 1.05],
    &[
        Action::Solo(act(HANG, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, BACK)),
    ],
);

/// A jacket lifted up to a hook, hung there and let go.
fn shape_hang(m: &Moment) -> Shape {
    match m.f {
        0 => Shape::one((0.18, 0.12, 0.8)),
        1 => Shape::one((0.26, 0.1, 1.15)),
        2 => Shape::one((m.back - 0.08, 0.08, 1.36)).leaning((0.02, 0.0)),
        _ => Shape::one((0.2, 0.1, 1.0)),
    }
}

fn draw_jacket(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == carried(a) && a.f() < 3 {
        let hand = a.hand();
        a.block(
            r,
            (hand.0, hand.0 + 0.05),
            (-0.04, 0.2),
            (hand.2 - 0.36, hand.2),
            dark(RED),
        );
        if matches!(
            a.facing,
            crate::scene::layout::Facing::Up | crate::scene::layout::Facing::Down
        ) {
            let (x0, _, _) = a.at(hand.0, -0.04, 0.0);
            let (x1, _, _) = a.at(hand.0, 0.2, 0.0);
            let near = a
                .at(hand.0, 0.0, 0.0)
                .1
                .max(a.at(hand.0 + 0.05, 0.0, 0.0).1);
            plaid_front(
                r,
                near + 0.001,
                (x0.min(x1), x0.max(x1)),
                (hand.2 - 0.36, hand.2),
                0.08,
                RED,
            );
        }
    }
}
