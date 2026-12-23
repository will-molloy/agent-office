//! A table of paper stacks and a heart stamp, which review agents stamp approvals with.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark};
use crate::scene::theme::pink::art::{
    self, BERRY, BLUSH, CREAM, GOLD, HEART_SMALL, HOT, LAVENDER, MINT, WHITE,
};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const STAMP: Gesture = Gesture::new("pink: stamp approval", stamp_shape, stamp_draw);

pub static PROP: Prop = Prop {
    name: "pink: stamp table",
    size: (1.6, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.6),
        draw: side,
    }),
    uses: prop(&[0.5], &[Action::Solo(act(STAMP, 0.0, REACH_BACK))]),
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.6;
    for lx in [x + 0.06, x + 1.48] {
        r.cuboid(
            (lx, lx + 0.06),
            (face - 0.1, face - 0.04),
            (0.0, DESK_TOP - 0.06),
            GOLD,
        );
    }
    r.cuboid(
        (x, x + 1.6),
        (y, face),
        (DESK_TOP - 0.06, DESK_TOP),
        LAVENDER,
    );
    r.on_front(
        face,
        (x + 0.1, x + 1.5),
        (DESK_TOP - 0.05, DESK_TOP - 0.02),
        dark(LAVENDER),
    );
    for (k, sx) in [(0, x + 1.05), (1, x + 1.25)] {
        let h = 0.1 + 0.05 * k as f32;
        r.cuboid(
            (sx, sx + 0.17),
            (y + 0.14, y + 0.4),
            (DESK_TOP, DESK_TOP + h),
            CREAM,
        );
        r.on_front(
            y + 0.4,
            (sx, sx + 0.17),
            (DESK_TOP + h * 0.5, DESK_TOP + h * 0.5 + 0.015),
            BLUSH,
        );
    }
    r.cuboid(
        (x + 0.1, x + 0.34),
        (y + 0.2, y + 0.42),
        (DESK_TOP, DESK_TOP + 0.02),
        WHITE,
    );
    r.cuboid(
        (x + 0.48, x + 0.7),
        (y + 0.2, y + 0.42),
        (DESK_TOP, DESK_TOP + 0.02),
        MINT,
    );
    art::heart(r, y + 0.42, (x + 0.59, DESK_TOP + 0.02), HEART_SMALL, HOT);
    r.cuboid(
        (x + 0.82, x + 0.94),
        (y + 0.26, y + 0.36),
        (DESK_TOP, DESK_TOP + 0.05),
        BERRY,
    );
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for ly in [y0 + 0.06, y1 - 0.12] {
        w.block(
            r,
            (0.5, 0.56),
            (ly, ly + 0.06),
            (0.0, DESK_TOP - 0.06),
            GOLD,
        );
    }
    w.block(
        r,
        (0.0, 0.6),
        (y0, y1),
        (DESK_TOP - 0.06, DESK_TOP),
        LAVENDER,
    );
    w.block(
        r,
        (0.3, 0.5),
        (y0 + 0.2, y0 + 0.4),
        (DESK_TOP, DESK_TOP + 0.15),
        CREAM,
    );
    w.block(
        r,
        (0.1, 0.24),
        (y0 + 0.5, y0 + 0.64),
        (DESK_TOP, DESK_TOP + 0.05),
        BERRY,
    );
}

/// The stamp's head, at the height of the paper on frame `f`.
fn stamp_shape(m: &Moment) -> Shape {
    let z = [
        DESK_TOP + 0.3,
        DESK_TOP + 0.12,
        DESK_TOP + 0.04,
        DESK_TOP + 0.2,
    ][m.f];
    let sink = if m.f == 2 { 0.04 } else { 0.0 };
    Shape::one((m.back + 0.18, 0.22, z)).leaning((0.06, sink))
}

/// The stamp in the hand and the heart it leaves.
fn stamp_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, u, z) = a.hand();
    let frame = a.f();
    match layer {
        Layer::Body => {
            a.card(r, (f + 0.02, u), (0.1, 0.1), (z, z + 0.05), BERRY);
            a.card(r, (f + 0.02, u), (0.05, 0.05), (z + 0.05, z + 0.12), BLUSH);
        }
        Layer::Behind if frame >= 2 => {
            let (x, y, _) = a.at(f + 0.02, u, 0.0);
            r.flat(
                (x - 0.07, x + 0.07),
                (y - 0.05, y + 0.05),
                DESK_TOP + 0.02,
                HOT,
            );
        }
        _ => {}
    }
}
