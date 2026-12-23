//! A wall phone in a steel hood, and making a call on it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Uses, act, prop};

const HOOD: Rgb = (60, 98, 150);
const HANDSET: Rgb = (30, 32, 38);

pub static PROP: Prop = Prop {
    name: "prison: payphone",
    size: (0.9, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.5, 0.4),
        draw: side,
    }),
    uses: USES,
};

/// A hooded phone on a steel post: dial, coin slot, handset on its hook.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x + 0.1, x + 0.8), (y, y + 0.1), (0.0, 1.55), p.metal);
    r.cuboid((x + 0.06, x + 0.84), (y + 0.02, y + 0.4), (1.1, 1.5), HOOD);
    r.on_front(y + 0.4, (x + 0.1, x + 0.8), (1.34, 1.46), light(HOOD));
    r.on_front(y + 0.4, (x + 0.3, x + 0.6), (1.38, 1.44), p.paper);
    r.cuboid(
        (x + 0.16, x + 0.74),
        (y + 0.02, y + 0.3),
        (0.68, 1.1),
        p.dark,
    );
    for row in 0..4 {
        for col in 0..3 {
            let (kx, kz) = (x + 0.46 + col as f32 * 0.09, 0.76 + row as f32 * 0.08);
            r.on_front(y + 0.3, (kx, kx + 0.06), (kz, kz + 0.05), p.lit);
        }
    }
    r.on_front(y + 0.3, (x + 0.2, x + 0.36), (0.9, 0.96), light(p.metal));
    r.on_front(y + 0.3, (x + 0.24, x + 0.32), (0.88, 0.98), dark(p.metal));

    // The handset on the left of the hood.
    r.cuboid(
        (x + 0.12, x + 0.22),
        (y + 0.3, y + 0.38),
        (1.1, 1.3),
        HANDSET,
    );
    r.cuboid((x + 0.1, x + 0.24), (y + 0.3, y + 0.4), (1.3, 1.4), HANDSET);
    r.cuboid(
        (x + 0.1, x + 0.24),
        (y + 0.3, y + 0.4),
        (0.98, 1.1),
        HANDSET,
    );
}

fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let y0 = w.foot.y0;
    w.block(r, (0.0, 0.1), (y0 + 0.04, y0 + 0.46), (0.0, 1.55), p.metal);
    w.block(r, (0.02, 0.4), (y0, y0 + 0.5), (1.1, 1.5), HOOD);
    w.block(r, (0.02, 0.3), (y0 + 0.06, y0 + 0.44), (0.68, 1.1), p.dark);
    let (e0, e1) = w.out(0.02, 0.4);
    r.on_front(y0 + 0.5, (e0 + 0.03, e1 - 0.03), (1.2, 1.46), light(HOOD));
    r.on_front(y0 + 0.5, (e0 + 0.08, e1 - 0.08), (1.34, 1.4), p.paper);
}

const CALL: gesture::Gesture = gesture::Gesture::new("prison: make a call", call_shape, call_draw);

const USES: Uses = prop(&[0.17], &[Action::Solo(act(CALL, 0.0, 0.35))]);

/// The handset held at the ear while the other hand rests on the hood.
fn call_shape(m: &Moment) -> Shape {
    let nod = [0.0, 0.01, 0.0, 0.01][m.f];
    Shape {
        head: [0.0, 0.0, 0.02, 0.0][m.f],
        ..Shape::both([(0.08, 0.2, m.neck - 0.04 + nod), (m.back - 0.05, -0.2, 0.9)])
    }
}

/// The handset, with its cord looping back to the hood.
fn call_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, u, z) = a.hand();
    a.block(
        r,
        (f - 0.04, f + 0.04),
        (u - 0.03, u + 0.03),
        (z - 0.12, z + 0.12),
        HANDSET,
    );
    a.block(
        r,
        (f - 0.05, f + 0.05),
        (u - 0.05, u + 0.05),
        (z + 0.1, z + 0.15),
        HANDSET,
    );
    a.block(
        r,
        (f - 0.05, f + 0.05),
        (u - 0.05, u + 0.05),
        (z - 0.15, z - 0.1),
        HANDSET,
    );
    a.line(
        r,
        (a.back() + 0.04, u - 0.2, 1.0),
        (f, u, z - 0.1),
        r.palette.dark,
    );
}
