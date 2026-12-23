//! A globe in a wooden stand, which agents spin and trace routes on.

use super::decor::{BRASS, MAHOGANY, OAK, disc_front};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const OCEAN: Rgb = (66, 112, 158);
const LAND: Rgb = (150, 160, 92);
const DESERT: Rgb = (208, 178, 110);

/// How high the globe's middle is, and how far it stands from its prop's
/// face, in tiles.
const MIDDLE: f32 = 1.12;
const RADIUS: f32 = 0.3;
const SET_BACK: f32 = 0.16;

pub static PROP: Prop = Prop {
    name: "carpet: globe",
    size: (0.8, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.6),
        draw: side,
    }),
    uses: USES,
};

/// A hand setting the globe turning, and the land sliding round with it.
const SPIN: Gesture = Gesture::new(
    "carpet: spin globe",
    |m| {
        Shape::one((
            m.back + SET_BACK + 0.04,
            [-0.26, -0.1, 0.08, 0.24][m.f],
            MIDDLE - 0.04,
        ))
    },
    |a, r, layer| {
        if layer != Layer::Behind {
            return;
        }
        let plane = a.back() + SET_BACK + 0.02;
        let slide = [-0.2, -0.06, 0.08, 0.2][a.f()];
        let (px, py, _) = a.at(plane, slide, 0.0);
        let width = 0.05;
        r.on_front(
            py,
            (px - width, px + width),
            (MIDDLE - 0.22, MIDDLE + 0.22),
            light(OCEAN),
        );
    },
);

/// Tracing a route over the globe with a finger.
const TRACE: Gesture = Gesture::bare("carpet: trace route", |m| {
    let at = [(0.06, 0.96), (0.1, 1.04), (0.14, 1.1), (0.08, 1.04)][m.f];
    Shape::one((m.back + SET_BACK + 0.02, at.0, at.1))
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(SPIN),
    },
    ..prop(
        &[0.4],
        &[
            Action::Solo(act(TRACE, 0.0, REACH_BACK)),
            Action::Solo(act(SPIN, 0.0, REACH_BACK)),
        ],
    )
};

/// The globe from the front: a brass meridian, three legs and a turned stem.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let (cx, face) = (x + 0.4, y + 0.6);
    let plane = face - SET_BACK;
    for (lx, depth) in [(-0.3, 0.12), (0.3, 0.12), (0.0, 0.2)] {
        let base = (cx + lx - 0.03, cx + lx + 0.03);
        r.cuboid(
            base,
            (plane + depth - 0.04, plane + depth),
            (0.0, 0.07),
            dark(MAHOGANY),
        );
        r.quad(
            [
                (cx + lx * 0.2 - 0.025, plane, 0.5),
                (cx + lx * 0.2 + 0.025, plane, 0.5),
                (cx + lx + 0.03, plane + depth - 0.04, 0.05),
                (cx + lx - 0.03, plane + depth - 0.04, 0.05),
            ],
            OAK,
        );
    }
    r.cuboid(
        (cx - 0.04, cx + 0.04),
        (plane - 0.04, plane + 0.04),
        (0.45, 0.78),
        MAHOGANY,
    );
    r.cuboid(
        (cx - 0.07, cx + 0.07),
        (plane - 0.06, plane + 0.06),
        (0.78, 0.84),
        OAK,
    );
    sphere(r, (cx, plane), MIDDLE);
}

/// A globe with its middle at `(cx, cz)` on the plane `y`, in a brass ring.
fn sphere(r: &mut Raster, (cx, y): (f32, f32), cz: f32) {
    disc_front(r, y, (cx, cz), RADIUS + 0.03, BRASS);
    disc_front(r, y + 0.002, (cx, cz), RADIUS, OCEAN);
    let land: [[(f32, f32); 4]; 3] = [
        [(-0.2, 0.12), (-0.04, 0.2), (0.0, 0.0), (-0.16, -0.06)],
        [(0.06, 0.02), (0.2, 0.1), (0.2, -0.1), (0.04, -0.2)],
        [(-0.1, -0.12), (0.0, -0.1), (-0.02, -0.24), (-0.1, -0.2)],
    ];
    for (i, shape) in land.iter().enumerate() {
        let colour = if i == 1 { DESERT } else { LAND };
        let corners = shape.map(|(dx, dz)| (cx + dx * 0.75, y + 0.004, cz + dz));
        r.quad(corners, colour);
    }
    let shine = (cx - 0.12, y + 0.006, cz + 0.17);
    r.quad(
        [
            shine,
            (shine.0 + 0.07, shine.1, shine.2),
            (shine.0 + 0.07, shine.1, shine.2 - 0.05),
            (shine.0, shine.1, shine.2 - 0.05),
        ],
        light(OCEAN),
    );
    r.cuboid(
        (cx - 0.015, cx + 0.015),
        (y - 0.01, y + 0.02),
        (cz - RADIUS - 0.06, cz - RADIUS),
        BRASS,
    );
}

/// The globe from the side wall: a ball in a ring on a stem, with legs that
/// splay to the floor.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let plane = (y0 + y1) / 2.0 + 0.05;
    let (c0, c1) = w.out(0.15, 0.45);
    let cx = f32::midpoint(c0, c1);
    for spread in [-0.26, 0.26] {
        r.quad(
            [
                (cx - 0.025, plane, 0.5),
                (cx + 0.025, plane, 0.5),
                (cx + spread + 0.03, plane, 0.0),
                (cx + spread - 0.03, plane, 0.0),
            ],
            OAK,
        );
        r.on_front(
            plane,
            (cx + spread - 0.04, cx + spread + 0.04),
            (0.0, 0.04),
            dark(MAHOGANY),
        );
    }
    r.on_front(plane, (cx - 0.04, cx + 0.04), (0.45, 0.8), MAHOGANY);
    r.on_front(plane, (cx - 0.07, cx + 0.07), (0.78, 0.84), OAK);
    sphere(r, (cx, plane), MIDDLE);
}
