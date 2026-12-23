//! A checklist board of hearts and crosses, which test agents tick off.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, dark};
use crate::scene::theme::pink::art::{self, BLUSH, CHARCOAL, CREAM, GOLD, HEART_SMALL, HOT, LEAF};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const TICK: Gesture = Gesture::new("pink: tick checklist", tick_shape, tick_draw);

pub static PROP: Prop = Prop {
    name: "pink: checklist board",
    size: (1.4, 0.12),
    origin: Origin::Corner,
    front,
    side: None,
    uses: prop(&[0.45], &[Action::Solo(act(TICK, 0.0, REACH_BACK))]),
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.12;
    r.cuboid((x, x + 1.4), (y, face), (0.8, 1.5), GOLD);
    r.on_front(face, (x + 0.05, x + 1.35), (0.85, 1.45), CREAM);
    r.cuboid(
        (x + 0.55, x + 0.85),
        (y, face + 0.02),
        (1.45, 1.55),
        dark(GOLD),
    );
    for row in 0..4 {
        let z = 1.3 - row as f32 * 0.14;
        r.on_front(face, (x + 0.34, x + 1.2), (z - 0.02, z + 0.01), BLUSH);
        if row == 3 {
            r.on_front(face, (x + 0.12, x + 0.26), (z - 0.04, z + 0.06), CHARCOAL);
        } else {
            art::heart(
                r,
                face,
                (x + 0.19, z + 0.06),
                HEART_SMALL,
                if row == 1 { HOT } else { LEAF },
            );
        }
        let len = [0.7, 0.5, 0.78, 0.4][row];
        r.on_front(
            face,
            (x + 0.34, x + 0.34 + len),
            (z + 0.03, z + 0.05),
            CHARCOAL,
        );
    }
}

fn tick_shape(m: &Moment) -> Shape {
    let u = [0.1, 0.2, 0.3, 0.2][m.f];
    Shape::one((m.back + 0.04, u, 1.12 - 0.04 * (m.f % 2) as f32))
}

/// A green tick growing on the board.
fn tick_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (f, u, _) = a.hand();
    let (x, y, _) = a.at(f + 0.0, u, 0.0);
    if a.f() >= 1 {
        r.on_front(y, (x - 0.12, x - 0.06), (1.02, 1.06), LEAF);
        r.on_front(y, (x - 0.06, x + 0.12), (1.0, 1.04), LEAF);
    }
}
