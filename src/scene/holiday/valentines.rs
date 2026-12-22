//! Valentine's Day: strings of paper hearts along the back wall, and hearts
//! stuck on the whiteboard and the pinboard.

mod heart;

use crate::scene::holiday::bunting::{self, Flag};
use crate::scene::layout::{Furniture, Layout, Piece};
use crate::scene::props::Prop;
use crate::scene::raster::{Raster, Rgb};

const STRING: Rgb = (190, 150, 160);
const FLAGS: [Flag; 3] = [
    Flag {
        rows: &heart::ROWS,
        colour: (218, 44, 76),
    },
    Flag {
        rows: &heart::ROWS,
        colour: (248, 150, 184),
    },
    Flag {
        rows: &heart::ROWS,
        colour: (180, 36, 84),
    },
];

/// Draws the strings of hearts.
pub fn wall(r: &mut Raster, layout: &Layout) {
    bunting::draw(r, layout.camera.floor_w, STRING, &FLAGS);
}

/// Sticks a heart on `piece` when it is a board.
pub fn on_piece(r: &mut Raster, piece: &Piece) {
    let (x, y) = piece.at;
    match piece.furniture {
        Furniture::Prop(Prop::Whiteboard) => heart::stick(r, y + 0.22, (x + 1.62, 0.64)),
        Furniture::Prop(Prop::Pinboard) => heart::stick(r, y + 0.18, (x + 0.9, 0.66)),
        _ => {}
    }
}
