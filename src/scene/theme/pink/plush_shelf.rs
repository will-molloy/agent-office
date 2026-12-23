//! A shelf of plush toys, which idle agents cuddle.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::pink::art::{
    BLUSH, BUTTER, CHARCOAL, CREAM, GOLD, HOT, LAVENDER, MINT, WHITE,
};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const HUG: Gesture = Gesture::new("pink: hug plush", hug_shape, hug_draw);

pub static PROP: Prop = Prop {
    name: "pink: plush shelf",
    size: (1.5, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.4),
        draw: side,
    }),
    uses: prop(&[0.75], &[Action::Solo(act(HUG, 0.0, REACH_BACK))]),
};

const FURS: [Rgb; 5] = [CREAM, BLUSH, LAVENDER, BUTTER, MINT];

/// A bear or bunny sitting on `z` at `x`, on the plane `y`: the fur picks the animal.
fn toy(r: &mut Raster, y: f32, x: f32, z: f32, k: usize) {
    let fur = FURS[k % FURS.len()];
    let bunny = k % 2 == 1;
    r.on_front(y, (x - 0.1, x + 0.1), (z, z + 0.16), fur);
    r.on_front(y, (x - 0.08, x + 0.08), (z + 0.16, z + 0.3), light(fur));
    let ear = if bunny { 0.16 } else { 0.06 };
    for s in [-1.0, 1.0] {
        let ex = x + s * 0.055;
        r.on_front(y, (ex - 0.025, ex + 0.025), (z + 0.3, z + 0.3 + ear), fur);
        if bunny {
            r.on_front(y, (ex - 0.01, ex + 0.01), (z + 0.32, z + 0.4), HOT);
        }
        r.on_front(
            y,
            (x + s * 0.03 - 0.01, x + s * 0.03 + 0.01),
            (z + 0.22, z + 0.25),
            CHARCOAL,
        );
    }
    r.on_front(
        y,
        (x - 0.02, x + 0.02),
        (z + 0.18, z + 0.21),
        if bunny { HOT } else { dark(fur) },
    );
    r.on_front(y, (x - 0.035, x + 0.035), (z + 0.07, z + 0.1), HOT);
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.4;
    r.cuboid((x, x + 1.5), (y, face), (0.0, 1.55), WHITE);
    for row in 0..3 {
        let z = 0.1 + row as f32 * 0.5;
        r.cuboid((x + 0.04, x + 1.46), (y, face + 0.04), (z - 0.04, z), GOLD);
    }
    for row in 0..3 {
        let z = 0.1 + row as f32 * 0.5;
        r.on_front(face, (x + 0.06, x + 1.44), (z, z + 0.46), BLUSH);
        for col in 0..4 {
            toy(r, face, x + 0.2 + col as f32 * 0.36, z, row * 2 + col);
        }
    }
    r.cuboid((x, x + 1.5), (y, face), (1.55, 1.6), HOT);
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.4), (y0, y1), (0.0, 1.55), WHITE);
    for row in 0..3 {
        let z = 0.1 + row as f32 * 0.5;
        let (a, b) = w.out(0.36, 0.4);
        r.on_front(y1, (a.min(b), a.max(b)), (z, z + 0.46), BLUSH);
    }
    w.block(r, (0.0, 0.4), (y0, y1), (1.55, 1.6), HOT);
    let (a, b) = w.out(0.0, 0.4);
    for (k, dy) in [0.28, 0.62].into_iter().enumerate() {
        toy(r, y0 + dy, (a + b) / 2.0, 1.6, k);
    }
}

fn hug_shape(m: &Moment) -> Shape {
    let squeeze = if m.f % 2 == 1 { 0.03 } else { 0.0 };
    Shape::both([
        (0.2 - squeeze, 0.13 - squeeze, 0.74),
        (0.2 - squeeze, -0.13 + squeeze, 0.74),
    ])
    .leaning((0.04, 0.0))
}

/// The plush held against the chest.
fn hug_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let squeeze = if a.f() % 2 == 1 { 0.02 } else { 0.0 };
    let (x, y, _) = a.at(0.2, 0.0, 0.0);
    let (z, w) = (0.62, 0.11 - squeeze);
    r.cuboid((x - w, x + w), (y - 0.04, y + 0.04), (z, z + 0.26), BLUSH);
    r.cuboid(
        (x - 0.08, x + 0.08),
        (y - 0.04, y + 0.04),
        (z + 0.26, z + 0.38),
        light(BLUSH),
    );
    for s in [-1.0, 1.0] {
        let ex = x + s * 0.06;
        r.cuboid(
            (ex - 0.025, ex + 0.025),
            (y - 0.03, y + 0.03),
            (z + 0.38, z + 0.45),
            BLUSH,
        );
    }
    r.on_front(
        y + 0.045,
        (x - 0.045, x - 0.025),
        (z + 0.3, z + 0.33),
        CHARCOAL,
    );
    r.on_front(
        y + 0.045,
        (x + 0.025, x + 0.045),
        (z + 0.3, z + 0.33),
        CHARCOAL,
    );
}
