//! A pinboard.

use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::{Raster, dark};
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "pinboard",
    size: (1.4, 0.2),
    origin: Origin::Corner,
    front,
    side: None,
    uses: uses::NONE,
};

/// A cork pinboard of pinned sketches.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.18;
    r.cuboid((x, x + 1.4), (y + 0.1, face), (0.6, SHARED_Z), dark(p.wood));
    r.on_front(face, (x + 0.05, x + 1.35), (0.65, 1.55), (196, 152, 100));
    let sketches = [
        (x + 0.12, 1.05),
        (x + 0.55, 1.17),
        (x + 0.95, 1.0),
        (x + 0.3, 0.73),
    ];
    for ((sx, sz), ink) in sketches.into_iter().zip(p.ink) {
        r.on_front(face, (sx, sx + 0.35), (sz, sz + 0.3), p.paper);
        r.on_front(face, (sx + 0.06, sx + 0.29), (sz + 0.12, sz + 0.16), ink);
        r.on_front(face, (sx + 0.08, sx + 0.18), (sz + 0.06, sz + 0.24), ink);
        r.on_front(
            face,
            (sx + 0.15, sx + 0.2),
            (sz + 0.26, sz + 0.3),
            (220, 60, 60),
        );
    }
}
