//! Easter: eggs dotted about the floor, and a basket of them in the Idle room.

mod basket;
mod eggs;

use crate::domain::room::Room;
use crate::scene::layout::{Layout, Piece};
use crate::scene::raster::Raster;

pub use basket::draw as draw_basket;

/// Draws the eggs lying on the floor.
pub fn floor(r: &mut Raster, layout: &Layout) {
    eggs::draw(r, layout);
}

/// The Idle room's basket, in the first clear corner of its back wall.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    match layout.camera.room {
        Room::Idle => basket::piece(layout).into_iter().collect(),
        Room::Department(_) => Vec::new(),
    }
}
