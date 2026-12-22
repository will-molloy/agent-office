//! The year in gold on a night sky, where the first window's glass is.

use crate::scene::holiday::new_year::digits;
use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::style::Openings;

const SKY: Rgb = (14, 20, 54);
const GOLD: Rgb = (250, 206, 72);
const SPARK: Rgb = (214, 222, 255);

/// The glass's size, and the row of its lowest pixel, in art pixels.
const GLASS: (i32, i32) = (25, 7);
const LOW: i32 = 16;

/// The row of the lowest pixel of a banner between torches, which the sign covers.
const BANNER_LOW: i32 = 14;

/// Draws the sign over the first window of `layout`'s back wall, if it has one.
pub fn draw(r: &mut Raster, layout: &Layout, year: u16) {
    let Some(&x) = layout.windows.first() else {
        return;
    };
    let left = (x * 16.0).round() as i32;
    let (px, zpx, (width, height)) = match layout.camera.theme.style().openings {
        Openings::Windows | Openings::Bars => (left, LOW, GLASS),
        Openings::Torches => (left + 5, BANNER_LOW, (16, 9)),
    };
    let rect = |r: &mut Raster, (x0, z0): (i32, i32), (w, h): (i32, i32), colour: Rgb| {
        let xs = (x0 as f32 * PX_X, (x0 + w) as f32 * PX_X);
        r.on_front(0.0, xs, (z0 as f32 * PX_Z, (z0 + h) as f32 * PX_Z), colour);
    };
    rect(r, (px, zpx), (width, height), SKY);
    let inset = (width - digits::width(year)) / 2;
    let top = zpx + (height + 5) / 2 - 1;
    for (col, row) in digits::pixels(year) {
        rect(r, (px + inset + col, top - 1 - row), (1, 1), GOLD);
    }
    for (dx, dz) in [(2, 5), (width - 3, 4), (width - 6, 6), (4, 1)] {
        rect(r, (px + dx, zpx + dz), (1, 1), SPARK);
    }
}
