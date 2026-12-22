//! Bunting hung along the top of the back wall.
//!
//! A cord sags between bows over the swags that keep clear of every opening,
//! and two pennants hang from each swag, following the cord.

use crate::scene::holiday::swag::{HANG, SPAN, bows, drop, swags};
use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const CORD: Rgb = (226, 184, 82);

/// The pennants' colours, in the order they hang along the wall.
const FLAGS: [Rgb; 4] = [
    (240, 196, 64),
    (72, 132, 228),
    (156, 96, 206),
    (64, 188, 190),
];

/// A pennant's rows from the top, `#` where it is coloured, and where each
/// of a swag's pennants starts, in art pixels from its bow.
const PENNANT: [&str; 3] = ["#####", ".###.", "..#.."];
const STARTS: [i32; 2] = [1, 10];

/// Fills one art pixel at `px` across the wall and `z` up.
fn dot(r: &mut Raster, px: i32, z: i32, colour: Rgb) {
    let x = px as f32 * PX_X;
    r.on_front(
        0.0,
        (x, x + PX_X),
        (z as f32 * PX_Z, (z + 1) as f32 * PX_Z),
        colour,
    );
}

/// Draws the cord and the pennants, and a knot at each bow.
pub fn wall(r: &mut Raster, layout: &Layout) {
    let swags = swags(layout);
    for &start in &swags {
        for px in start..start + SPAN {
            dot(r, px, HANG - drop(px, start), CORD);
        }
    }
    for (k, &start) in swags.iter().enumerate() {
        for (i, &at) in STARTS.iter().enumerate() {
            let colour = FLAGS[(k * STARTS.len() + i) % FLAGS.len()];
            for (col, _) in PENNANT[0].bytes().enumerate() {
                let px = start + at + col as i32;
                let below = HANG - drop(px, start);
                for (row, line) in PENNANT.iter().enumerate() {
                    if line.as_bytes()[col] == b'#' {
                        dot(r, px, below - 1 - row as i32, colour);
                    }
                }
            }
        }
    }
    for bow in bows(layout) {
        dot(r, bow, HANG, dark(CORD));
        dot(r, bow, HANG - 1, dark(CORD));
    }
}
