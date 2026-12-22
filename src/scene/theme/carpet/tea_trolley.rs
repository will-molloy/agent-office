//! A tea trolley with a pot, cups and a cake stand, which agents stir and
//! sip tea from.

use super::decor::{BRASS, CREAM, MAHOGANY, PORCELAIN, disc_front};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const TOP: f32 = 0.76;
const TEA: Rgb = (140, 84, 40);
const BLUE: Rgb = (70, 104, 176);
const ICING: Rgb = (236, 150, 170);
const SPONGE: Rgb = (196, 140, 80);

pub static PROP: Prop = Prop {
    name: "carpet: tea trolley",
    size: (1.0, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.55),
        draw: side,
    }),
    uses: USES,
};

/// A cup and saucer in a hand, with the tea in it.
fn cup(a: &Actor, r: &mut Raster, (f, u, z): (f32, f32, f32)) {
    a.card(r, (f, u), (0.14, 0.12), (z, z + 0.015), PORCELAIN);
    a.card(r, (f, u), (0.08, 0.07), (z + 0.015, z + 0.08), PORCELAIN);
    let (x, y, _) = a.at(f, u, 0.0);
    r.flat((x - 0.03, x + 0.03), (y - 0.025, y + 0.025), z + 0.08, TEA);
}

/// Stirring a cup with a small spoon.
const STIR: Gesture = Gesture::new(
    "carpet: stir tea",
    |m| Shape {
        head: [0.0, 0.02, 0.0, -0.02][m.f],
        ..Shape::one((0.16, 0.1, 0.8)).leaning((0.02, 0.0))
    },
    |a, r, layer| {
        if layer == Layer::Body {
            let hand = a.hand();
            cup(a, r, (hand.0 + 0.02, hand.1 + 0.02, hand.2 - 0.08));
            let swirl = [(0.0, 0.0), (0.03, 0.0), (0.03, 0.03), (0.0, 0.03)][a.f()];
            let at = (
                hand.0 + 0.02 + swirl.0 - 0.02,
                hand.1 + 0.02 + swirl.1 - 0.015,
                hand.2 - 0.02,
            );
            a.rod(
                r,
                at,
                (at.0 - 0.02, at.1 - 0.02, at.2 + 0.2),
                0.008,
                light(BRASS),
            );
        }
    },
);

