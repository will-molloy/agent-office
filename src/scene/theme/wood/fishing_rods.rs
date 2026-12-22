//! A rack of fishing rods with a landing net, a tackle box and a trout, and
//! what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::theme::wood::art::{BARK, BLUE, BRASS, CREAM, IRON, PINE, RED, bar, disc};
use crate::scene::uses::{Action, Uses, act, prop};

const BAMBOO: Rgb = (214, 170, 96);
const OLIVE: Rgb = (84, 118, 70);
const TROUT: Rgb = (150, 172, 190);
const LINE: Rgb = (240, 240, 232);
const RODS: [Rgb; 4] = [BAMBOO, RED, OLIVE, (40, 44, 56)];

pub static PROP: Prop = Prop {
    name: "wood: fishing rods",
    size: (1.3, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.4),
        draw: side,
    }),
    uses: USES,
};

/// Four rods leaning on a log rail with a landing net, a mounted trout and a
/// tackle box at their foot.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.1;
    r.cuboid((x + 0.45, x + 1.3), (y, face), (1.2, 1.28), BARK);
    r.cuboid((x + 0.45, x + 1.3), (y, face), (0.44, 0.5), BARK);
    for (i, colour) in RODS.into_iter().enumerate() {
        let (bx, tx) = (x + 0.52 + 0.1 * i as f32, x + 0.58 + 0.14 * i as f32);
        bar(r, face + 0.01, (bx, 0.0), (tx, 1.66), 0.06, colour);
        disc(r, face + 0.02, (bx + (tx - bx) * 0.45, 0.76), 0.045, BRASS);
        disc(r, face + 0.03, (bx + (tx - bx) * 0.45, 0.76), 0.02, IRON);
    }

    // The net on a hook, and the trout on a plaque.
    let (nx, nz) = (x + 0.24, 1.3);
    r.on_front(face, (nx - 0.02, nx + 0.02), (nz - 0.6, nz - 0.1), PINE);
    disc(r, face, (nx, nz), 0.24, BARK);
    disc(r, face + 0.001, (nx, nz), 0.2, (176, 196, 160));
    disc(r, face + 0.002, (nx, nz), 0.1, CREAM);
    trout(r, face, (x + 1.08, 0.88));

    // A tackle box with a brass catch.
    r.cuboid((x + 0.04, x + 0.4), (y + 0.12, y + 0.34), (0.0, 0.22), RED);
    r.on_front(y + 0.34, (x + 0.04, x + 0.4), (0.12, 0.14), dark(RED));
    r.on_front(y + 0.34, (x + 0.18, x + 0.26), (0.1, 0.18), BRASS);
    r.cuboid(
        (x + 0.12, x + 0.32),
        (y + 0.2, y + 0.26),
        (0.22, 0.27),
        BARK,
    );
}

/// A trout with a pale belly, red spots and a forked tail, centred on `(x, z)`.
fn trout(r: &mut Raster, face: f32, (x, z): (f32, f32)) {
    r.on_front(face + 0.001, (x - 0.2, x + 0.2), (z - 0.3, z + 0.3), PINE);
    r.on_front(
        face + 0.002,
        (x - 0.13, x + 0.13),
        (z - 0.25, z + 0.25),
        TROUT,
    );
    r.on_front(
        face + 0.003,
        (x - 0.13, x + 0.13),
        (z - 0.25, z - 0.14),
        CREAM,
    );
    r.on_front(
        face + 0.003,
        (x - 0.05, x + 0.05),
        (z + 0.25, z + 0.3),
        BLUE,
    );
    for dz in [0.15, 0.04, -0.06] {
        r.on_front(
            face + 0.004,
            (x - 0.03, x + 0.01),
            (z + dz, z + dz + 0.04),
            RED,
        );
    }
}

/// The rack side on, with its rods standing against the wall.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.04, 0.12), (y0 + 0.1, y1 - 0.1), (1.2, 1.28), BARK);
    w.block(r, (0.04, 0.12), (y0 + 0.1, y1 - 0.1), (0.44, 0.5), BARK);
    for (i, colour) in RODS.into_iter().enumerate() {
        let ry = y0 + 0.2 + 0.14 * i as f32;
        w.block(
            r,
            (0.08, 0.12),
            (ry, ry + 0.035),
            (0.0, 1.66 - 0.06 * i as f32),
            colour,
        );
        w.block(r, (0.06, 0.14), (ry - 0.005, ry + 0.04), (0.7, 0.78), BRASS);
    }
    w.block(r, (0.16, 0.5), (y1 - 0.34, y1 - 0.08), (0.0, 0.22), RED);
    w.block(r, (0.22, 0.4), (y1 - 0.28, y1 - 0.14), (0.22, 0.27), BARK);
    w.block(
        r,
        (0.18, 0.4),
        (y0 + 0.64, y0 + 0.82),
        (0.0, 0.1),
        (190, 140, 72),
    );
}

const CAST: gesture::Gesture =
    gesture::Gesture::new("wood fishing rods: cast", shape_cast, draw_cast);

const REEL: gesture::Gesture =
    gesture::Gesture::new("wood fishing rods: reel", shape_reel, draw_reel);

/// How far from the rack its users stand, in tiles.
const BACK: f32 = 0.9;

pub const USES: Uses = prop(
    &[0.35, 0.8],
    &[
        Action::Solo(act(CAST, 0.0, BACK)),
        Action::Solo(act(REEL, 0.0, BACK)),
    ],
);

/// The casting hand on each frame, and where the rod's tip is from it: the
/// rod goes back over the shoulder, flicks forward, follows through and dips.
const CASTS: [(Fuz, (f32, f32)); 4] = [
    ((0.06, 0.14, 1.12), (-0.2, 0.55)),
    ((0.2, 0.14, 1.3), (0.35, 0.35)),
    ((0.28, 0.14, 1.18), (0.55, 0.05)),
    ((0.24, 0.14, 1.08), (0.5, -0.1)),
];

fn shape_cast(m: &Moment) -> Shape {
    Shape::one(CASTS[m.f].0).leaning(if m.f == 1 { (0.06, 0.02) } else { (0.0, 0.0) })
}

fn draw_cast(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, hand) = (a.f(), a.hand());
    let (df, dz) = CASTS[f].1;
    let tip = (hand.0 + df, hand.1, hand.2 + dz);
    a.line(r, (hand.0 - 0.1, hand.1, hand.2 - 0.04), tip, BAMBOO);
    if f >= 2 {
        let end = (tip.0 + 0.3, tip.1, 0.5);
        a.line(r, tip, end, LINE);
    }
}

/// The cranking hand and the steadying hand while reeling in.
const CRANK: [(f32, f32); 4] = [(0.2, 1.04), (0.24, 1.0), (0.2, 0.96), (0.16, 1.0)];

fn shape_reel(m: &Moment) -> Shape {
    let (f, z) = CRANK[m.f];
    Shape::both([(f, 0.1, z), (0.3, -0.08, 1.2)]).leaning((0.03, 0.0))
}

fn draw_reel(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let hand = a.hand();
    let tip = (0.7, -0.08, 1.5);
    a.line(r, (0.0, -0.08, 1.08), tip, BAMBOO);
    a.line(r, tip, (0.9, -0.08, 0.6), LINE);
    a.card(
        r,
        (0.2, 0.0),
        (0.06, 0.06),
        (hand.2 - 0.04, hand.2 + 0.04),
        BRASS,
    );
}
