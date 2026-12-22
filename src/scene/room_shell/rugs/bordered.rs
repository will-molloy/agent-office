//! A rug with a border and an inner line, under a desk pair.

use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::grain::{PX_X, PX_Y};

/// How far a rug reaches past its desk pair, across and front to back, in tiles.
const MARGIN: (f32, f32) = (0.3, 0.12);

/// How many art pixels the border is wide, and how far in its inner line runs.
const BORDER: f32 = 2.0;
const LINE: f32 = 4.0;

/// Draws the rug under each of `layout`'s desk pairs, in the palette's rug
/// colour leaning towards the room's accent.
pub fn draw(r: &mut Raster, layout: &Layout) {
    let p = r.palette;
    let rug = blend(p.shell.rug, p.accents.of(layout.camera.room), 2);
    for foot in &layout.desk_pairs {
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
