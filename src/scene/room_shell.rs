//! A room's shell: the checkered floor with its rugs and front slab, and the
//! back wall with its windows. Furniture is drawn over it.

use crate::scene::camera::{SLAB, WALL_Z};
use crate::scene::layout::Layout;
use crate::scene::layout::idle::{CORNER_W, COUCH_D, COUCH_L};
use crate::scene::raster::{Raster, blend, dark, light};

/// Draws `layout`'s floor and its front slab, then the back wall with its windows.
pub fn draw(r: &mut Raster, layout: &Layout) {
    let camera = layout.camera;
    let p = camera.palette();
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
    for &(x, y) in &layout.rugs {
        let xs = (x + 0.15 + COUCH_D + 0.1, x + CORNER_W - 0.25 - COUCH_D);
        let ys = (y + 0.15, y + COUCH_L - 0.15);
        r.flat(xs, ys, 0.0, blend(p.accents.idle, p.mat, 4));
    }
    r.on_front(d, (0.0, w), (-SLAB, 0.0), dark(p.floor));
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), p.wall);
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(p.wall));
    for &x in &layout.windows {
        r.on_front(0.0, (x - 0.06, x + 1.66), (1.2, 2.0), p.frame);
        r.on_front(0.0, (x, x + 1.6), (1.26, 1.94), p.glass);
        r.on_front(0.0, (x + 0.77, x + 0.83), (1.26, 1.94), p.frame);
        r.on_front(0.0, (x + 0.15, x + 0.4), (1.6, 1.88), light(p.glass));
    }
    r.on_front(0.0, (0.0, w), (0.0, 0.1), dark(p.wall));
}
