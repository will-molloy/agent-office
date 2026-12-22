//! Painted eggs lying on the floor, a few to each stretch of it.

use crate::scene::holiday::spots::clear;
use crate::scene::layout::{Layout, Tiles};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::room_shell::grain::{PX_X, PX_Y, hash};

const WHITE: Rgb = (252, 250, 244);

/// The pastels an egg is painted in, each with the colour of its stripe.
const PAINT: [(Rgb, Rgb); 5] = [
    ((250, 164, 190), WHITE),
    ((160, 206, 250), (250, 224, 120)),
    ((250, 226, 120), (240, 140, 170)),
    ((176, 232, 164), WHITE),
    ((204, 174, 244), (250, 224, 120)),
];

/// How far apart the stretches of floor an egg may lie in are, across and front to back, in tiles.
const CELL: (f32, f32) = (1.25, 1.0);

/// An egg's size across and front to back, in art pixels.
const SIZE: (i32, i32) = (5, 4);

/// Draws the eggs: at most one in a stretch of floor, in a clear spot.
pub fn draw(r: &mut Raster, layout: &Layout) {
    let camera = &layout.camera;
    let cols = (camera.floor_w / CELL.0).floor() as i32;
    let rows = (camera.depth / CELL.1).floor() as i32;
    for row in 0..rows {
        for col in 0..cols {
            let h = hash(col, row);
            if !h.is_multiple_of(2) {
                continue;
            }

            // The egg's top-left pixel, anywhere in the stretch with a pixel to spare.
            let span = |cell: f32, px: f32| ((cell * px) as i32 - SIZE.0.max(SIZE.1) - 1).max(1);
            let px = col * (CELL.0 * 16.0) as i32 + ((h >> 4) % span(CELL.0, 16.0) as u32) as i32;
            let py = row * (CELL.1 * 12.0) as i32 + ((h >> 12) % span(CELL.1, 12.0) as u32) as i32;
            let foot = Tiles::new(
                (px as f32 * PX_X, (px + SIZE.0) as f32 * PX_X),
                (py as f32 * PX_Y, (py + SIZE.1) as f32 * PX_Y),
            );
            if clear(layout, &foot) {
                egg(r, (px, py), PAINT[(h >> 20) as usize % PAINT.len()]);
            }
        }
    }
}

/// An egg whose top-left pixel is `(px, py)`: a rounded body with a stripe
/// across its middle, and a darker shadow along its lower edge.
fn egg(r: &mut Raster, (px, py): (i32, i32), (paint, stripe): (Rgb, Rgb)) {
    let mut row = |dy: i32, from: i32, to: i32, colour: Rgb| {
        let xs = ((px + from) as f32 * PX_X, (px + to) as f32 * PX_X);
        let ys = ((py + dy) as f32 * PX_Y, (py + dy + 1) as f32 * PX_Y);
        r.flat(xs, ys, 0.0, colour);
    };
    row(0, 1, 4, paint);
    row(1, 0, 5, paint);
    row(1, 1, 4, stripe);
    row(2, 0, 5, paint);
    row(3, 1, 4, dark(paint));
}
