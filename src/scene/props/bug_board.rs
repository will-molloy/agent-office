//! A bug board.

use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::Raster;
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "bug board",
    size: (1.4, 0.2),
    origin: Origin::Corner,
    front,
    side: None,
    uses: uses::NONE,
};

/// A board of bug cards in three columns: open, in progress and fixed.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.18;
    r.cuboid((x, x + 1.4), (y + 0.1, face), (0.6, SHARED_Z), p.frame);
    r.on_front(face, (x + 0.05, x + 1.35), (0.65, 1.55), p.paper);
    for (col, note) in [p.fail, (240, 200, 70), p.green].into_iter().enumerate() {
        let cx = x + 0.1 + col as f32 * 0.43;
        r.on_front(face, (cx, cx + 0.36), (1.43, 1.48), p.dark);
        for row in 0..(3 - col) {
            let nz = 1.15 - row as f32 * 0.22;
            r.on_front(face, (cx + 0.04, cx + 0.3), (nz, nz + 0.18), note);
        }
    }
}
