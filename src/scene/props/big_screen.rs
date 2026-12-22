//! A big screen.

use crate::scene::raster::{CODE, DARK, GREEN, METAL, Raster, SCREEN};

/// A big screen on a stand, showing a bar chart and code.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    for lx in [x + 0.3, x + 1.45] {
        r.cuboid((lx, lx + 0.06), (y + 0.12, y + 0.18), (0.0, 0.75), METAL);
    }
    r.cuboid((x, x + 1.8), (y + 0.18, y + 0.28), (0.7, 1.6), DARK);
    let face = y + 0.28;
    r.on_front(face, (x + 0.06, x + 1.74), (0.76, 1.54), SCREEN);
    for (i, bar) in [0.3, 0.5, 0.4, 0.62, 0.52].into_iter().enumerate() {
        let bx = x + 0.15 + i as f32 * 0.16;
        r.on_front(face, (bx, bx + 0.1), (0.85, 0.85 + bar), GREEN);
    }
    for (i, code) in CODE.into_iter().enumerate() {
        let lz = 1.42 - i as f32 * 0.14;
        let end = x + 1.15 + ((i * 3) % 4) as f32 * 0.12;
        r.on_front(face, (x + 1.0, end), (lz - 0.05, lz), code);
    }
}
