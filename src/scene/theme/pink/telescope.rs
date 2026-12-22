//! A brass-banded telescope on a tripod, which research agents look through.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, light};
use crate::scene::theme::pink::art::{BUTTER, CHARCOAL, GOLD, TEAL, WHITE};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const LOOK: Gesture = Gesture::new("pink: look through telescope", look_shape, look_draw);

pub static PROP: Prop = Prop {
    name: "pink: telescope",
    size: (0.9, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.5),
        draw: side,
    }),
    uses: prop(&[0.62], &[Action::Solo(act(LOOK, 0.0, REACH_BACK))]),
};

/// Where the tube's eyepiece end is, across from the prop's left and up.
const EYEPIECE: (f32, f32) = (0.68, 1.0);

/// A leg of small cubes from the mount `(mx, my, mz)` to the floor at `(fx, fy)`.
fn leg(r: &mut Raster, (mx, my, mz): (f32, f32, f32), (fx, fy): (f32, f32)) {
    for i in 0..=12 {
        let t = i as f32 / 12.0;
        let (px, py, pz) = (mx + (fx - mx) * t, my + (fy - my) * t, mz * (1.0 - t));
        r.cuboid(
            (px - 0.035, px + 0.035),
            (py - 0.035, py + 0.035),
            (pz, pz + 0.07),
            GOLD,
        );
    }
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let mount = (x + 0.45, y + 0.22, 0.95);
    leg(r, mount, (x + 0.12, y + 0.42));
    leg(r, mount, (x + 0.78, y + 0.42));
    leg(r, mount, (x + 0.45, y + 0.06));
    r.cuboid(
        (x + 0.36, x + 0.54),
        (y + 0.15, y + 0.3),
        (0.88, 1.04),
        GOLD,
    );
    for i in 0..17usize {
        let t = i as f32 / 16.0;
        let (px, pz) = (EYEPIECE.0 - t * 0.5, EYEPIECE.1 + t * 0.58);
        let half = 0.07 + 0.04 * t;
        let band = i == 5 || i == 11;
        let colour = if band {
            BUTTER
        } else if i.is_multiple_of(2) {
            TEAL
        } else {
            light(TEAL)
        };
        r.cuboid(
            (x + px - half, x + px + half),
            (y + 0.22 - half, y + 0.22 + half),
            (pz - half, pz + half),
            colour,
        );
    }
    let (lx, lz) = (EYEPIECE.0 - 0.5, EYEPIECE.1 + 0.58);
    r.cuboid(
        (x + lx - 0.15, x + lx + 0.1),
        (y + 0.2, y + 0.3),
        (lz - 0.15, lz + 0.15),
        BUTTER,
    );
    r.on_front(
        y + 0.3,
        (x + lx - 0.1, x + lx + 0.05),
        (lz - 0.1, lz + 0.1),
        WHITE,
    );
    r.cuboid(
        (x + 0.62, x + 0.74),
        (y + 0.18, y + 0.26),
        (0.94, 1.04),
        CHARCOAL,
    );
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let mid = (y0 + y1) / 2.0;
    for ly in [mid - 0.3, mid + 0.25] {
        w.block(r, (0.18, 0.24), (ly, ly + 0.05), (0.0, 0.95), GOLD);
    }
    w.block(r, (0.1, 0.34), (mid - 0.06, mid + 0.06), (0.9, 1.02), GOLD);
    for i in 0..11 {
        let t = i as f32 / 10.0;
        let z = 1.0 + t * 0.4;
        let along = mid + 0.28 - t * 0.5;
        let colour = if i == 3 || i == 8 { BUTTER } else { TEAL };
        w.block(
            r,
            (0.14, 0.28),
            (along - 0.06, along + 0.06),
            (z - 0.06, z + 0.06),
            colour,
        );
    }
}

fn look_shape(m: &Moment) -> Shape {
    let (u, z) = [(0.22, 0.98), (0.24, 1.1), (0.22, 1.2), (0.2, 1.08)][m.f];
    Shape {
        head: 0.0,
        ..Shape::one((m.back + 0.04, u, z)).leaning((0.1, 0.05))
    }
}

/// A star twinkling over the lens.
fn look_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let f = a.f();
    if f.is_multiple_of(2) {
        let (x, y, _) = a.at(a.back() + 0.1, -0.35, 0.0);
        let z = 1.72 + 0.04 * f as f32;
        r.on_front(y, (x - 0.02, x + 0.02), (z - 0.08, z + 0.08), BUTTER);
        r.on_front(y, (x - 0.06, x + 0.06), (z - 0.02, z + 0.02), BUTTER);
    }
}
