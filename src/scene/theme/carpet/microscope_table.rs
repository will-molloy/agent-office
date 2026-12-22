//! A table with a brass microscope, slides and a notebook, which agents
//! peer into and take notes at.

use super::decor::{BRASS, CREAM, GLASS, INK, OAK, PORCELAIN, WALNUT};
use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::uses::{Action, Play, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "carpet: microscope table",
    size: (1.0, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.6),
        draw: side,
    }),
    uses: USES,
};

/// Bending over the eyepiece with a hand on the focus knob.
const PEER: Gesture = Gesture::new(
    "carpet: peer through microscope",
    |m| {
        let knob = [0.98, 1.0, 0.98, 0.96][m.f];
        Shape {
            head: [0.0, 0.0, 0.015, 0.0][m.f],
            ..Shape::one((m.back + 0.2, 0.1, knob)).leaning((0.18, 0.06))
        }
    },
    |_, _, _| {},
);

/// Jotting what was seen in the notebook with a pencil.
const NOTE: Gesture = Gesture::new(
    "carpet: take notes",
    |m| {
        let u = [0.0, 0.04, 0.08, 0.04][m.f];
        Shape::one((m.back + 0.18, u, DESK_TOP + 0.08)).leaning((0.04, 0.02))
    },
    |a, r, layer| {
        if layer == Layer::Body {
            let hand = a.hand();
            let tip = (hand.0 + 0.01, hand.1 - 0.01, DESK_TOP + 0.01);
            a.rod(
                r,
                tip,
                (hand.0 - 0.04, hand.1 + 0.06, hand.2 + 0.14),
                0.01,
                (220, 170, 60),
            );
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(PEER),
        first: None,
    },
    ..prop(
        &[0.5],
        &[
            Action::Solo(act(PEER, 0.0, 0.12)),
            Action::Solo(act(NOTE, -0.32, 0.12)),
        ],
    )
};

/// A table with a brass microscope on it, a slide box, a jar and a notebook.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.6;
    for (lx, ly) in [
        (x + 0.05, y + 0.05),
        (x + 0.87, y + 0.05),
        (x + 0.05, face - 0.13),
        (x + 0.87, face - 0.13),
    ] {
        r.cuboid(
            (lx, lx + 0.08),
            (ly, ly + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(WALNUT),
        );
    }
    r.cuboid((x, x + 1.0), (y, face), (DESK_TOP - 0.08, DESK_TOP), OAK);
    r.on_front(
        face,
        (x + 0.1, x + 0.9),
        (DESK_TOP - 0.18, DESK_TOP - 0.08),
        dark(OAK),
    );

    // The microscope: a horseshoe foot, a pillar, the stage and the tube.
    let (mx, my) = (x + 0.5, y + 0.3);
    r.cuboid(
        (mx - 0.1, mx + 0.1),
        (my - 0.1, my + 0.1),
        (DESK_TOP, DESK_TOP + 0.04),
        dark(BRASS),
    );
    r.cuboid(
        (mx - 0.025, mx + 0.025),
        (my - 0.1, my - 0.05),
        (DESK_TOP + 0.04, 1.12),
        BRASS,
    );
    r.cuboid(
        (mx - 0.075, mx + 0.075),
        (my - 0.02, my + 0.08),
        (DESK_TOP + 0.12, DESK_TOP + 0.15),
        INK,
    );
    r.cuboid(
        (mx - 0.022, mx + 0.022),
        (my + 0.0, my + 0.05),
        (DESK_TOP + 0.15, DESK_TOP + 0.2),
        INK,
    );
    r.cuboid(
        (mx - 0.04, mx + 0.04),
        (my - 0.02, my + 0.06),
        (DESK_TOP + 0.2, DESK_TOP + 0.42),
        INK,
    );
    r.on_front(
        my + 0.06,
        (mx - 0.04, mx + 0.04),
        (DESK_TOP + 0.28, DESK_TOP + 0.3),
        BRASS,
    );
    r.on_front(
        my + 0.06,
        (mx - 0.04, mx + 0.04),
        (DESK_TOP + 0.38, DESK_TOP + 0.4),
        BRASS,
    );
    r.cuboid(
        (mx - 0.025, mx + 0.025),
        (my, my + 0.04),
        (DESK_TOP + 0.42, DESK_TOP + 0.5),
        dark(INK),
    );
    r.cuboid(
        (mx - 0.025, mx + 0.025),
        (my - 0.1, my - 0.02),
        (1.1, 1.14),
        BRASS,
    );
    for kx in [mx - 0.08, mx + 0.05] {
        r.cuboid(
            (kx, kx + 0.03),
            (my - 0.08, my - 0.04),
            (DESK_TOP + 0.2, DESK_TOP + 0.26),
            light(BRASS),
        );
    }

    // A box of slides, a specimen jar and the notebook with a pencil.
    r.cuboid(
        (x + 0.74, x + 0.94),
        (y + 0.2, y + 0.38),
        (DESK_TOP, DESK_TOP + 0.06),
        dark(OAK),
    );
    r.flat(
        (x + 0.77, x + 0.91),
        (y + 0.23, y + 0.35),
        DESK_TOP + 0.06,
        GLASS,
    );
    r.cuboid(
        (x + 0.68, x + 0.76),
        (y + 0.42, y + 0.5),
        (DESK_TOP, DESK_TOP + 0.12),
        GLASS,
    );
    r.cuboid(
        (x + 0.68, x + 0.76),
        (y + 0.42, y + 0.5),
        (DESK_TOP + 0.12, DESK_TOP + 0.15),
        BRASS,
    );
    r.cuboid(
        (x + 0.1, x + 0.34),
        (y + 0.24, y + 0.46),
        (DESK_TOP, DESK_TOP + 0.025),
        (140, 56, 52),
    );
    r.flat(
        (x + 0.12, x + 0.22),
        (y + 0.26, y + 0.44),
        DESK_TOP + 0.025,
        CREAM,
    );
    r.flat(
        (x + 0.22, x + 0.32),
        (y + 0.26, y + 0.44),
        DESK_TOP + 0.025,
        PORCELAIN,
    );
    r.cuboid(
        (x + 0.36, x + 0.4),
        (y + 0.3, y + 0.46),
        (DESK_TOP, DESK_TOP + 0.015),
        (220, 170, 60),
    );
}

/// The table side on, with the microscope on it.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for dy in [0.05, 0.87] {
        w.block(
            r,
            (0.05, 0.13),
            (y0 + dy, y0 + dy + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(WALNUT),
        );
        w.block(
            r,
            (0.47, 0.55),
            (y0 + dy, y0 + dy + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(WALNUT),
        );
    }
    w.block(r, (0.0, 0.6), (y0, y1), (DESK_TOP - 0.08, DESK_TOP), OAK);
    let my = y0 + 0.5;
    w.block(
        r,
        (0.2, 0.4),
        (my - 0.1, my + 0.1),
        (DESK_TOP, DESK_TOP + 0.04),
        dark(BRASS),
    );
    w.block(
        r,
        (0.22, 0.26),
        (my - 0.025, my + 0.025),
        (DESK_TOP + 0.04, 1.12),
        BRASS,
    );
    w.block(
        r,
        (0.26, 0.38),
        (my - 0.04, my + 0.04),
        (DESK_TOP + 0.2, DESK_TOP + 0.42),
        INK,
    );
    w.block(
        r,
        (0.28, 0.34),
        (my - 0.025, my + 0.025),
        (DESK_TOP + 0.42, DESK_TOP + 0.5),
        dark(INK),
    );
    w.block(
        r,
        (0.18, 0.5),
        (y0 + 0.1, y0 + 0.34),
        (DESK_TOP, DESK_TOP + 0.025),
        (140, 56, 52),
    );
    w.block(
        r,
        (0.2, 0.46),
        (y1 - 0.2, y1 - 0.12),
        (DESK_TOP, DESK_TOP + 0.12),
        GLASS,
    );
}
