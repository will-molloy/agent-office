//! A poured concrete floor cut into large slabs by joints.

use crate::scene::raster::{Raster, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine, hash};

/// A slab's side, in tiles, and how many specks each tile holds.
const SLAB: u32 = 2;
const SPECKS: i32 = 3;

/// Slabs two tiles square, each a touch different in tone, with a joint along
/// its bottom and left edges and specks of grit over the tiles.
pub fn draw(r: &mut Raster, laid: Laid) {
    let fine = fine(r);
    let (across, down) = (laid.bounds.w.ceil() as u32, laid.bounds.d.ceil() as u32);
    for sy in 0..down.div_ceil(SLAB) {
        for sx in 0..across.div_ceil(SLAB) {
            let tone = match hash(sx as i32, sy as i32) % 3 {
                0 => laid.alt,
                1 => laid.base,
                _ => blend(laid.base, laid.alt, 5),
            };
            let (x, y) = ((sx * SLAB) as f32, (sy * SLAB) as f32);
            let side = SLAB as f32;
            if fine {
                laid.bounds.fill(r, (x, x + side), (y, y + side), laid.seam);
                let inner = ((x + PX_X, x + side), (y, y + side - PX_Y));
                laid.bounds.fill(r, inner.0, inner.1, tone);
            } else {
                laid.bounds.fill(r, (x, x + side), (y, y + side), tone);
            }
        }
    }
    if fine {
        for ty in 0..down {
            for tx in 0..across {
                specks(r, laid, (tx, ty));
            }
        }
    }
}

/// Grit on the tile `(tx, ty)`, a speck darker or lighter than the slab.
fn specks(r: &mut Raster, laid: Laid, (tx, ty): (u32, u32)) {
    for k in 0..SPECKS {
        let h = hash(tx as i32 * 7 + k, ty as i32 * 13 - k);
        let (dx, dy) = ((h % 15) as f32 * PX_X, ((h >> 8) % 11) as f32 * PX_Y);
        let (x, y) = (tx as f32 + dx + PX_X, ty as f32 + dy + PX_Y);
        let colour = match (h >> 16) % 3 {
            0 => laid.seam,
            1 => blend(laid.base, (255, 255, 255), 1),
            _ => blend(laid.base, laid.seam, 3),
        };
        laid.bounds.fill(r, (x, x + PX_X), (y, y + PX_Y), colour);
    }
}
