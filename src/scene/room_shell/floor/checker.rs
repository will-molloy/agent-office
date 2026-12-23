//! A floor of square tiles in two alternating tones.

use crate::scene::raster::{Raster, blend};
use crate::scene::room_shell::floor::{Laid, each_tile};

/// Draws `laid`'s floor, each tile one tile of floor, alternating the base
/// colour with a lighter one.
pub fn draw(r: &mut Raster, laid: Laid) {
    each_tile(laid, |(x, y), even| {
        let colour = match even {
            true => laid.base,
            false => blend(laid.base, (255, 255, 255), 1),
        };
        laid.bounds.fill(r, (x, x + 1.0), (y, y + 1.0), colour);
    });
}
