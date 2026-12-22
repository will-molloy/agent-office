//! Strings of hearts hung along the top of the back wall.
//!
//! A string sags between bows over the swags that keep clear of every
//! opening, and two hearts hang from each swag, following the string.

use super::heart::{self, ROWS, WIDTH};
use crate::scene::holiday::swag::{HANG, bows, drop, swags};
use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

/// A string dark enough to read on Pink's blush wall.
const STRING: Rgb = (150, 92, 112);

/// The hearts' colours, in the order they hang along the wall.
pub const HEARTS: [Rgb; 4] = [
    (226, 48, 84),
    (250, 128, 170),
    (186, 30, 86),
    (240, 80, 120),
];

/// Where each of a swag's hearts starts, in art pixels from its bow.
const STARTS: [i32; 2] = [2, 9];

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

/// Draws the string and the hearts, and a knot at each bow.
pub fn wall(r: &mut Raster, layout: &Layout) {
    let swags = swags(layout);
    for &start in &swags {
        for px in start..start + crate::scene::holiday::swag::SPAN {
            dot(r, px, HANG - drop(px, start), STRING);
        }
    }
    for (k, &start) in swags.iter().enumerate() {
        for (i, &at) in STARTS.iter().enumerate() {
            let colour = HEARTS[(k * STARTS.len() + i) % HEARTS.len()];
            for col in 0..WIDTH {
                let px = start + at + col;
                let below = HANG - drop(px, start);
                for (row, line) in ROWS.iter().enumerate() {
                    if line.as_bytes()[col as usize] == b'#' {
                        let shade = heart::shade(colour, (row, col as usize));
                        dot(r, px, below - 1 - row as i32, shade);
                    }
                }
            }
        }
    }
    for bow in bows(layout) {
        dot(r, bow, HANG, dark(STRING));
        dot(r, bow, HANG - 1, dark(STRING));
    }
}
