//! A window: glass in a frame with a mullion and a glint.

use crate::scene::raster::{Raster, light};
use crate::scene::room_shell::openings::Face;

/// The two panes of the glass of the window whose left edge is `x` tiles
/// along the wall, either side of the mullion.
pub fn panes(x: f32) -> [Face; 2] {
    [
        ((x, x + 0.77), (1.26, 1.94)),
        ((x + 0.83, x + 1.6), (1.26, 1.94)),
    ]
}

/// Draws the window whose left edge is `x` tiles along the wall.
pub fn draw(r: &mut Raster, x: f32) {
    let p = r.palette;
    r.on_front(0.0, (x - 0.06, x + 1.66), (1.2, 2.0), p.frame);
    r.on_front(0.0, (x, x + 1.6), (1.26, 1.94), p.glass);
    r.on_front(0.0, (x + 0.77, x + 0.83), (1.26, 1.94), p.frame);
    r.on_front(0.0, (x + 0.15, x + 0.4), (1.6, 1.88), light(p.glass));
}
