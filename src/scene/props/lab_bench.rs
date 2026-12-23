//! A Research room lab bench, from the front and side on, and what agents do at it.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, Rgb, light};
use crate::scene::uses::{Action, Uses, act, prop};

const TUBES: [Rgb; 3] = [(240, 200, 60), (90, 210, 220), (230, 80, 70)];
const BOTTLES: [Rgb; 4] = [
    (150, 90, 200),
    (90, 170, 220),
    (230, 150, 60),
    (110, 190, 110),
];

/// A lab bench: cupboards under a dark top, a shelf of reagent bottles at its
/// back, and a microscope, flasks and a rack of test tubes on it.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 1.8), (y, y + 0.6), (0.0, DESK_TOP - 0.06), p.paper);
    for door in 0..3 {
        let dx = x + 0.08 + door as f32 * 0.58;
        r.on_front(y + 0.6, (dx, dx + 0.5), (0.1, 0.7), light(p.metal));
        r.on_front(y + 0.6, (dx + 0.2, dx + 0.3), (0.6, 0.64), p.dark);
    }
    r.cuboid(
        (x, x + 1.8),
        (y, y + 0.6),
        (DESK_TOP - 0.06, DESK_TOP),
        p.dark,
    );
    let z = DESK_TOP;
    r.cuboid((x, x + 1.8), (y, y + 0.1), (z, SHARED_Z), light(p.metal));
    r.cuboid((x, x + 1.8), (y, y + 0.22), (1.3, 1.34), p.metal);
    for (i, bottle) in BOTTLES.into_iter().enumerate() {
        let bx = x + 0.2 + i as f32 * 0.4;
        r.cuboid((bx, bx + 0.14), (y + 0.04, y + 0.18), (1.34, 1.52), bottle);
    }
    r.cuboid(
        (x + 0.15, x + 0.45),
        (y + 0.15, y + 0.4),
        (z, z + 0.05),
        p.dark,
    );
    r.cuboid(
        (x + 0.25, x + 0.35),
        (y + 0.15, y + 0.25),
        (z, z + 0.42),
        p.metal,
    );
    r.cuboid(
        (x + 0.2, x + 0.4),
        (y + 0.2, y + 0.35),
        (z + 0.32, z + 0.4),
        p.dark,
    );
    for (i, liquid) in p.flasks.into_iter().enumerate() {
        let fx = x + 0.7 + i as f32 * 0.25;
        r.cuboid((fx, fx + 0.16), (y + 0.2, y + 0.36), (z, z + 0.16), liquid);
        let neck = (y + 0.24, y + 0.32);
        r.cuboid((fx + 0.04, fx + 0.12), neck, (z + 0.16, z + 0.3), p.paper);
    }
    r.cuboid(
        (x + 1.45, x + 1.7),
        (y + 0.2, y + 0.4),
        (z, z + 0.08),
        p.wood,
    );
    for (i, liquid) in TUBES.into_iter().enumerate() {
        let tx = x + 1.48 + i as f32 * 0.07;
        r.cuboid(
            (tx, tx + 0.04),
            (y + 0.27, y + 0.31),
            (z + 0.08, z + 0.24),
            liquid,
        );
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.6), (y0, y1), (0.0, DESK_TOP - 0.06), p.paper);
    let (d0, d1) = w.out(0.1, 0.5);
    r.on_front(y1, (d0, d1), (0.1, 0.7), light(p.metal));
    r.on_front(y1, (d0, d1), (0.38, 0.42), p.metal);
    w.block(r, (0.0, 0.6), (y0, y1), (DESK_TOP - 0.06, DESK_TOP), p.dark);
    let z = DESK_TOP;
    w.block(r, (0.0, 0.1), (y0, y1), (z, SHARED_Z), light(p.metal));
    w.block(r, (0.0, 0.22), (y0, y1), (1.3, 1.34), p.metal);
    for (i, bottle) in BOTTLES.into_iter().enumerate() {
        let by = y0 + 0.2 + i as f32 * 0.4;
        w.block(r, (0.04, 0.18), (by, by + 0.14), (1.34, 1.52), bottle);
    }
    w.block(
        r,
        (0.15, 0.4),
        (y0 + 0.15, y0 + 0.45),
        (z, z + 0.05),
        p.dark,
    );
    w.block(
        r,
        (0.15, 0.25),
        (y0 + 0.25, y0 + 0.35),
        (z, z + 0.42),
        p.metal,
    );
    w.block(
        r,
        (0.2, 0.35),
        (y0 + 0.2, y0 + 0.4),
        (z + 0.32, z + 0.4),
        p.dark,
    );
    for (i, liquid) in p.flasks.into_iter().enumerate() {
        let fy = y0 + 0.7 + i as f32 * 0.25;
        w.block(r, (0.2, 0.36), (fy, fy + 0.16), (z, z + 0.16), liquid);
        let neck = (fy + 0.04, fy + 0.12);
        w.block(r, (0.24, 0.32), neck, (z + 0.16, z + 0.3), p.paper);
    }
    w.block(r, (0.2, 0.4), (y1 - 0.35, y1 - 0.1), (z, z + 0.08), p.wood);
    for (i, liquid) in TUBES.into_iter().enumerate() {
        let ty = y1 - 0.32 + i as f32 * 0.07;
        w.block(
            r,
            (0.27, 0.31),
            (ty, ty + 0.04),
            (z + 0.08, z + 0.24),
            liquid,
        );
    }
}

