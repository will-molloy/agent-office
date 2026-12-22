//! A whiteboard.

use crate::scene::props::SHARED_Z;
use crate::scene::raster::{FRAME, INK, METAL, PAPER, Raster};

/// A whiteboard on legs, with sticky notes and a line of marker.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    for lx in [x + 0.1, x + 1.84] {
        r.cuboid((lx, lx + 0.06), (y + 0.1, y + 0.16), (0.0, SHARED_Z), METAL);
    }
    r.cuboid((x, x + 2.0), (y + 0.16, y + 0.22), (0.55, 1.55), FRAME);
    r.on_front(y + 0.22, (x + 0.05, x + 1.95), (0.6, 1.5), PAPER);
    let notes = [
        (250, 220, 90),
        (250, 150, 190),
        (130, 200, 250),
        (160, 230, 140),
    ];
    for (i, note) in notes.into_iter().enumerate() {
        let nx = x + 0.2 + i as f32 * 0.43;
        let nz = 1.05 + (i % 2) as f32 * 0.15;
        r.on_front(y + 0.22, (nx, nx + 0.3), (nz, nz + 0.25), note);
    }
    r.on_front(y + 0.22, (x + 0.25, x + 1.6), (0.85, 0.9), INK[0]);
}
