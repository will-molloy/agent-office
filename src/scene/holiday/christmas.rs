//! Christmas: a garland of fairy lights along the back wall, a tree with
//! presents in the Idle room, and snow past the windows.

mod garland;
mod snow;
mod tree;

use crate::domain::room::Room;
use crate::scene::glow::Glow;
use crate::scene::holiday::decor::Decor;
use crate::scene::layout::{Furniture, Layout, Piece};
use crate::scene::raster::Raster;

pub use garland::sprite as bulbs;
pub use snow::sprite as flakes;
pub use tree::draw as draw_tree;
pub use tree::lights as tree_lights;

/// How many frames the fairy lights and the tree's lights cycle through.
pub const LIGHT_FRAMES: u8 = 4;

/// How many frames the snow cycles through.
pub const FLAKE_FRAMES: u8 = snow::FRAMES;

/// Draws the garland's cord and bows.
pub fn wall(r: &mut Raster, layout: &Layout) {
    garland::draw(r, layout.camera.floor_w);
}

/// The Idle room's tree, in the first clear corner of its back wall.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    match layout.camera.room {
        Room::Idle => tree::piece(layout).into_iter().collect(),
        Room::Department(_) => Vec::new(),
    }
}

/// The garland's bulbs, the tree's lights and the snow in each window.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let trees = layout
        .pieces
        .iter()
        .filter(|p| p.furniture == Furniture::Decor(Decor::Tree));
    garland::glows(layout.camera.floor_w)
        .chain(snow::glows(layout))
        .chain(trees.flat_map(tree::glow))
        .collect()
}
