//! Flags hung from a cord swagged along the top of the back wall.

use crate::scene::holiday::swag;
use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

/// How wide a flag is and how many art pixels apart they hang.
const WIDTH: i32 = 5;
const PERIOD: i32 = 6;

/// A flag: its rows from the top, `#` where it is coloured, and its colour.
#[derive(Clone, Copy)]
pub struct Flag {
    pub rows: &'static [&'static str],
    pub colour: Rgb,
}

/// Draws the cord in `string` across a wall `w` tiles wide, with `flags`
/// hung from it in turn, each following the cord's height.
pub fn draw(r: &mut Raster, w: f32, string: Rgb, flags: &[Flag]) {
    let swags = swag::layout(w);
    swag::cord(r, swags, |_| string);
    let per_swag = swag::SPAN_PX / PERIOD;
    for k in 0..swags.0 * per_swag {
        let swag_of = k / per_swag;
        let left = swags.1 + swag_of * swag::SPAN_PX + 1 + (k % per_swag) * PERIOD;
        let flag = flags[k as usize % flags.len()];
        for (dx, _) in (0..WIDTH).enumerate() {
            let px = left + dx as i32;
            let (below, _) = swag::row(px, swags.1);
            for (j, line) in flag.rows.iter().enumerate() {
                if line.as_bytes().get(dx) == Some(&b'#') {
                    let z = below - (j as f32 + 1.0) * PX_Z;
                    let x = px as f32 * PX_X;
                    r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), flag.colour);
                }
            }
        }
    }
}
