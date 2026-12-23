//! A case board of photos joined by red string, and pinning another link.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Uses, act, prop};

const CORK: Rgb = (150, 118, 80);
const STRING: Rgb = (200, 44, 40);
const SNAP: Rgb = (226, 224, 214);
const FACE: Rgb = (74, 60, 54);

/// Where each photo hangs, across the board and up it.
const PHOTOS: [(f32, f32); 6] = [
    (0.22, 1.28),
    (0.75, 1.0),
    (1.22, 1.3),
    (1.72, 1.02),
    (0.5, 0.72),
    (1.4, 0.7),
];

/// Which photos the string joins.
const LINKS: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (1, 4), (4, 5), (3, 5)];

pub static PROP: Prop = Prop {
    name: "prison: evidence board",
    size: (2.0, 0.25),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.3),
        draw: side,
    }),
    uses: USES,
};

/// A cork board on steel legs, pinned with photos and string.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for lx in [x + 0.1, x + 1.84] {
        r.cuboid((lx, lx + 0.06), (y + 0.1, y + 0.16), (0.0, 0.6), p.metal);
    }
    r.cuboid((x, x + 2.0), (y + 0.14, y + 0.2), (0.5, 1.55), p.frame);
    let face = y + 0.2;
    r.on_front(face, (x + 0.05, x + 1.95), (0.55, 1.5), CORK);

    let proj = r.projection;
    let at = |(u, z): (f32, f32)| proj.project((x + u + 0.1, face, z + 0.08));
    let width = (proj.scale.px() * 0.5).round().max(1.0) as i64;
    for (a, b) in LINKS {
        r.line(at(PHOTOS[a]), at(PHOTOS[b]), width, STRING);
    }
    for (u, z) in PHOTOS {
        r.on_front(face, (x + u, x + u + 0.2), (z, z + 0.16), SNAP);
        r.on_front(
            face,
            (x + u + 0.06, x + u + 0.14),
            (z + 0.03, z + 0.12),
            FACE,
        );
        r.on_front(
            face,
            (x + u + 0.08, x + u + 0.12),
            (z + 0.14, z + 0.18),
            STRING,
        );
    }
}

/// The board seen from its end, a rolling frame with a photo on its edge.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y0 + 0.9);
    for y in [y0 + 0.04, y1 - 0.1] {
        w.block(r, (0.04, 0.22), (y, y + 0.06), (0.0, 0.6), p.metal);
    }
    w.block(r, (0.0, 0.26), (y0, y1), (0.5, 1.55), p.frame);
    w.block(r, (0.2, 0.26), (y0 + 0.04, y1 - 0.04), (0.55, 1.5), CORK);
    let (e0, e1) = w.out(0.0, 0.26);
    r.on_front(y1, (e0, e1), (0.5, 1.55), dark(p.frame));
    for (i, (_, z)) in PHOTOS.iter().take(3).enumerate() {
        let u = y0 + 0.12 + i as f32 * 0.25;
        let (a0, a1) = w.out(0.2, 0.27);
        r.cuboid((a0, a1), (u, u + 0.14), (*z, z + 0.16), SNAP);
    }
}

const PIN: gesture::Gesture = gesture::Gesture::new("prison: pin string", pin_shape, pin_draw);

const USES: Uses = prop(&[0.55, 1.45], &[Action::Solo(act(PIN, 0.0, 0.3))]);

/// Where the hand is while it pulls the string across.
fn hand(m: &Moment) -> (f32, f32, f32) {
    let across = [-0.05, 0.1, 0.25, 0.1][m.f];
    let up = [1.2, 1.22, 1.18, 1.2][m.f];
    let reach = [m.back - 0.08, m.back, m.back - 0.04, m.back - 0.1][m.f];
    (reach, across, up)
}

fn pin_shape(m: &Moment) -> Shape {
    Shape::one(hand(m))
}

/// The string, running from the first pin to the hand.
fn pin_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (back, f) = (a.back(), a.f());
    let (_, u, z) = a.hand();
    let pinned = (back + 0.02, -0.3, 1.24);
    let tip = (back + 0.02, u, z);
    a.line(r, pinned, tip, STRING);
    if f == 1 {
        a.block(
            r,
            (back, back + 0.03),
            (u - 0.02, u + 0.02),
            (z, z + 0.06),
            SNAP,
        );
    }
}
