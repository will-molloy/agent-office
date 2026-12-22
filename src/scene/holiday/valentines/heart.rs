//! A small paper heart, hung on a string or stuck on a board.

use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

/// The heart's rows from the top, `#` where it is coloured.
pub const ROWS: [&str; 4] = ["##.##", "#####", ".###.", "..#.."];

/// The heart's width, in art pixels.
pub const WIDTH: i32 = 5;

/// A heart's colour at `(row, col)`: a glint at the top left, and the lower
/// two rows in shade so the outline reads on a pale wall.
pub fn shade(colour: Rgb, (row, col): (usize, usize)) -> Rgb {
    match (row, col) {
        (0, 0) => light(colour),
        (2.., _) => dark(colour),
        _ => colour,
    }
}

/// Sticks a heart of `colour` with its bottom-left corner at `(x, z)` on the
/// face of a board on the plane `y`.
pub fn stick(r: &mut Raster, y: f32, (x, z): (f32, f32), colour: Rgb) {
    for (row, line) in ROWS.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                let (px, pz) = (x + col as f32 * PX_X, z + (3 - row) as f32 * PX_Z);
                let colour = shade(colour, (row, col));
                r.on_front(y, (px, px + PX_X), (pz, pz + PX_Z), colour);
            }
        }
    }
}
