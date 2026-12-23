//! A librarian's counter with a date stamp, an ink pad and a brass bell,
//! which agents stamp books at and ring.

use super::decor::{BRASS, CREAM, GILT, INK, MAHOGANY, OAK, SPINES};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const COUNTER: f32 = 1.0;
const PAD: Rgb = (172, 44, 48);
const SHADE: Rgb = (30, 110, 74);

pub static PROP: Prop = Prop {
    name: "carpet: stamp desk",
    size: (1.6, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.6, 0.6),
        draw: side,
    }),
    uses: USES,
};

/// Lifting the stamp and pressing it onto the ink pad and a card.
const STAMP: Gesture = Gesture::new(
    "carpet: stamp book",
    |m| {
        let z = [
            COUNTER + 0.2,
            COUNTER + 0.07,
            COUNTER + 0.07,
            COUNTER + 0.18,
        ][m.f];
        Shape::one((m.back + 0.2, 0.0, z + 0.1)).leaning((0.05, 0.0))
    },
    |a, r, layer| {
        if layer == Layer::Body {
            let hand = a.hand();
            let z = hand.2 - 0.1;
            let us = (hand.1 - 0.035, hand.1 + 0.035);
            a.block(r, (hand.0 - 0.035, hand.0 + 0.035), us, (z, z + 0.02), INK);
            a.block(
                r,
                (hand.0 - 0.02, hand.0 + 0.02),
                (hand.1 - 0.02, hand.1 + 0.02),
                (z + 0.02, z + 0.1),
                MAHOGANY,
            );
        }
    },
);

/// Tapping the bell for service.
const RING: Gesture = Gesture::bare("carpet: ring bell", |m| {
    Shape::one((m.back + 0.2, 0.0, COUNTER + [0.2, 0.1, 0.2, 0.1][m.f]))
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(STAMP),
    },
    ..prop(
        &[0.9],
        &[
            Action::Solo(act(STAMP, 0.0, REACH_BACK)),
            Action::Solo(act(RING, 0.55, REACH_BACK)),
        ],
    )
};

/// A panelled counter with a leather top, a lamp, a pile of books, a stamp and
/// pad, an open ledger and a bell.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.6;
    r.cuboid(
        (x + 0.04, x + 1.56),
        (y + 0.02, face - 0.04),
        (0.0, COUNTER - 0.06),
        OAK,
    );
    for k in 0..5 {
        let px = x + 0.12 + k as f32 * 0.3;
        r.on_front(
            face - 0.04,
            (px, px + 0.24),
            (0.14, COUNTER - 0.16),
            light(OAK),
        );
        r.on_front(face - 0.04, (px + 0.06, px + 0.18), (0.2, 0.22), dark(OAK));
    }
    r.cuboid((x, x + 1.6), (y, face), (COUNTER - 0.06, COUNTER), MAHOGANY);
    r.flat(
        (x + 0.06, x + 1.54),
        (y + 0.06, face - 0.06),
        COUNTER,
        (46, 88, 64),
    );
    r.on_front(face, (x, x + 1.6), (COUNTER - 0.01, COUNTER), GILT);

    // A lamp, a pile of books and the inkpad and stamp.
    let top = COUNTER;
    r.cuboid(
        (x + 0.1, x + 0.26),
        (y + 0.16, y + 0.3),
        (top, top + 0.04),
        BRASS,
    );
    r.cuboid(
        (x + 0.16, x + 0.2),
        (y + 0.21, y + 0.25),
        (top + 0.04, top + 0.24),
        BRASS,
    );
    r.cuboid(
        (x + 0.08, x + 0.3),
        (y + 0.12, y + 0.34),
        (top + 0.24, top + 0.36),
        SHADE,
    );
    r.on_front(
        y + 0.34,
        (x + 0.1, x + 0.28),
        (top + 0.24, top + 0.27),
        light(SHADE),
    );
    for (i, colour) in SPINES[..4].iter().enumerate() {
        let z = top + i as f32 * 0.07;
        let off = (i % 2) as f32 * 0.02;
        r.cuboid(
            (x + 0.42 + off, x + 0.78 + off),
            (y + 0.14, y + 0.42),
            (z, z + 0.07),
            *colour,
        );
        r.on_front(
            y + 0.42,
            (x + 0.42 + off, x + 0.78 + off),
            (z + 0.03, z + 0.036),
            GILT,
        );
    }
    r.cuboid(
        (x + 0.82, x + 1.0),
        (y + 0.2, y + 0.4),
        (top, top + 0.04),
        PAD,
    );
    r.cuboid(
        (x + 0.88, x + 0.94),
        (y + 0.26, y + 0.32),
        (top + 0.04, top + 0.1),
        MAHOGANY,
    );
    r.cuboid(
        (x + 0.86, x + 0.96),
        (y + 0.24, y + 0.34),
        (top + 0.1, top + 0.13),
        INK,
    );

    // An open ledger and a bell.
    r.cuboid(
        (x + 1.06, x + 1.36),
        (y + 0.16, y + 0.44),
        (top, top + 0.025),
        (124, 44, 46),
    );
    r.flat(
        (x + 1.08, x + 1.21),
        (y + 0.18, y + 0.42),
        top + 0.025,
        CREAM,
    );
    r.flat(
        (x + 1.21, x + 1.34),
        (y + 0.18, y + 0.42),
        top + 0.025,
        CREAM,
    );
    for line in 0..4 {
        let ly = y + 0.22 + line as f32 * 0.05;
        r.flat(
            (x + 1.1, x + 1.19),
            (ly, ly + 0.008),
            top + 0.026,
            (120, 116, 126),
        );
        r.flat(
            (x + 1.23, x + 1.32),
            (ly, ly + 0.008),
            top + 0.026,
            (120, 116, 126),
        );
    }
    r.cuboid(
        (x + 1.43, x + 1.55),
        (y + 0.24, y + 0.36),
        (top, top + 0.02),
        dark(BRASS),
    );
    r.cuboid(
        (x + 1.45, x + 1.53),
        (y + 0.26, y + 0.34),
        (top + 0.02, top + 0.09),
        BRASS,
    );
    r.cuboid(
        (x + 1.47, x + 1.51),
        (y + 0.28, y + 0.32),
        (top + 0.09, top + 0.12),
        light(BRASS),
    );
}

