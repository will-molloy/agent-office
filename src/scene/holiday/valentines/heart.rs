//! A small heart sticker.

use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const RED: Rgb = (218, 44, 76);

/// The heart's rows, `#` where it is coloured.
pub const ROWS: [&str; 4] = ["##.##", "#####", ".###.", "..#.."];

/// Sticks a heart with its bottom-left corner at `(x, z)` on the face of a
/// board on the plane `y`.
pub fn stick(r: &mut Raster, y: f32, (x, z): (f32, f32)) {
    for (row, line) in ROWS.iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                let colour = match (row, col) {
                    (0, 0) => light(RED),
                    (2, _) | (3, _) => dark(RED),
                    _ => RED,
                };
                let (px, pz) = (x + col as f32 * PX_X, z + (3 - row) as f32 * PX_Z);
                r.on_front(y, (px, px + PX_X), (pz, pz + PX_Z), colour);
            }
        }
    }
}
