//! The pieces holidays stand among the furniture.

use crate::scene::holiday::{christmas, easter, halloween};
use crate::scene::layout::Piece;
use crate::scene::raster::Raster;

/// What a decorating piece is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Decor {
    /// A Christmas tree with presents under it.
    Tree,

    /// An Easter basket of painted eggs.
    Basket,

    /// A jack-o'-lantern.
    Pumpkin,
}

/// Draws `piece`, a decoration of the kind `decor`.
pub fn draw(r: &mut Raster, decor: Decor, piece: &Piece) {
    match decor {
        Decor::Tree => christmas::draw_tree(r, piece),
        Decor::Basket => easter::draw_basket(r, piece),
        Decor::Pumpkin => halloween::draw_pumpkin(r, piece),
    }
}