/// The counter's end and what stands on it.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(
        r,
        (0.02, 0.56),
        (y0 + 0.04, y1 - 0.04),
        (0.0, COUNTER - 0.06),
        OAK,
    );
    w.block(r, (0.0, 0.6), (y0, y1), (COUNTER - 0.06, COUNTER), MAHOGANY);
    let (p0, p1) = w.out(0.1, 0.5);
    r.on_front(y1 - 0.04, (p0, p1), (0.14, COUNTER - 0.16), light(OAK));
    let (l0, l1) = w.out(0.0, 0.6);
    r.flat((l0, l1), (y0 + 0.06, y1 - 0.06), COUNTER, (46, 88, 64));
    w.block(
        r,
        (0.3, 0.44),
        (y0 + 0.1, y0 + 0.26),
        (COUNTER, COUNTER + 0.04),
        BRASS,
    );
    w.block(
        r,
        (0.34, 0.38),
        (y0 + 0.16, y0 + 0.2),
        (COUNTER + 0.04, COUNTER + 0.24),
        BRASS,
    );
    w.block(
        r,
        (0.28, 0.5),
        (y0 + 0.12, y0 + 0.28),
        (COUNTER + 0.24, COUNTER + 0.36),
        SHADE,
    );
    for (i, colour) in SPINES[..4].iter().enumerate() {
        let z = COUNTER + i as f32 * 0.07;
        w.block(
            r,
            (0.14, 0.46),
            (y0 + 0.5, y0 + 0.86),
            (z, z + 0.07),
            *colour,
        );
    }
    w.block(
        r,
        (0.2, 0.42),
        (y0 + 1.0, y0 + 1.18),
        (COUNTER, COUNTER + 0.04),
        PAD,
    );
    w.block(
        r,
        (0.26, 0.36),
        (y0 + 1.06, y0 + 1.12),
        (COUNTER + 0.04, COUNTER + 0.1),
        MAHOGANY,
    );
    w.block(
        r,
        (0.14, 0.46),
        (y1 - 0.5, y1 - 0.2),
        (COUNTER, COUNTER + 0.025),
        (124, 44, 46),
    );
    w.block(
        r,
        (0.22, 0.38),
        (y1 - 0.16, y1 - 0.04),
        (COUNTER, COUNTER + 0.09),
        BRASS,
    );
}
