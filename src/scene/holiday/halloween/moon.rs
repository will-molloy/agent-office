//! A pale moon in the corner of each window's glass.

use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::style::Openings;

const MOON: Rgb = (240, 232, 190);

/// Where the moon's top-left pixel is, from the window's left edge and the
/// floor, in art pixels.
const AT: (i32, i32) = (19, 19);

/// The rows of the moon, one string a row, `#` where it is lit.
const CRESCENT: [&str; 4] = [".##.", "#...", "#...", ".##."];

/// Draws the moon in each of `layout`'s windows that has glass.
pub fn draw(r: &mut Raster, layout: &Layout) {
    let glass = match layout.camera.theme.style().openings {
        Openings::Windows | Openings::Bars => layout.windows.as_slice(),
        Openings::Torches => &[],
    };
    for &x in glass {
        let left = (x * 16.0).round() as i32 + AT.0;
        for (row, line) in CRESCENT.iter().enumerate() {
            for (col, c) in line.chars().enumerate() {
                if c == '#' {
                    let px = (left + col as i32) as f32 * PX_X;
                    let z = (AT.1 + 3 - row as i32) as f32 * PX_Z;
                    r.on_front(0.0, (px, px + PX_X), (z, z + PX_Z), MOON);
                }
            }
        }
    }
}
