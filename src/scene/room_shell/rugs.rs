//! The rugs on a room's floor.

use crate::scene::layout::idle::{CORNER_W, COUCH_D, COUCH_L};
use crate::scene::raster::{Raster, blend};

/// Draws the rug under each of the Idle room's couch sets, whose back-left
/// corners are `corners`.
pub fn couches(r: &mut Raster, corners: &[(f32, f32)]) {
    let p = r.palette;
    for &(x, y) in corners {
        let xs = (x + 0.15 + COUCH_D + 0.1, x + CORNER_W - 0.25 - COUCH_D);
        let ys = (y + 0.15, y + COUCH_L - 0.15);
        r.flat(xs, ys, 0.0, blend(p.accents.idle, p.mat, 4));
    }
}
