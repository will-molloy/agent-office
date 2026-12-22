//! What fills the openings in the back wall.

mod bars;
mod torches;
mod windows;

use crate::scene::glow::Glow;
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

/// A rectangle of the back wall, as its range along the wall and its range up
/// from the floor, both in tiles.
pub type Face = ((f32, f32), (f32, f32));

/// Where a sign can show in the opening whose left edge is `x` tiles along
/// the wall, as two faces that are read in order. A window shows one in each
/// pane and a banner shows one above the other.
pub fn faces(x: f32, openings: Openings) -> [Face; 2] {
    match openings {
        Openings::Windows | Openings::Bars => windows::panes(x),
        Openings::Torches => torches::lines(x),
    }
}

/// Draws what stands over the sky a sign fills `faces` with and behind its
/// text, such as the bars of a barred window.
pub fn in_front(r: &mut Raster, x: f32, openings: Openings) {
    match openings {
        Openings::Bars => bars::in_front(r, x),
        Openings::Windows | Openings::Torches => {}
    }
}

/// The glows `openings` has at each of `layout`'s window slots.
pub fn glows(layout: &Layout, openings: Openings) -> Vec<Glow> {
    match openings {
        Openings::Windows | Openings::Bars => Vec::new(),
        Openings::Torches => layout
            .windows
            .iter()
            .flat_map(|&x| torches::glows(x))
            .collect(),
    }
}
