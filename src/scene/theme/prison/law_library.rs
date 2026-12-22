//! A steel shelf of identical law volumes, and consulting one.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

const VOLUMES: [Rgb; 3] = [(120, 36, 40), (44, 58, 92), (54, 84, 62)];
const GILT: Rgb = (214, 178, 78);

/// Where the volume a reader takes stands, across the shelf from the reader.
const VOLUME_U: f32 = 0.0;

pub static PROP: Prop = Prop {
    name: "prison: law library",
    size: (1.6, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.4),
        draw: side,
    }),
    uses: USES,
};

/// A steel frame with four shelves of law volumes, each with a gilt label.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for px in [x, x + 1.56] {
        r.cuboid((px, px + 0.04), (y, y + 0.4), (0.0, 1.6), p.metal);
    }
    r.cuboid((x, x + 1.6), (y, y + 0.2), (0.04, 1.6), dark(p.metal));
    for shelf in 0..4 {
        let z = 0.06 + shelf as f32 * 0.4;
        r.cuboid((x, x + 1.6), (y, y + 0.4), (z, z + 0.03), light(p.metal));
        for i in 0..8 {
            let bx = x + 0.08 + i as f32 * 0.185;
            let top = z + 0.3 - ((i + shelf) % 3) as f32 * 0.03;
            let c = VOLUMES[(i + shelf) % 3];
            r.on_front(y + 0.4, (bx, bx + 0.16), (z + 0.03, top), c);
            r.on_front(
                y + 0.4,
                (bx + 0.02, bx + 0.14),
                (top - 0.1, top - 0.06),
                GILT,
            );
        }
    }
}

/// The shelf from its end, its top row of volumes seen over the frame.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y0 + 1.0);
    w.block(r, (0.0, 0.4), (y0, y1), (0.0, 1.6), p.metal);
    let (e0, e1) = w.out(0.0, 0.4);
    for shelf in 0..4 {
        let z = 0.06 + shelf as f32 * 0.4;
        r.on_front(
            y1,
            (e0 + 0.03, e1 - 0.03),
            (z + 0.03, z + 0.33),
            dark(p.metal),
        );
        for i in 0..2 {
            let u = y0 + 0.08 + i as f32 * 0.4;
            let c = VOLUMES[(i + shelf) % 3];
            w.block(r, (0.04, 0.36), (u, u + 0.32), (z + 0.03, z + 0.3), c);
            w.block(
                r,
                (0.36, 0.37),
                (u + 0.04, u + 0.28),
                (z + 0.2, z + 0.24),
                GILT,
            );
        }
    }
}

const CONSULT: gesture::Gesture =
    gesture::Gesture::new("prison: consult law book", consult_shape, consult_draw);

const USES: Uses = prop(
    &[0.45, 1.15],
    &[Action::Solo(act(CONSULT, 0.0, REACH_BACK))],
);

fn consult_shape(m: &Moment) -> Shape {
    match m.f {
        0 => Shape::one((m.back - 0.02, VOLUME_U, 0.9)),
        1 => Shape::one((m.back - 0.1, VOLUME_U, 0.9)),
        2 => Shape::both([(0.16, 0.1, 0.84), (0.16, -0.12, 0.8)]),
        _ => Shape {
            head: -0.03,
            ..Shape::both([(0.16, 0.1, 0.84), (0.16, -0.12, 0.8)])
        },
    }
}

/// The gap on the shelf, the volume in hand and then opened at the chest.
fn consult_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, back) = (a.f(), a.back());
    let p = r.palette;
    match layer {
        Layer::Behind if f > 0 => {
            let us = (VOLUME_U - 0.09, VOLUME_U + 0.09);
            a.block(
                r,
                (back - 0.005, back + 0.005),
                us,
                (0.62, 0.98),
                dark(p.metal),
            );
        }
        Layer::Body if f == 1 => {
            let (bf, bu, bz) = a.hand();
            let c = VOLUMES[0];
            a.block(
                r,
                (bf, bf + 0.2),
                (bu - 0.04, bu + 0.04),
                (bz - 0.14, bz + 0.14),
                c,
            );
        }
        Layer::Behind if f >= 2 => {
            a.block(r, (0.17, 0.19), (-0.14, 0.14), (0.7, 0.94), VOLUMES[0]);
            a.block(r, (0.19, 0.2), (-0.12, -0.01), (0.72, 0.92), p.paper);
            a.block(r, (0.19, 0.2), (0.01, 0.12), (0.72, 0.92), p.paper);
        }
        _ => {}
    }
}
