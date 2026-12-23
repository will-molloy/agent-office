//! A floor of square tiles in two alternating tones.

use crate::scene::camera::Camera;
use crate::scene::raster::{Raster, blend};

/// Draws `camera`'s floor in its palette's floor colour, leaning towards the
/// room's accent. Each tile is one tile of floor, and the last row and column
/// stop at the floor's edge.
pub fn draw(r: &mut Raster, camera: &Camera) {
    let p = r.palette;
    let (w, d) = (camera.floor_w, camera.depth);
    let base = blend(p.floor, p.accents.of(camera.room), 3);
    for ty in 0..d.ceil() as u32 {
        for tx in 0..w.ceil() as u32 {
            let colour = match (tx + ty) % 2 {
                0 => base,
                _ => blend(base, (255, 255, 255), 1),
            };
            let (x, y) = (tx as f32, ty as f32);
            r.flat((x, (x + 1.0).min(w)), (y, (y + 1.0).min(d)), 0.0, colour);
        }
    }
}
