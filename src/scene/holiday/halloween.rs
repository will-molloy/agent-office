//! Halloween: the room dimmed to night, pumpkins in the back corners and
//! cobwebs in the top ones, with a moon in each window.

mod cobweb;
mod moon;
mod night;
mod pumpkin;

use crate::scene::layout::{Layout, Piece};
use crate::scene::raster::Raster;

pub use night::palette;
pub use pumpkin::draw as draw_pumpkin;

/// Draws the cobwebs, and the moon in each window.
pub fn wall(r: &mut Raster, layout: &Layout) {
    moon::draw(r, layout);
    cobweb::draw(r, layout.camera.floor_w);
}

/// A pumpkin in each corner of the back wall that has room for one.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    pumpkin::pieces(layout)
}
