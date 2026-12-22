//! A writing desk with a typewriter, an inkwell and a banker's lamp, which
//! agents type and write letters at.

use super::decor::{BRASS, CREAM, INK, MAHOGANY, WALNUT};
use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const LEATHER: Rgb = (46, 88, 64);
const SHADE: Rgb = (30, 110, 74);

pub static PROP: Prop = Prop {
    name: "carpet: writing desk",
    size: (1.5, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.5, 0.7),
        draw: side,
    }),
    uses: USES,
};

/// Both hands working the keys in turn, and the paper creeping up.
const TYPE: Gesture = Gesture::new(
    "carpet: type",
    |m| {
        let dip = |on: bool| if on { 0.86 } else { 0.9 };
        let left = m.f % 2 == 0;
        Shape::both([
            (m.back + 0.2, 0.1, dip(!left)),
            (m.back + 0.2, -0.08, dip(left)),
        ])
        .leaning((0.03, 0.0))
    },
    |a, r, layer| {
        if layer == Layer::Behind {
            let rise = [0.0, 0.02, 0.04, 0.06][a.f()];
            let plane = a.back() + 0.4;
            let (x, y, _) = a.at(plane, 0.0, 0.0);
            r.on_front(y, (x - 0.12, x + 0.12), (1.2, 1.2 + rise), CREAM);
        }
    },
);

/// Writing a letter with a quill.
const WRITE: Gesture = Gesture::new(
    "carpet: write letter",
    |m| {
        let u = [0.0, 0.05, 0.1, 0.05][m.f];
        Shape::one((m.back + 0.25, u, DESK_TOP + 0.08)).leaning((0.04, 0.02))
    },
    |a, r, layer| {
        if layer == Layer::Body {
            let hand = a.hand();
            let tip = (hand.0 + 0.01, hand.1 - 0.02, DESK_TOP + 0.01);
            a.rod(
                r,
                tip,
                (hand.0 - 0.05, hand.1 + 0.08, hand.2 + 0.2),
                0.012,
                CREAM,
            );
            a.rod(r, tip, (hand.0, hand.1, DESK_TOP + 0.03), 0.01, INK);
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(TYPE),
        first: None,
    },
    ..prop(
        &[0.8],
        &[
            Action::Solo(act(TYPE, 0.0, REACH_BACK)),
            Action::Solo(act(WRITE, -0.45, REACH_BACK)),
        ],
    )
};

/// A desk with a drawer pedestal, a leather top, a typewriter with a sheet in
/// it, a quill and inkwell, a banker's lamp and a pile of letters.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.7;
    for lx in [x + 0.06, x + 1.36] {
        r.cuboid(
            (lx, lx + 0.08),
            (face - 0.12, face - 0.04),
            (0.0, DESK_TOP - 0.08),
            dark(WALNUT),
        );
    }
    r.cuboid(
        (x + 0.06, x + 0.5),
        (y + 0.06, face - 0.06),
        (0.0, DESK_TOP - 0.08),
        WALNUT,
    );
    for i in 0..3 {
        let z = 0.06 + i as f32 * 0.21;
        r.on_front(
            face - 0.06,
            (x + 0.1, x + 0.46),
            (z, z + 0.18),
            light(WALNUT),
        );
        r.on_front(
            face - 0.06,
            (x + 0.24, x + 0.32),
            (z + 0.08, z + 0.1),
            BRASS,
        );
    }
    r.cuboid(
        (x, x + 1.5),
        (y, face),
        (DESK_TOP - 0.08, DESK_TOP),
        MAHOGANY,
    );
    r.flat(
        (x + 0.12, x + 1.38),
        (y + 0.14, face - 0.1),
        DESK_TOP,
        LEATHER,
    );

    // The typewriter: a black body, a sheet in the carriage and rows of keys.
    let (tx, ty) = (x + 0.58, y + 0.22);
    r.cuboid(
        (tx, tx + 0.44),
        (ty, ty + 0.26),
        (DESK_TOP, DESK_TOP + 0.1),
        INK,
    );
    r.cuboid(
        (tx - 0.02, tx + 0.46),
        (ty + 0.02, ty + 0.12),
        (DESK_TOP + 0.1, DESK_TOP + 0.18),
        dark(INK),
    );
    r.cuboid(
        (tx + 0.1, tx + 0.34),
        (ty + 0.05, ty + 0.08),
        (DESK_TOP + 0.18, DESK_TOP + 0.42),
        CREAM,
    );
    for line in 0..3 {
        let z = DESK_TOP + 0.24 + line as f32 * 0.05;
        r.on_front(
            ty + 0.08,
            (tx + 0.14, tx + 0.28 - line as f32 * 0.03),
            (z, z + 0.012),
            (120, 116, 126),
        );
    }
    for row in 0..3 {
        let z = DESK_TOP + 0.02 + row as f32 * 0.025;
        for k in 0..7 {
            let kx = tx + 0.05 + k as f32 * 0.05 + row as f32 * 0.01;
            r.on_front(ty + 0.26, (kx, kx + 0.03), (z, z + 0.02), CREAM);
        }
    }

    // A quill in an inkwell, a pile of letters and a banker's lamp.
    r.cuboid(
        (x + 1.12, x + 1.2),
        (face - 0.3, face - 0.22),
        (DESK_TOP, DESK_TOP + 0.07),
        (30, 40, 70),
    );
    r.quad(
        [
            (x + 1.15, face - 0.26, DESK_TOP + 0.07),
            (x + 1.17, face - 0.26, DESK_TOP + 0.07),
            (x + 1.3, face - 0.26, DESK_TOP + 0.34),
            (x + 1.26, face - 0.26, DESK_TOP + 0.34),
        ],
        CREAM,
    );
    r.cuboid(
        (x + 1.24, x + 1.42),
        (y + 0.2, y + 0.44),
        (DESK_TOP, DESK_TOP + 0.07),
        CREAM,
    );
    r.cuboid(
        (x + 1.26, x + 1.4),
        (y + 0.22, y + 0.42),
        (DESK_TOP + 0.07, DESK_TOP + 0.1),
        (232, 214, 170),
    );
    r.cuboid(
        (x + 0.1, x + 0.26),
        (y + 0.2, y + 0.34),
        (DESK_TOP, DESK_TOP + 0.04),
        BRASS,
    );
    r.cuboid(
        (x + 0.16, x + 0.2),
        (y + 0.25, y + 0.29),
        (DESK_TOP + 0.04, DESK_TOP + 0.22),
        BRASS,
    );
    r.cuboid(
        (x + 0.08, x + 0.3),
        (y + 0.16, y + 0.36),
        (DESK_TOP + 0.22, DESK_TOP + 0.34),
        SHADE,
    );
    r.on_front(
        y + 0.36,
        (x + 0.1, x + 0.28),
        (DESK_TOP + 0.22, DESK_TOP + 0.25),
        light(SHADE),
    );
}

