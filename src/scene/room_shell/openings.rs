//! What fills the openings in the back wall.

mod bars;
pub mod torches;
mod windows;

use crate::scene::layout::Layout;
use crate::scene::raster::Raster;
use crate::scene::room_shell::style::Openings;

/// Draws `openings` at each of `layout`'s window slots.
pub fn draw(r: &mut Raster, layout: &Layout, openings: Openings) {
    match openings {
        Openings::Windows => layout.windows.iter().for_each(|&x| windows::draw(r, x)),
        Openings::Bars => layout.windows.iter().for_each(|&x| bars::draw(r, x)),
        Openings::Torches => {
            let accent = r.palette.accents.of(layout.camera.room);
            layout
                .windows
                .iter()
                .for_each(|&x| torches::draw(r, x, accent));
        }
    }
}
