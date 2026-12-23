//! A three-tier cake stand of cupcakes, which test agents taste from.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::pink::art::{
    BERRY, BLUSH, BUTTER, CREAM, GOLD, HOT, LAVENDER, MINT, WHITE,
};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const TASTE: Gesture = Gesture::new("pink: taste cupcake", taste_shape, taste_draw);

pub static PROP: Prop = Prop {
    name: "pink: cupcake stand",
    size: (1.1, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.55),
        draw: side,
    }),
    uses: prop(&[0.55], &[Action::Solo(act(TASTE, 0.0, REACH_BACK))]),
};

/// The frosting colours, and the paper cases they sit in.
const FROSTING: [Rgb; 3] = [HOT, LAVENDER, MINT];
const CASES: [Rgb; 3] = [BUTTER, BLUSH, WHITE];

/// How high each plate stands, and half its width, from the bottom tier up.
const PLATES: [(f32, f32); 3] = [(0.3, 0.5), (0.72, 0.36), (1.12, 0.22)];

/// A cupcake with its middle at `(x, y)` standing on `z`: a cased base, a
/// swirl of frosting in three narrowing layers, and a cherry.
fn cupcake(r: &mut Raster, (x, y): (f32, f32), z: f32, k: usize) {
    let (case, cream) = (CASES[k % 3], FROSTING[(k + k / 3) % 3]);
    r.cuboid(
        (x - 0.065, x + 0.065),
        (y - 0.05, y + 0.05),
        (z, z + 0.09),
        case,
    );
    r.on_front(y + 0.05, (x - 0.035, x - 0.02), (z, z + 0.09), dark(case));
    r.on_front(y + 0.05, (x + 0.02, x + 0.035), (z, z + 0.09), dark(case));
    r.cuboid(
        (x - 0.08, x + 0.08),
        (y - 0.06, y + 0.06),
        (z + 0.09, z + 0.15),
        cream,
    );
    r.cuboid(
        (x - 0.06, x + 0.06),
        (y - 0.045, y + 0.045),
        (z + 0.15, z + 0.2),
        light(cream),
    );
    r.cuboid(
        (x - 0.035, x + 0.035),
        (y - 0.03, y + 0.03),
        (z + 0.2, z + 0.25),
        cream,
    );
    r.cuboid(
        (x - 0.015, x + 0.015),
        (y - 0.015, y + 0.015),
        (z + 0.25, z + 0.29),
        BERRY,
    );
}

/// A round plate of `half` width centred on `(x, y)` at `z`, with a gold rim.
fn plate(r: &mut Raster, (x, y): (f32, f32), z: f32, half: f32, depth: f32) {
    r.cuboid(
        (x - half, x + half),
        (y - depth, y + depth),
        (z, z + 0.04),
        GOLD,
    );
    r.cuboid(
        (x - half + 0.03, x + half - 0.03),
        (y - depth + 0.03, y + depth - 0.03),
        (z + 0.04, z + 0.045),
        CREAM,
    );
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let (cx, mid) = (x + 0.55, y + 0.28);
    r.cuboid(
        (cx - 0.03, cx + 0.03),
        (mid - 0.03, mid + 0.03),
        (0.0, 1.15),
        dark(GOLD),
    );
    r.cuboid(
        (cx - 0.16, cx + 0.16),
        (mid - 0.12, mid + 0.12),
        (0.0, 0.05),
        GOLD,
    );
    for (tier, &(z, half)) in PLATES.iter().enumerate() {
        plate(r, (cx, mid), z, half, 0.24);
        let n = [4, 3, 2][tier];
        for i in 0..n {
            let span = 2.0 * half - 0.26;
            let at = cx - half + 0.13 + span * i as f32 / (n - 1) as f32;
            cupcake(r, (at, mid), z + 0.045, tier * 3 + i);
        }
    }
    r.cuboid(
        (cx - 0.03, cx + 0.03),
        (mid - 0.03, mid + 0.03),
        (1.4, 1.46),
        HOT,
    );
}

fn side(r: &mut Raster, w: Against) {
    let mid = (w.foot.y0 + w.foot.y1) / 2.0;
    let (cx, _) = w.out(0.28, 0.28);
    w.block(
        r,
        (0.25, 0.31),
        (mid - 0.03, mid + 0.03),
        (0.0, 1.15),
        dark(GOLD),
    );
    w.block(r, (0.12, 0.44), (mid - 0.16, mid + 0.16), (0.0, 0.05), GOLD);
    for (tier, &(z, half)) in PLATES.iter().enumerate() {
        w.block(
            r,
            (0.28 - 0.24, 0.28 + 0.24),
            (mid - half, mid + half),
            (z, z + 0.04),
            GOLD,
        );
        let n = [4, 3, 2][tier];
        for i in 0..n {
            let span = 2.0 * half - 0.26;
            let at = mid - half + 0.13 + span * i as f32 / (n - 1) as f32;
            cupcake(r, (cx, at), z + 0.045, tier * 3 + i);
        }
    }
    w.block(r, (0.25, 0.31), (mid - 0.03, mid + 0.03), (1.4, 1.46), HOT);
}

fn taste_shape(m: &Moment) -> Shape {
    let (u, z) = [(0.1, 0.75), (0.24, 1.0), (0.26, 1.15), (0.26, 1.12)][m.f];
    Shape::one((m.back + 0.02, u, z))
}

/// The cupcake in the agent's hand, bitten on the last frame.
fn taste_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, u, z) = a.hand();
    let (x, y, _) = a.at(f + 0.04, u, 0.0);
    let bitten = a.f() == 3;
    r.cuboid(
        (x - 0.05, x + 0.05),
        (y - 0.04, y + 0.04),
        (z - 0.05, z + 0.01),
        BUTTER,
    );
    let top = if bitten { z + 0.04 } else { z + 0.1 };
    r.cuboid(
        (x - 0.06, x + 0.06),
        (y - 0.05, y + 0.05),
        (z + 0.01, top),
        HOT,
    );
}
