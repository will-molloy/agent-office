//! A card catalogue of small drawers, which agents pull open and flick
//! through.

use super::decor::{BRASS, CREAM, INK, OAK, PORCELAIN};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const HEIGHT: f32 = 1.1;

/// The top row of drawers, from the floor up, and the drawers' pitch across.
const TOP_ROW: (f32, f32) = (0.72, 0.98);
const PITCH: f32 = 0.2;

pub static PROP: Prop = Prop {
    name: "carpet: card catalogue",
    size: (1.3, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.3, 0.5),
        draw: side,
    }),
    uses: USES,
};

/// Pulling a drawer open, leafing through its cards and shutting it.
const FLICK: Gesture = Gesture::new(
    "carpet: leaf through cards",
    |m| {
        let hand = match m.f {
            0 => (m.back + 0.02, 0.0, 0.86),
            1 => (m.back - 0.1, 0.0, 0.86),
            2 => (m.back - 0.12, [0.0, 0.04][m.f - 2], 0.9),
            _ => (m.back - 0.06, 0.0, 0.86),
        };
        Shape::one(hand)
    },
    |a, r, layer| {
        if layer != Layer::Behind || a.f() == 0 {
            return;
        }
        let out = [0.0, 0.1, 0.22, 0.1][a.f()];
        let face = a.back();
        let us = (-0.08, 0.08);
        a.block(
            r,
            (face - out, face),
            us,
            (TOP_ROW.0 + 0.04, TOP_ROW.1 - 0.04),
            OAK,
        );
        a.block(
            r,
            (face - out, face - out + 0.012),
            us,
            (TOP_ROW.0 + 0.04, TOP_ROW.1 - 0.04),
            BRASS,
        );
        let cards = (face - out + 0.02, face - 0.02);
        a.block(
            r,
            cards,
            (-0.07, 0.07),
            (TOP_ROW.1 - 0.1, TOP_ROW.1 - 0.04),
            CREAM,
        );
        if a.f() == 2 {
            a.block(
                r,
                (cards.0 + 0.04, cards.0 + 0.1),
                (-0.07, 0.07),
                (TOP_ROW.1 - 0.04, TOP_ROW.1 + 0.04),
                PORCELAIN,
            );
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(FLICK),
    },
    ..prop(&[0.35, 0.95], &[Action::Solo(act(FLICK, 0.0, REACH_BACK))])
};

/// An oak cabinet of three rows of drawers with brass pulls and name cards,
/// with a lamp and some books on top.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.5;
    r.cuboid((x, x + 1.3), (y, face), (0.0, 0.08), dark(OAK));
    r.cuboid(
        (x + 0.02, x + 1.28),
        (y, face - 0.02),
        (0.08, HEIGHT - 0.06),
        OAK,
    );
    r.cuboid(
        (x - 0.02, x + 1.32),
        (y, face + 0.02),
        (HEIGHT - 0.06, HEIGHT),
        light(OAK),
    );
    for (row, z) in [0.12, 0.42, 0.72].into_iter().enumerate() {
        for col in 0..6 {
            let dx = x + 0.07 + col as f32 * PITCH;
            let plane = face - 0.02;
            r.on_front(plane, (dx, dx + PITCH - 0.02), (z, z + 0.26), light(OAK));
            r.on_front(plane, (dx + 0.07, dx + 0.12), (z + 0.15, z + 0.17), BRASS);
            r.on_front(plane, (dx + 0.045, dx + 0.145), (z + 0.2, z + 0.245), CREAM);
            r.on_front(plane, (dx + 0.06, dx + 0.13), (z + 0.22, z + 0.226), INK);
            if (row + col) % 3 == 0 {
                r.on_front(
                    plane,
                    (dx + 0.07, dx + 0.12),
                    (z + 0.1, z + 0.12),
                    dark(OAK),
                );
            }
        }
    }
    r.cuboid(
        (x + 0.1, x + 0.26),
        (y + 0.14, y + 0.3),
        (HEIGHT, HEIGHT + 0.04),
        BRASS,
    );
    r.cuboid(
        (x + 0.16, x + 0.2),
        (y + 0.2, y + 0.24),
        (HEIGHT + 0.04, HEIGHT + 0.26),
        BRASS,
    );
    r.cuboid(
        (x + 0.08, x + 0.28),
        (y + 0.12, y + 0.32),
        (HEIGHT + 0.26, HEIGHT + 0.36),
        (46, 88, 64),
    );
    for (i, colour) in [(124, 44, 46), (46, 64, 112), (190, 150, 70)]
        .into_iter()
        .enumerate()
    {
        let z = HEIGHT + i as f32 * 0.07;
        r.cuboid(
            (x + 0.8, x + 1.2),
            (y + 0.1, y + 0.4),
            (z, z + 0.07),
            colour,
        );
    }
}

/// The cabinet's end and top.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.5), (y0, y1), (0.0, 0.08), dark(OAK));
    w.block(
        r,
        (0.0, 0.48),
        (y0 + 0.02, y1 - 0.02),
        (0.08, HEIGHT - 0.06),
        OAK,
    );
    w.block(
        r,
        (0.0, 0.52),
        (y0, y1),
        (HEIGHT - 0.06, HEIGHT),
        light(OAK),
    );
    let (p0, p1) = w.out(0.06, 0.4);
    for z in [0.2, 0.5, 0.8] {
        r.on_front(y1 - 0.02, (p0, p1), (z, z + 0.012), dark(OAK));
    }
    w.block(
        r,
        (0.12, 0.32),
        (y0 + 0.2, y0 + 0.4),
        (HEIGHT, HEIGHT + 0.04),
        BRASS,
    );
    w.block(
        r,
        (0.2, 0.24),
        (y0 + 0.28, y0 + 0.32),
        (HEIGHT + 0.04, HEIGHT + 0.26),
        BRASS,
    );
    w.block(
        r,
        (0.14, 0.3),
        (y0 + 0.18, y0 + 0.42),
        (HEIGHT + 0.26, HEIGHT + 0.36),
        (46, 88, 64),
    );
    for (i, colour) in [(124, 44, 46), (46, 64, 112), (190, 150, 70)]
        .into_iter()
        .enumerate()
    {
        let z = HEIGHT + i as f32 * 0.07;
        w.block(r, (0.1, 0.4), (y1 - 0.5, y1 - 0.16), (z, z + 0.07), colour);
    }
}
