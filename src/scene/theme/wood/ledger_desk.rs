//! A ranger's desk with a ledger, a green lamp and a wall clock, and what
//! agents do at it.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{BARK, BRASS, CREAM, GREEN, IRON, PINE, RED, disc};
use crate::scene::uses::{Action, Uses, act, prop};

const INK: Rgb = (36, 48, 92);

pub static PROP: Prop = Prop {
    name: "wood: ledger desk",
    size: (1.8, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.7),
        draw: side,
    }),
    uses: USES,
};

/// A desk with a drawer pedestal, a brass-footed lamp with a green shade, an
/// open ledger, an inkwell and a stamp, under a round wall clock.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.7;

    // The clock hangs on the wall behind the desk.
    let clock = (x + 0.9, 1.5);
    disc(r, y + 0.1, clock, 0.2, BRASS);
    disc(r, y + 0.101, clock, 0.16, CREAM);
    r.on_front(
        y + 0.102,
        (clock.0 - 0.01, clock.0 + 0.01),
        (clock.1, clock.1 + 0.12),
        IRON,
    );
    r.on_front(
        y + 0.102,
        (clock.0, clock.0 + 0.08),
        (clock.1 - 0.01, clock.1 + 0.01),
        IRON,
    );

    for lx in [x + 0.05, x + 1.65] {
        r.cuboid(
            (lx, lx + 0.1),
            (face - 0.12, face - 0.02),
            (0.0, DESK_TOP - 0.1),
            BARK,
        );
        r.cuboid(
            (lx, lx + 0.1),
            (y + 0.12, y + 0.22),
            (0.0, DESK_TOP - 0.1),
            BARK,
        );
    }
    r.cuboid(
        (x + 1.1, x + 1.75),
        (y + 0.1, face - 0.02),
        (0.0, DESK_TOP - 0.1),
        dark(PINE),
    );
    for z in [0.04, 0.26, 0.48] {
        r.on_front(face - 0.02, (x + 1.15, x + 1.7), (z, z + 0.2), PINE);
        r.on_front(
            face - 0.019,
            (x + 1.38, x + 1.47),
            (z + 0.09, z + 0.11),
            BRASS,
        );
    }
    r.cuboid(
        (x, x + 1.8),
        (y + 0.08, face + 0.02),
        (DESK_TOP - 0.1, DESK_TOP),
        PINE,
    );
    r.on_front(
        face + 0.02,
        (x, x + 1.8),
        (DESK_TOP - 0.1, DESK_TOP - 0.08),
        light(PINE),
    );
    r.on_front(
        face - 0.02,
        (x + 0.15, x + 1.08),
        (DESK_TOP - 0.2, DESK_TOP - 0.11),
        dark(PINE),
    );

    // The lamp, ledger and desk things.
    let top = DESK_TOP;
    r.cuboid(
        (x + 0.12, x + 0.3),
        (y + 0.2, y + 0.34),
        (top, top + 0.05),
        BRASS,
    );
    r.cuboid(
        (x + 0.19, x + 0.23),
        (y + 0.25, y + 0.29),
        (top + 0.05, top + 0.36),
        BRASS,
    );
    r.cuboid(
        (x + 0.08, x + 0.36),
        (y + 0.2, y + 0.38),
        (top + 0.36, top + 0.5),
        GREEN,
    );
    r.on_front(
        y + 0.38,
        (x + 0.08, x + 0.36),
        (top + 0.36, top + 0.4),
        (255, 226, 130),
    );
    r.cuboid(
        (x + 0.55, x + 1.15),
        (y + 0.26, y + 0.56),
        (top, top + 0.03),
        RED,
    );
    r.cuboid(
        (x + 0.58, x + 1.12),
        (y + 0.28, y + 0.54),
        (top + 0.03, top + 0.05),
        CREAM,
    );
    r.on_front(
        y + 0.54,
        (x + 0.84, x + 0.86),
        (top + 0.03, top + 0.05),
        dark(CREAM),
    );
    for k in 0..3 {
        let ly = y + 0.34 + 0.07 * k as f32;
        r.flat(
            (x + 0.62, x + 0.8),
            (ly, ly + 0.012),
            top + 0.05,
            (120, 120, 130),
        );
        r.flat(
            (x + 0.9, x + 1.08),
            (ly, ly + 0.012),
            top + 0.05,
            (120, 120, 130),
        );
    }
    r.cuboid(
        (x + 1.3, x + 1.4),
        (y + 0.3, y + 0.4),
        (top, top + 0.1),
        INK,
    );
    r.cuboid(
        (x + 1.34, x + 1.36),
        (y + 0.34, y + 0.36),
        (top + 0.1, top + 0.3),
        CREAM,
    );
    r.cuboid(
        (x + 1.46, x + 1.62),
        (y + 0.4, y + 0.54),
        (top, top + 0.1),
        RED,
    );
    r.cuboid(
        (x + 1.5, x + 1.58),
        (y + 0.44, y + 0.5),
        (top + 0.1, top + 0.18),
        BARK,
    );
    r.cuboid(
        (x + 0.2, x + 0.5),
        (y + 0.42, y + 0.56),
        (top, top + 0.07),
        CREAM,
    );
}

