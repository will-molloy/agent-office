//! New Year: bunting along the back wall and a countdown sign showing the
//! year, in place of the glass of each room's first window.

mod digits;
mod sign;

use crate::scene::holiday::bunting::{self, Flag};
use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb};

const STRING: Rgb = (96, 92, 110);
const PENNANT: [&str; 3] = ["#####", ".###.", "..#.."];
const FLAGS: [Flag; 4] = [
    Flag {
        rows: &PENNANT,
        colour: (240, 196, 64),
    },
    Flag {
        rows: &PENNANT,
        colour: (204, 212, 228),
    },
    Flag {
        rows: &PENNANT,
        colour: (156, 96, 206),
    },
    Flag {
        rows: &PENNANT,
        colour: (64, 188, 190),
    },
];

/// Draws the bunting and the year's sign.
pub fn wall(r: &mut Raster, layout: &Layout, year: u16) {
    bunting::draw(r, layout.camera.floor_w, STRING, &FLAGS);
    sign::draw(r, layout, year);
}
