//! A red canoe on log trestles, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::theme::wood::art::{BARK, PINE, RED};
use crate::scene::uses::{Action, Uses, act, prop};

const HULL: Rgb = (200, 58, 48);
const INSIDE: Rgb = (112, 42, 34);
const LENGTH: f32 = 2.5;
const BEAM: f32 = 0.3;

pub static PROP: Prop = Prop {
    name: "wood: canoe",
    size: (LENGTH, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (LENGTH, 0.7),
        draw: side,
    }),
    uses: USES,
};

/// How far along the hull `t` (0 to 1) is: its half width, bottom and gunwale
/// heights. The ends are pointed and sweep up.
fn hull(t: f32) -> (f32, f32, f32) {
    let c = (2.0 * t - 1.0).powi(2);
    (
        (BEAM * (1.0 - c)).max(0.0).sqrt() * 1.0 + 0.02,
        0.4 + 0.16 * c,
        0.66 + 0.26 * c,
    )
}

const SLICES: usize = 25;

/// The canoe lengthways along the wall, upturned-looking on two trestles,
/// with thwarts and a paddle across its middle.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let mid = y + 0.36;
    for tx in [x + 0.55, x + 1.75] {
        for ly in [mid - 0.2, mid + 0.14] {
            r.cuboid((tx, tx + 0.12), (ly, ly + 0.08), (0.0, 0.46), BARK);
        }
        r.cuboid(
            (tx - 0.04, tx + 0.16),
            (mid - 0.2, mid + 0.22),
            (0.4, 0.46),
            dark(BARK),
        );
    }
    let step = LENGTH / SLICES as f32;
    for i in 0..SLICES {
        let t = (i as f32 + 0.5) / SLICES as f32;
        let (half, bottom, top) = hull(t);
        let (x0, x1) = (x + step * i as f32, x + step * (i + 1) as f32);
        r.cuboid((x0, x1), (mid - half, mid + half), (bottom, top), HULL);
        r.on_front(mid + half, (x0, x1), (top - 0.05, top), PINE);
        let inner = half - 0.05;
        if inner > 0.03 {
            r.flat((x0, x1), (mid - inner, mid + inner), top, INSIDE);
        }
    }

    // Thwarts, and a paddle lying along the hull.
    for t in [0.3, 0.52, 0.76] {
        let (half, _, top) = hull(t);
        r.cuboid(
            (x + LENGTH * t - 0.04, x + LENGTH * t + 0.04),
            (mid - half, mid + half),
            (top - 0.08, top - 0.03),
            PINE,
        );
    }
    let (half, _, top) = hull(0.52);
    r.cuboid(
        (x + 0.7, x + 1.9),
        (mid - 0.04, mid),
        (top - 0.06, top - 0.02),
        PINE,
    );
    r.cuboid(
        (x + 1.7, x + 2.0),
        (mid - 0.1, mid + 0.04),
        (top - 0.06, top - 0.03),
        dark(PINE),
    );
    let _ = half;
}

/// The canoe end on, standing against the side wall with its bow out.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let mid = (w.foot.x0 + w.foot.x1) / 2.0;
    let span = y1 - y0;
    for ty in [y0 + 0.4, y0 + span - 0.55] {
        for lx in [mid - 0.2, mid + 0.14] {
            r.cuboid((lx, lx + 0.08), (ty, ty + 0.12), (0.0, 0.46), BARK);
        }
        r.cuboid(
            (mid - 0.22, mid + 0.22),
            (ty - 0.04, ty + 0.16),
            (0.4, 0.46),
            dark(BARK),
        );
    }
    let step = span / SLICES as f32;
    for i in 0..SLICES {
        let t = (i as f32 + 0.5) / SLICES as f32;
        let (half, bottom, top) = hull(t);
        let (a0, a1) = (y0 + step * i as f32, y0 + step * (i + 1) as f32);
        r.cuboid((mid - half, mid + half), (a0, a1), (bottom, top), HULL);
        r.on_front(a1, (mid - half, mid + half), (top - 0.05, top), PINE);
        let inner = half - 0.05;
        if inner > 0.03 {
            r.flat((mid - inner, mid + inner), (a0, a1), top, INSIDE);
        }
    }
    for t in [0.3, 0.52, 0.76] {
        let (half, _, top) = hull(t);
        let yy = y0 + span * t;
        r.cuboid(
            (mid - half, mid + half),
            (yy - 0.04, yy + 0.04),
            (top - 0.08, top - 0.03),
            PINE,
        );
    }
}

const PAINT: gesture::Gesture = gesture::Gesture::new("wood canoe: paint", shape_paint, draw_brush);

/// How far from the hull its painter stands, in tiles.
const BACK: f32 = 0.5;

pub const USES: Uses = prop(
    &[0.6, 1.25, 1.9],
    &[
        Action::Solo(act(PAINT, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, BACK)),
    ],
);

/// A brush stroked along the hull from side to side.
fn shape_paint(m: &Moment) -> Shape {
    let u = [-0.28, -0.1, 0.1, 0.28][m.f];
    Shape::one((m.back - 0.12, u, 0.72)).leaning((0.04, 0.05))
}

fn draw_brush(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let hand = a.hand();
        a.rod(r, hand, (hand.0 + 0.1, hand.1, hand.2 + 0.02), 0.014, PINE);
        a.card(
            r,
            (hand.0 + 0.12, hand.1),
            (0.07, 0.03),
            (hand.2 - 0.03, hand.2 + 0.07),
            RED,
        );
    }
}
