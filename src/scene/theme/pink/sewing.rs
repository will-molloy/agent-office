//! A sewing machine on a table beside a dress form, which design agents sew at.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::pink::art::{BLUSH, CHARCOAL, CREAM, GOLD, HOT, LAVENDER, TEAL, WHITE};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const SEW: Gesture = Gesture::new("pink: sew", sew_shape, sew_draw);

pub static PROP: Prop = Prop {
    name: "pink: sewing machine",
    size: (1.5, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.55),
        draw: side,
    }),
    uses: prop(&[0.45], &[Action::Solo(act(SEW, 0.0, REACH_BACK))]),
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.55;
    for lx in [x + 0.05, x + 0.85] {
        r.cuboid(
            (lx, lx + 0.06),
            (y + 0.4, face - 0.04),
            (0.0, DESK_TOP - 0.06),
            GOLD,
        );
    }
    r.cuboid(
        (x, x + 0.96),
        (y, face),
        (DESK_TOP - 0.06, DESK_TOP),
        LAVENDER,
    );
    r.cuboid(
        (x + 0.18, x + 0.76),
        (y + 0.12, y + 0.44),
        (DESK_TOP, DESK_TOP + 0.08),
        TEAL,
    );
    r.cuboid(
        (x + 0.22, x + 0.38),
        (y + 0.16, y + 0.4),
        (DESK_TOP + 0.08, DESK_TOP + 0.42),
        TEAL,
    );
    r.cuboid(
        (x + 0.22, x + 0.72),
        (y + 0.16, y + 0.32),
        (DESK_TOP + 0.42, DESK_TOP + 0.54),
        light(TEAL),
    );
    r.cuboid(
        (x + 0.62, x + 0.72),
        (y + 0.16, y + 0.32),
        (DESK_TOP + 0.24, DESK_TOP + 0.42),
        TEAL,
    );
    r.on_front(
        y + 0.32,
        (x + 0.27, x + 0.35),
        (DESK_TOP + 0.2, DESK_TOP + 0.34),
        HOT,
    );
    r.on_front(
        y + 0.32,
        (x + 0.65, x + 0.68),
        (DESK_TOP + 0.08, DESK_TOP + 0.26),
        CHARCOAL,
    );
    r.on_front(
        face - 0.1,
        (x + 0.2, x + 0.74),
        (DESK_TOP + 0.01, DESK_TOP + 0.04),
        BLUSH,
    );

    // The dress form stands to the right.
    let fx = x + 1.2;
    r.cuboid(
        (fx - 0.03, fx + 0.03),
        (y + 0.22, y + 0.28),
        (0.0, 0.7),
        GOLD,
    );
    r.cuboid(
        (fx - 0.14, fx + 0.14),
        (y + 0.15, y + 0.35),
        (0.0, 0.04),
        GOLD,
    );
    r.cuboid(
        (fx - 0.16, fx + 0.16),
        (y + 0.13, y + 0.37),
        (0.7, 1.1),
        HOT,
    );
    r.cuboid(
        (fx - 0.12, fx + 0.12),
        (y + 0.15, y + 0.35),
        (1.1, 1.3),
        HOT,
    );
    r.cuboid(
        (fx - 0.04, fx + 0.04),
        (y + 0.2, y + 0.3),
        (1.3, 1.4),
        CREAM,
    );
    for k in 0..4 {
        let z = 0.78 + k as f32 * 0.1;
        r.on_front(y + 0.37, (fx - 0.16, fx + 0.16), (z, z + 0.03), light(HOT));
    }
    r.on_front(y + 0.37, (fx - 0.16, fx + 0.16), (0.62, 0.7), WHITE);
    r.on_front(y + 0.37, (fx - 0.16, fx + 0.16), (0.7, 0.73), dark(HOT));
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for ly in [y0 + 0.06, y1 - 0.12] {
        w.block(
            r,
            (0.4, 0.46),
            (ly, ly + 0.06),
            (0.0, DESK_TOP - 0.06),
            GOLD,
        );
    }
    w.block(
        r,
        (0.0, 0.55),
        (y0, y1),
        (DESK_TOP - 0.06, DESK_TOP),
        LAVENDER,
    );
    w.block(
        r,
        (0.1, 0.44),
        (y0 + 0.18, y0 + 0.7),
        (DESK_TOP, DESK_TOP + 0.08),
        TEAL,
    );
    w.block(
        r,
        (0.14, 0.4),
        (y0 + 0.22, y0 + 0.34),
        (DESK_TOP + 0.08, DESK_TOP + 0.5),
        TEAL,
    );
    w.block(
        r,
        (0.14, 0.4),
        (y0 + 0.22, y0 + 0.66),
        (DESK_TOP + 0.42, DESK_TOP + 0.54),
        light(TEAL),
    );
    let (c0, c1) = w.out(0.1, 0.14);
    r.on_front(
        y0 + 0.34,
        (c0.min(c1), c0.max(c1)),
        (DESK_TOP + 0.2, DESK_TOP + 0.34),
        HOT,
    );
}

fn sew_shape(m: &Moment) -> Shape {
    let tremble = [0.0, 0.02, 0.0, -0.02][m.f];
    Shape::both([
        (m.back + 0.1, 0.12 + tremble, DESK_TOP + 0.06),
        (m.back + 0.1, -0.12 - tremble, DESK_TOP + 0.06),
    ])
    .leaning((0.06, 0.05))
}

/// The cloth under the agent's hands, which creeps along as it sews.
fn sew_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let creep = 0.02 * a.f() as f32;
    let z = (DESK_TOP + 0.02, DESK_TOP + 0.05);
    a.card(r, (a.back() + 0.14 - creep, 0.0), (0.36, 0.16), z, BLUSH);
    a.card(
        r,
        (a.back() + 0.14 - creep, 0.0),
        (0.36, 0.03),
        (z.1, z.1 + 0.01),
        HOT,
    );
}
