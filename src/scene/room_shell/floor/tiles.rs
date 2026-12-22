//! Floors laid in square tiles.

use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine};

/// A weave cell is two art pixels square.
const CELL: (f32, f32) = (2.0 * PX_X, 2.0 * PX_Y);

/// Calls `tile` with each tile's corner and whether it is an even one.
fn each(laid: Laid, mut tile: impl FnMut((f32, f32), bool)) {
    let (across, down) = (laid.bounds.w.ceil() as u32, laid.bounds.d.ceil() as u32);
    for ty in 0..down {
        for tx in 0..across {
            tile((tx as f32, ty as f32), (tx + ty) % 2 == 0);
        }
    }
}

/// Tiles in two alternating tones.
pub fn checker(r: &mut Raster, laid: Laid) {
    each(laid, |(x, y), even| {
        let colour = match even {
            true => laid.base,
            false => blend(laid.base, (255, 255, 255), 1),
        };
        laid.bounds.fill(r, (x, x + 1.0), (y, y + 1.0), colour);
    });
}

/// Carpet tiles in two tones, with a woven grain when the picture is big
/// enough to show it.
pub fn weave(r: &mut Raster, laid: Laid) {
    let fine = fine(r);
    each(laid, |(x, y), even| {
        let tile = if even { laid.base } else { laid.alt };
        laid.bounds.fill(r, (x, x + 1.0), (y, y + 1.0), tile);
        if fine {
            grain(r, laid, (x, y), blend(tile, laid.seam, 4));
        }
    });
}

/// A checker of cells in `thread` over the tile at `(x, y)`.
fn grain(r: &mut Raster, laid: Laid, (x, y): (f32, f32), thread: Rgb) {
    let (across, down) = ((1.0 / CELL.0) as u32, (1.0 / CELL.1) as u32);
    for j in 0..down {
        for i in (j % 2..across).step_by(2) {
            let (cx, cy) = (x + i as f32 * CELL.0, y + j as f32 * CELL.1);
            laid.bounds
                .fill(r, (cx, cx + CELL.0), (cy, cy + CELL.1), thread);
        }
    }
}