/// Raising a cup of tea to the lips, and setting it down again.
const SIP: Gesture = Gesture::new(
    "carpet: sip tea",
    |m| {
        let up = [
            (0.14, 0.12, 0.76),
            (0.15, 0.08, 0.96),
            (0.15, 0.08, 1.0),
            (0.14, 0.12, 0.8),
        ][m.f];
        Shape::one(up)
    },
    |a, r, layer| {
        if layer == Layer::Front {
            let hand = a.hand();
            cup(a, r, (hand.0 + 0.02, hand.1, hand.2 - 0.08));
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(SIP),
    },
    ..prop(
        &[0.5],
        &[
            Action::Solo(act(STIR, 0.0, REACH_BACK)),
            Action::Solo(act(SIP, 0.0, REACH_BACK)),
        ],
    )
};

/// A two-tier trolley on wheels, laid for tea.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.55;
    for lx in [x + 0.06, x + 0.9] {
        r.cuboid((lx, lx + 0.04), (y + 0.06, y + 0.1), (0.05, TOP), BRASS);
        r.cuboid(
            (lx, lx + 0.04),
            (face - 0.1, face - 0.06),
            (0.05, TOP),
            BRASS,
        );
    }
    r.cuboid(
        (x + 0.04, x + 0.96),
        (y + 0.04, face - 0.04),
        (0.2, 0.24),
        MAHOGANY,
    );
    r.cuboid((x, x + 1.0), (y, face), (TOP - 0.04, TOP), light(MAHOGANY));
    r.cuboid(
        (x + 0.94, x + 0.98),
        (y + 0.2, y + 0.34),
        (TOP, 1.02),
        BRASS,
    );
    r.cuboid((x + 0.9, x + 1.0), (y + 0.2, y + 0.34), (1.0, 1.04), BRASS);
    for wx in [x + 0.1, x + 0.88] {
        disc_front(r, face - 0.04, (wx, 0.08), 0.08, (36, 30, 30));
        disc_front(r, face - 0.03, (wx, 0.08), 0.03, BRASS);
    }

    // The teapot, a milk jug and cups with saucers.
    r.cuboid(
        (x + 0.1, x + 0.3),
        (y + 0.16, y + 0.36),
        (TOP, TOP + 0.15),
        PORCELAIN,
    );
    r.on_front(y + 0.36, (x + 0.1, x + 0.3), (TOP + 0.06, TOP + 0.09), BLUE);
    r.cuboid(
        (x + 0.15, x + 0.25),
        (y + 0.2, y + 0.32),
        (TOP + 0.15, TOP + 0.19),
        PORCELAIN,
    );
    r.cuboid(
        (x + 0.18, x + 0.22),
        (y + 0.24, y + 0.28),
        (TOP + 0.19, TOP + 0.22),
        BLUE,
    );
    r.cuboid(
        (x + 0.3, x + 0.38),
        (y + 0.24, y + 0.3),
        (TOP + 0.06, TOP + 0.1),
        PORCELAIN,
    );
    r.cuboid(
        (x + 0.04, x + 0.1),
        (y + 0.24, y + 0.3),
        (TOP + 0.08, TOP + 0.16),
        PORCELAIN,
    );
    for cx in [x + 0.42, x + 0.56] {
        r.cuboid(
            (cx, cx + 0.12),
            (y + 0.3, y + 0.42),
            (TOP, TOP + 0.015),
            CREAM,
        );
        r.cuboid(
            (cx + 0.03, cx + 0.09),
            (y + 0.34, y + 0.4),
            (TOP + 0.015, TOP + 0.07),
            PORCELAIN,
        );
        r.flat(
            (cx + 0.04, cx + 0.08),
            (y + 0.35, y + 0.39),
            TOP + 0.07,
            TEA,
        );
    }

    // A cake stand with two plates of cakes, and a kettle on the lower shelf.
    let sx = x + 0.82;
    r.cuboid(
        (sx - 0.01, sx + 0.01),
        (y + 0.2, y + 0.22),
        (TOP, TOP + 0.3),
        BRASS,
    );
    for (z, half) in [(TOP + 0.02, 0.1), (TOP + 0.2, 0.07)] {
        r.cuboid(
            (sx - half, sx + half),
            (y + 0.15, y + 0.27),
            (z, z + 0.012),
            CREAM,
        );
        for (i, colour) in [ICING, SPONGE, ICING].into_iter().enumerate() {
            let cx = sx - half + 0.02 + i as f32 * (half * 0.6);
            r.cuboid(
                (cx, cx + 0.05),
                (y + 0.19, y + 0.24),
                (z + 0.012, z + 0.06),
                colour,
            );
        }
    }
    r.cuboid(
        (x + 0.1, x + 0.34),
        (y + 0.14, y + 0.38),
        (0.24, 0.42),
        BRASS,
    );
    r.cuboid(
        (x + 0.16, x + 0.28),
        (y + 0.2, y + 0.32),
        (0.42, 0.48),
        dark(BRASS),
    );
    r.cuboid((x + 0.5, x + 0.8), (y + 0.16, y + 0.38), (0.24, 0.3), CREAM);
}

/// The trolley side on: its two shelves and the tea things on top.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for dy in [0.06, 0.86] {
        w.block(
            r,
            (0.06, 0.1),
            (y0 + dy, y0 + dy + 0.04),
            (0.05, TOP),
            BRASS,
        );
        w.block(
            r,
            (0.45, 0.49),
            (y0 + dy, y0 + dy + 0.04),
            (0.05, TOP),
            BRASS,
        );
    }
    w.block(
        r,
        (0.04, 0.5),
        (y0 + 0.04, y1 - 0.04),
        (0.2, 0.24),
        MAHOGANY,
    );
    w.block(r, (0.0, 0.55), (y0, y1), (TOP - 0.04, TOP), light(MAHOGANY));
    w.block(
        r,
        (0.18, 0.38),
        (y0 + 0.1, y0 + 0.3),
        (TOP, TOP + 0.15),
        PORCELAIN,
    );
    w.block(
        r,
        (0.2, 0.36),
        (y0 + 0.14, y0 + 0.26),
        (TOP + 0.15, TOP + 0.19),
        PORCELAIN,
    );
    for dy in [0.42, 0.56] {
        w.block(
            r,
            (0.2, 0.34),
            (y0 + dy, y0 + dy + 0.12),
            (TOP, TOP + 0.015),
            CREAM,
        );
        w.block(
            r,
            (0.23, 0.31),
            (y0 + dy + 0.03, y0 + dy + 0.09),
            (TOP + 0.015, TOP + 0.07),
            PORCELAIN,
        );
    }
    w.block(
        r,
        (0.2, 0.34),
        (y1 - 0.2, y1 - 0.14),
        (TOP, TOP + 0.3),
        BRASS,
    );
    w.block(
        r,
        (0.1, 0.44),
        (y1 - 0.3, y1 - 0.04),
        (TOP + 0.3, TOP + 0.312),
        CREAM,
    );
    w.block(r, (0.14, 0.4), (y0 + 0.16, y0 + 0.38), (0.24, 0.42), BRASS);
}
