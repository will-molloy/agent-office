//! A window behind iron bars.

use crate::scene::raster::{Raster, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::openings::windows;

/// How many bars a window has.
const BARS: u32 = 7;

/// Draws the window whose left edge is `x` tiles along the wall, with its bars.
///
/// Each bar is an art pixel wide with a darker pixel beside it, so the glass
/// shows between them, and a crossbar holds them across the middle.
pub fn draw(r: &mut Raster, x: f32) {
    windows::draw(r, x);
    in_front(r, x);
}

/// Draws the bars and the crossbar of the window whose left edge is `x` tiles
/// along the wall, over whatever shows through the glass.
pub fn in_front(r: &mut Raster, x: f32) {
    let iron = r.palette.shell.iron;
    let (z0, z1) = (1.26, 1.94);
    for k in 0..BARS {
        let left = x + (k as f32 + 0.5) * 1.6 / BARS as f32 - PX_X;
        r.on_front(0.0, (left, left + PX_X), (z0, z1), light(iron));
        r.on_front(0.0, (left + PX_X, left + 2.0 * PX_X), (z0, z1), dark(iron));
    }
    let rail = (1.56, 1.56 + PX_Z);
    r.on_front(0.0, (x, x + 1.6), rail, iron);
}