const LIQUID: Rgb = (150, 230, 90);

/// A gesture at the lab bench.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Magnify,
    ShakeTube,
}

pub static PROP: Prop = Prop {
    name: "lab bench",
    size: (1.8, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.8, 0.6),
        draw: side,
    }),
    uses: USES,
};

const MAGNIFY: gesture::Gesture = gesture::Gesture::new(
    "lab bench: magnify",
    |m| shape(Gesture::Magnify, m),
    |a, r, layer| draw(Gesture::Magnify, a, r, layer),
);

const SHAKE_TUBE: gesture::Gesture = gesture::Gesture::new(
    "lab bench: shake tube",
    |m| shape(Gesture::ShakeTube, m),
    |a, r, layer| draw(Gesture::ShakeTube, a, r, layer),
);

pub const USES: Uses = prop(
    &[0.3, 0.95],
    &[
        Action::Solo(act(MAGNIFY, 0.0, 0.35)),
        Action::Solo(act(SHAKE_TUBE, 0.0, 0.35)),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::Magnify => {
            let lens = [(0.1, 0.26), (0.12, 0.28), (0.1, 0.27), (0.1, 0.25)][f];
            let z = [0.9, 0.93, 0.88, 0.9][f];
            Shape::one((lens.0, lens.1, z)).leaning((0.05, 0.03))
        }
        Gesture::ShakeTube => Shape::one((
            0.1,
            [0.26, 0.29, 0.24, 0.29][f],
            [1.08, 1.12, 1.08, 1.12][f],
        )),
    }
}

/// Draws what `g` holds that belongs in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let hand = a.hand();
    let p = r.palette;
    match (g, layer) {
        (Gesture::Magnify, Layer::Body) => {
            // A round lens on a handle, held up beside the eye.
            let (lf, lu, lz) = (hand.0 + 0.02, hand.1, hand.2 + 0.16);
            a.rod(r, hand, (lf, lu, lz - 0.09), 0.025, p.dark);
            a.card(r, (lf, lu), (0.2, 0.03), (lz - 0.1, lz + 0.1), p.dark);
            let lens = (lz - 0.06, lz + 0.06);
            a.card(r, (lf, lu), (0.12, 0.04), lens, light(p.glass));
            a.card(r, (lf, lu), (0.04, 0.05), (lz + 0.01, lz + 0.05), p.paper);
        }
        (Gesture::ShakeTube, Layer::Front) => {
            let (tf, tu, tz) = (hand.0, hand.1, hand.2 + 0.03);
            let glass = (214, 236, 246);
            a.card(r, (tf, tu), (0.06, 0.06), (tz, tz + 0.26), glass);
            a.card(r, (tf, tu), (0.06, 0.07), (tz, tz + 0.14), LIQUID);
            a.card(r, (tf, tu), (0.07, 0.07), (tz + 0.26, tz + 0.3), p.wood);
        }
        _ => {}
    }
}
