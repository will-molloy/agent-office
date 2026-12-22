//! A room's floor tiles, laid in one of a theme's patterns.

use crate::scene::camera::Camera;
use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::grain::{Bounds, PX_X, PX_Y, fine};
use crate::scene::room_shell::style::FloorPattern;

/// A weave cell is two art pixels square.
const CELL: (f32, f32) = (2.0 * PX_X, 2.0 * PX_Y);

/// Draws `camera`'s floor in `pattern`, each tone leaning towards the room's accent.
pub fn draw(r: &mut Raster, camera: &Camera, pattern: FloorPattern) {
    let p = r.palette;
    let accent = p.accents.of(camera.room);
    let lean = |colour| blend(colour, accent, p.shell.tint);
    let bounds = Bounds {
        w: camera.floor_w,
        d: camera.depth,
    };
    let (base, alt) = (lean(p.floor), lean(p.shell.floor_alt));
    let tiles = (0..camera.depth.ceil() as u32)
        .flat_map(|ty| (0..camera.floor_w.ceil() as u32).map(move |tx| (tx, ty)));
    for (tx, ty) in tiles {
        let (x, y) = (tx as f32, ty as f32);
        let spot = ((x, x + 1.0), (y, y + 1.0));
        let even = (tx + ty) % 2 == 0;
        match pattern {
            FloorPattern::Checker => {
                let colour = if even {
                    base
                } else {
                    blend(base, (255, 255, 255), 1)
                };
                bounds.fill(r, spot.0, spot.1, colour);
            }
            FloorPattern::Weave => {
                let tile = if even { base } else { alt };
                bounds.fill(r, spot.0, spot.1, tile);
                if fine(r) {
                    grain(r, bounds, (x, y), blend(tile, lean(p.shell.seam), 4));
                }
            }
        }
    }
}

/// A checker of cells in `thread` over the tile at `(x, y)`.
fn grain(r: &mut Raster, bounds: Bounds, (x, y): (f32, f32), thread: Rgb) {
    let (across, down) = ((1.0 / CELL.0) as u32, (1.0 / CELL.1) as u32);
    for j in 0..down {
        for i in (j % 2..across).step_by(2) {
            let (cx, cy) = (x + i as f32 * CELL.0, y + j as f32 * CELL.1);
            bounds.fill(r, (cx, cx + CELL.0), (cy, cy + CELL.1), thread);
        }
    }
}
