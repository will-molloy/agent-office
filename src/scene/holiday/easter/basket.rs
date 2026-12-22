//! A wicker basket of painted eggs on a nest of grass.

use crate::scene::holiday::decor::Decor;
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::layout::{Furniture, Layout, Piece};
use crate::scene::raster::{Raster, Rgb, dark, light};

const WICKER: Rgb = (190, 140, 78);
const GRASS: Rgb = (108, 184, 84);

/// The basket's size across and front to back, in tiles, and how far the
/// search for a clear corner reaches.
const SIZE: (f32, f32) = (0.55, 0.4);
const REACH: f32 = 4.0;

/// The basket in the first clear corner of the back wall, the left one first.
pub fn piece(layout: &Layout) -> Option<Piece> {
    let found = [End::Left, End::Right]
        .into_iter()
        .find_map(|end| along_back(layout, SIZE, end, REACH))?;
    let at = (found.x0, found.y0);
    Some(Piece::new(Furniture::Decor(Decor::Basket), at, found))
}

/// Draws the basket with its back-left corner at `piece.at`.
pub fn draw(r: &mut Raster, piece: &Piece) {
    let (x, y) = piece.at;
    let (xs, ys) = ((x, x + SIZE.0), (y, y + SIZE.1));
    r.cuboid(xs, ys, (0.0, 0.2), WICKER);
    r.on_front(ys.1, xs, (0.07, 0.1), dark(WICKER));
    r.on_front(ys.1, xs, (0.14, 0.17), light(WICKER));
    r.flat(
        (x + 0.03, x + SIZE.0 - 0.03),
        (y + 0.03, ys.1 - 0.03),
        0.2,
        GRASS,
    );

    // The handle arches over the basket from side to side, behind the eggs.
    for hx in [x + 0.02, x + SIZE.0 - 0.06] {
        let ys = (y + 0.16, y + 0.22);
        r.cuboid((hx, hx + 0.04), ys, (0.2, 0.42), dark(WICKER));
    }
    let bar = (y + 0.16, y + 0.22);
    r.cuboid((x + 0.02, x + SIZE.0 - 0.02), bar, (0.42, 0.47), WICKER);
    let eggs = [
        (0.14, (250, 164, 190)),
        (0.28, (160, 206, 250)),
        (0.41, (250, 226, 120)),
    ];
    for (dx, colour) in eggs {
        let c = x + dx;
        let ys = (ys.1 - 0.2, ys.1 - 0.1);
        r.cuboid((c - 0.05, c + 0.05), ys, (0.2, 0.31), colour);
    }
}
