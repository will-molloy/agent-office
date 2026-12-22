//! The rugs under the desk pairs and the Idle room's couch sets.

use crate::scene::layout::idle::{CORNER_W, COUCH_D, COUCH_L};
use crate::scene::layout::{Furniture, Layout, Piece, Tiles};
use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::grain::{PX_X, PX_Y};

/// How far a desk pair's rug reaches past its furniture, across and front to back, in tiles.
const MARGIN: (f32, f32) = (0.3, 0.12);

/// How many art pixels the border is wide, and how far in its inner line runs.
const BORDER: f32 = 2.0;
const LINE: f32 = 4.0;

/// Draws the rug under each of `layout`'s desk pairs.
pub fn desks(r: &mut Raster, layout: &Layout) {
    let p = r.palette;
    let accent = p.accents.of(layout.camera.room);
    let rug = blend(p.shell.rug, accent, p.shell.tint);
    let desks_and_chairs = layout
        .pieces
        .iter()
        .filter(|piece| matches!(piece.furniture, Furniture::Desk(_) | Furniture::Chair(_)));

    // Each pair adds its two chairs and two desks together.
    let pieces: Vec<&Piece> = desks_and_chairs.collect();
    for pair in pieces.chunks(4) {
        let first = pair[0].foot;
        let foot = pair.iter().fold(first, |a, piece| Tiles {
            x0: a.x0.min(piece.foot.x0),
            x1: a.x1.max(piece.foot.x1),
            y0: a.y0.min(piece.foot.y0),
            y1: a.y1.max(piece.foot.y1),
        });
        let xs = (foot.x0 - MARGIN.0, foot.x1 + MARGIN.0);
        let ys = (foot.y0 - MARGIN.1, foot.y1 + MARGIN.1);
        bordered(r, xs, ys, (rug, p.shell.rug_edge));
    }
}

/// A rug over `xs` by `ys` in the first colour, with a border and an inner line in the second.
fn bordered(r: &mut Raster, xs: (f32, f32), ys: (f32, f32), (rug, edge): (Rgb, Rgb)) {
    let inset = |n: f32| {
        (
            (xs.0 + n * PX_X, xs.1 - n * PX_X),
            (ys.0 + n * PX_Y, ys.1 - n * PX_Y),
        )
    };
    let (x, y) = inset(0.0);
    r.flat(x, y, 0.0, edge);
    let (x, y) = inset(BORDER);
    r.flat(x, y, 0.0, rug);
    let (x, y) = inset(LINE);
    r.flat(x, y, 0.0, edge);
    let (x, y) = inset(LINE + 1.0);
    r.flat(x, y, 0.0, rug);
}

/// Draws the rug under each of the Idle room's couch sets, whose back-left corners are `corners`.
pub fn couches(r: &mut Raster, corners: &[(f32, f32)]) {
    let p = r.palette;
    for &(x, y) in corners {
        let xs = (x + 0.15 + COUCH_D + 0.1, x + CORNER_W - 0.25 - COUCH_D);
        let ys = (y + 0.15, y + COUCH_L - 0.15);
        r.flat(xs, ys, 0.0, blend(p.accents.idle, p.mat, 4));
    }
}