/// The desk side on, its top laid out with the same things.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for dy in [0.06, 1.36] {
        w.block(
            r,
            (0.06, 0.14),
            (y0 + dy, y0 + dy + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(WALNUT),
        );
        w.block(
            r,
            (0.54, 0.62),
            (y0 + dy, y0 + dy + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(WALNUT),
        );
    }
    w.block(
        r,
        (0.08, 0.5),
        (y0 + 0.06, y0 + 0.5),
        (0.0, DESK_TOP - 0.08),
        WALNUT,
    );
    w.block(
        r,
        (0.0, 0.7),
        (y0, y1),
        (DESK_TOP - 0.08, DESK_TOP),
        MAHOGANY,
    );
    let (l0, l1) = w.out(0.1, 0.6);
    r.flat((l0, l1), (y0 + 0.1, y1 - 0.1), DESK_TOP, LEATHER);
    let ty = y0 + 0.58;
    w.block(
        r,
        (0.22, 0.48),
        (ty, ty + 0.44),
        (DESK_TOP, DESK_TOP + 0.1),
        INK,
    );
    w.block(
        r,
        (0.25, 0.45),
        (ty + 0.04, ty + 0.4),
        (DESK_TOP + 0.1, DESK_TOP + 0.18),
        dark(INK),
    );
    w.block(
        r,
        (0.32, 0.36),
        (ty + 0.1, ty + 0.34),
        (DESK_TOP + 0.18, DESK_TOP + 0.42),
        CREAM,
    );
    w.block(
        r,
        (0.15, 0.3),
        (y0 + 0.1, y0 + 0.26),
        (DESK_TOP, DESK_TOP + 0.04),
        BRASS,
    );
    w.block(
        r,
        (0.2, 0.25),
        (y0 + 0.16, y0 + 0.2),
        (DESK_TOP + 0.04, DESK_TOP + 0.22),
        BRASS,
    );
    w.block(
        r,
        (0.12, 0.34),
        (y0 + 0.08, y0 + 0.3),
        (DESK_TOP + 0.22, DESK_TOP + 0.34),
        SHADE,
    );
    w.block(
        r,
        (0.3, 0.5),
        (y1 - 0.34, y1 - 0.14),
        (DESK_TOP, DESK_TOP + 0.07),
        CREAM,
    );
}