/// The desk end on, with its lamp and ledger.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for (u, y) in [
        (0.06, y0 + 0.04),
        (0.06, y1 - 0.14),
        (0.54, y0 + 0.04),
        (0.54, y1 - 0.14),
    ] {
        w.block(r, (u, u + 0.1), (y, y + 0.1), (0.0, DESK_TOP - 0.1), BARK);
    }
    w.block(r, (0.02, 0.62), (y0, y1), (DESK_TOP - 0.1, DESK_TOP), PINE);
    let (a, b) = w.out(0.08, 0.6);
    r.on_front(y1, (a, b), (DESK_TOP - 0.1, DESK_TOP - 0.08), light(PINE));
    w.block(
        r,
        (0.1, 0.3),
        (y0 + 0.1, y0 + 0.28),
        (DESK_TOP, DESK_TOP + 0.05),
        BRASS,
    );
    w.block(
        r,
        (0.17, 0.23),
        (y0 + 0.17, y0 + 0.21),
        (DESK_TOP + 0.05, DESK_TOP + 0.36),
        BRASS,
    );
    w.block(
        r,
        (0.08, 0.32),
        (y0 + 0.12, y0 + 0.3),
        (DESK_TOP + 0.36, DESK_TOP + 0.5),
        GREEN,
    );
    w.block(
        r,
        (0.22, 0.52),
        (y0 + 0.4, y0 + 0.8),
        (DESK_TOP, DESK_TOP + 0.03),
        RED,
    );
    w.block(
        r,
        (0.24, 0.5),
        (y0 + 0.42, y0 + 0.78),
        (DESK_TOP + 0.03, DESK_TOP + 0.05),
        CREAM,
    );
    w.block(
        r,
        (0.4, 0.5),
        (y1 - 0.24, y1 - 0.14),
        (DESK_TOP, DESK_TOP + 0.1),
        INK,
    );
    w.block(
        r,
        (0.44, 0.46),
        (y1 - 0.2, y1 - 0.18),
        (DESK_TOP + 0.1, DESK_TOP + 0.3),
        CREAM,
    );
}

const WRITE: gesture::Gesture =
    gesture::Gesture::new("wood ledger desk: write", shape_write, draw_quill);

const STAMP: gesture::Gesture =
    gesture::Gesture::new("wood ledger desk: stamp", shape_stamp, draw_stamp);

/// How far the desk's users stand from its face, in tiles.
const BACK: f32 = 0.3;

pub const USES: Uses = prop(
    &[0.9, 1.25],
    &[
        Action::Solo(act(WRITE, 0.0, BACK)),
        Action::Solo(act(STAMP, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, BACK)),
    ],
);

fn shape_write(m: &Moment) -> Shape {
    let u = [-0.12, -0.04, 0.04, 0.12][m.f];
    Shape::one((0.46, u, DESK_TOP + 0.14)).leaning((0.05, 0.06))
}

fn draw_quill(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let hand = a.hand();
        a.rod(
            r,
            (hand.0, hand.1, hand.2 - 0.02),
            (hand.0 + 0.05, hand.1 + 0.02, hand.2 + 0.2),
            0.01,
            CREAM,
        );
        a.rod(
            r,
            (hand.0 + 0.02, hand.1, hand.2 - 0.06),
            (hand.0 + 0.03, hand.1, hand.2 - 0.12),
            0.008,
            IRON,
        );
    }
}

const STAMPS: [f32; 4] = [1.15, 1.0, DESK_TOP + 0.12, 1.05];

fn shape_stamp(m: &Moment) -> Shape {
    Shape::one((0.46, -0.1, STAMPS[m.f])).leaning((0.04, 0.04))
}

fn draw_stamp(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let hand = a.hand();
        a.card(
            r,
            (hand.0, hand.1),
            (0.08, 0.08),
            (hand.2 - 0.14, hand.2),
            RED,
        );
        a.card(
            r,
            (hand.0, hand.1),
            (0.04, 0.04),
            (hand.2, hand.2 + 0.08),
            BARK,
        );
    }
}
