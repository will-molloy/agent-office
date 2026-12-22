//! A glass-fronted curio cabinet of butterflies and shells with a stuffed owl
//! on top, which agents study through a magnifying glass.

use super::decor::{BRASS, CREAM, GILT, GLASS, INK, MAHOGANY, PORCELAIN, disc_front};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const OWL: Rgb = (146, 112, 78);

pub static PROP: Prop = Prop {
    name: "carpet: curio cabinet",
    size: (1.0, 0.45),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.45),
        draw: side,
    }),
    uses: USES,
};

/// Holding a magnifying glass up to a specimen.
const MAGNIFY: Gesture = Gesture::new(
    "carpet: magnify specimen",
    |m| {
        let slide = [0.0, 0.03, 0.06, 0.03][m.f];
        Shape {
            head: -slide * 0.5,
            ..Shape::one((
                m.back - 0.02,
                0.05 + slide,
                1.12 + [0.0, 0.02, 0.0, -0.02][m.f],
            ))
            .leaning((0.06, 0.0))
        }
    },
    |a, r, layer| {
        if layer == Layer::Front {
            let hand = a.hand();
            let (x, y, z) = a.at(hand.0, hand.1, hand.2);
            disc_front(r, y + 0.02, (x, z + 0.1), 0.1, BRASS);
            disc_front(r, y + 0.022, (x, z + 0.1), 0.08, GLASS);
            r.quad(
                [
                    (x - 0.01, y + 0.022, z),
                    (x + 0.01, y + 0.022, z),
                    (x + 0.02, y + 0.022, z + 0.05),
                    (x - 0.02, y + 0.022, z + 0.05),
                ],
                dark(BRASS),
            );
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(MAGNIFY),
    },
    ..prop(&[0.3, 0.7], &[Action::Solo(act(MAGNIFY, 0.0, REACH_BACK))])
};

/// A cabinet of drawers under a glazed case of specimens, topped by an owl.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.45;
    r.cuboid((x, x + 1.0), (y, face), (0.0, 0.5), MAHOGANY);
    for col in 0..2 {
        let dx = x + 0.06 + col as f32 * 0.46;
        r.on_front(face, (dx, dx + 0.42), (0.08, 0.44), light(MAHOGANY));
        r.on_front(face, (dx + 0.17, dx + 0.25), (0.24, 0.27), BRASS);
    }
    r.cuboid(
        (x - 0.02, x + 1.02),
        (y, face + 0.02),
        (0.5, 0.55),
        light(MAHOGANY),
    );

    // The glazed case: dark inside, with a shelf of shells and framed butterflies.
    r.cuboid(
        (x + 0.04, x + 0.96),
        (y + 0.02, face - 0.02),
        (0.55, 1.5),
        MAHOGANY,
    );
    let plane = face - 0.03;
    r.on_front(plane, (x + 0.1, x + 0.9), (0.62, 1.44), (40, 30, 32));
    r.on_front(plane, (x + 0.1, x + 0.9), (0.9, 0.93), light(MAHOGANY));
    for (i, colour) in [
        (240, 190, 100),
        (230, 150, 140),
        (240, 220, 190),
        (200, 170, 140),
    ]
    .into_iter()
    .enumerate()
    {
        let sx = x + 0.16 + i as f32 * 0.17;
        r.cuboid((sx, sx + 0.09), (y + 0.2, y + 0.3), (0.93, 1.0), colour);
    }
    for (fx, fz) in [(0.14, 1.0), (0.54, 1.0), (0.14, 0.66), (0.56, 0.66)] {
        let (bx, bz) = (x + fx, fz);
        r.on_front(plane, (bx, bx + 0.3), (bz + 0.1, bz + 0.38), GILT);
        r.on_front(plane, (bx + 0.03, bx + 0.27), (bz + 0.13, bz + 0.35), CREAM);
        for (k, wing) in [
            (70, 120, 200),
            (230, 120, 50),
            (60, 150, 100),
            (200, 70, 120),
        ]
        .into_iter()
        .enumerate()
        {
            let wx = bx + 0.05 + (k % 2) as f32 * 0.11;
            let wz = bz + 0.16 + (k / 2) as f32 * 0.1;
            r.on_front(plane, (wx, wx + 0.05), (wz, wz + 0.07), wing);
            r.on_front(plane, (wx + 0.055, wx + 0.1), (wz, wz + 0.07), dark(wing));
        }
    }
    r.on_front(plane, (x + 0.12, x + 0.88), (1.35, 1.43), (90, 130, 140));
    r.on_front(plane, (x + 0.06, x + 0.09), (0.55, 1.5), light(GLASS));
    r.cuboid((x + 0.0, x + 1.0), (y, face), (1.5, 1.56), light(MAHOGANY));

    // A stuffed owl on a perch.
    let (ox, oz) = (x + 0.5, 1.56);
    r.cuboid(
        (ox - 0.12, ox + 0.12),
        (y + 0.12, y + 0.32),
        (oz, oz + 0.28),
        OWL,
    );
    r.on_front(
        y + 0.32,
        (ox - 0.07, ox + 0.07),
        (oz + 0.02, oz + 0.2),
        (230, 210, 170),
    );
    r.cuboid(
        (ox - 0.13, ox + 0.13),
        (y + 0.12, y + 0.3),
        (oz + 0.28, oz + 0.4),
        OWL,
    );
    r.cuboid(
        (ox - 0.13, ox - 0.08),
        (y + 0.14, y + 0.28),
        (oz + 0.4, oz + 0.45),
        dark(OWL),
    );
    r.cuboid(
        (ox + 0.08, ox + 0.13),
        (y + 0.14, y + 0.28),
        (oz + 0.4, oz + 0.45),
        dark(OWL),
    );
    for ex in [ox - 0.08, ox + 0.02] {
        r.on_front(
            y + 0.3,
            (ex, ex + 0.06),
            (oz + 0.31, oz + 0.37),
            (252, 214, 70),
        );
        r.on_front(y + 0.3, (ex + 0.02, ex + 0.04), (oz + 0.33, oz + 0.35), INK);
    }
    r.on_front(
        y + 0.3,
        (ox - 0.02, ox + 0.02),
        (oz + 0.28, oz + 0.31),
        (214, 150, 60),
    );
    r.on_front(y + 0.32, (ox - 0.1, ox - 0.04), (oz, oz + 0.02), PORCELAIN);
}

/// The cabinet's end, with the owl's perch on top.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.45), (y0, y1), (0.0, 0.5), MAHOGANY);
    w.block(r, (0.0, 0.47), (y0, y1), (0.5, 0.55), light(MAHOGANY));
    w.block(
        r,
        (0.02, 0.43),
        (y0 + 0.04, y1 - 0.04),
        (0.55, 1.5),
        MAHOGANY,
    );
    let (g0, g1) = w.out(0.06, 0.4);
    r.on_front(y1 - 0.05, (g0, g1), (0.62, 1.44), (60, 54, 58));
    w.block(r, (0.0, 0.45), (y0, y1), (1.5, 1.56), light(MAHOGANY));
    let mid = (y0 + y1) / 2.0;
    w.block(r, (0.12, 0.34), (mid - 0.12, mid + 0.12), (1.56, 1.84), OWL);
    w.block(r, (0.1, 0.36), (mid - 0.12, mid + 0.12), (1.84, 1.96), OWL);
}
