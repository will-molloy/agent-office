//! A jack-o'-lantern.

use crate::scene::holiday::decor::Decor;
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::layout::{Furniture, Layout, Piece};
use crate::scene::raster::{Raster, Rgb, dark};

const SKIN: Rgb = (232, 118, 28);
const STEM: Rgb = (74, 120, 52);
const GLOW: Rgb = (255, 208, 70);

/// A pumpkin's size across and front to back, in tiles, and how far the
/// search for a clear corner reaches.
const SIZE: (f32, f32) = (0.44, 0.34);
const REACH: f32 = 3.0;

/// A pumpkin in each corner of the back wall that has room for one.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    [End::Left, End::Right]
        .into_iter()
        .filter_map(|end| along_back(layout, SIZE, end, REACH))
        .map(|foot| {
            let at = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
            Piece::new(Furniture::Decor(Decor::Pumpkin), at, foot)
        })
        .collect()
}

/// Draws the pumpkin standing at `piece`'s middle, its lit face towards the viewer.
pub fn draw(r: &mut Raster, piece: &Piece) {
    let (cx, cy) = piece.at;
    r.cuboid(
        (cx - 0.15, cx + 0.15),
        (cy - 0.11, cy + 0.11),
        (0.0, 0.06),
        SKIN,
    );
    r.cuboid(
        (cx - 0.21, cx + 0.21),
        (cy - 0.15, cy + 0.15),
        (0.06, 0.22),
        SKIN,
    );
    r.cuboid(
        (cx - 0.15, cx + 0.15),
        (cy - 0.11, cy + 0.11),
        (0.22, 0.28),
        SKIN,
    );
    r.cuboid(
        (cx - 0.03, cx + 0.03),
        (cy - 0.03, cy + 0.03),
        (0.28, 0.38),
        STEM,
    );
    let face = cy + 0.15;
    for x in [cx - 0.07, cx + 0.07] {
        r.on_front(face, (x - 0.04, x + 0.04), (0.14, 0.19), dark(SKIN));
    }
    r.on_front(face, (cx - 0.1, cx + 0.1), (0.07, 0.11), dark(SKIN));
    for x in [cx - 0.07, cx + 0.07] {
        r.on_front(face, (x - 0.03, x + 0.03), (0.15, 0.18), GLOW);
    }
    r.on_front(face, (cx - 0.08, cx + 0.08), (0.08, 0.1), GLOW);
}
