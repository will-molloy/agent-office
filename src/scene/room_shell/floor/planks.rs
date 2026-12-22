//! A floor of boards laid across the room in staggered rows.

use crate::scene::raster::{Raster, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine, hash};

/// A board's length, and how many rows a tile holds.
const LENGTH: f32 = 2.0;
const ROWS: u32 = 3;

/// Boards in rows a third of a tile deep, each row starting at a different
/// half tile, every board a little different in tone. A board has a seam
/// along its bottom and left edges, and a lit top edge.
pub fn draw(r: &mut Raster, laid: Laid) {
    let fine = fine(r);
    let rows = (laid.bounds.d * ROWS as f32).ceil() as i32;
    for row in 0..rows {
        let (y0, y1) = (row as f32 / ROWS as f32, (row + 1) as f32 / ROWS as f32);
        let mut x = (hash(row, -1) % 4) as f32 * LENGTH / 4.0 - LENGTH;
        for board in 0.. {
            if x >= laid.bounds.w {
                break;
            }
            let tone = match hash(row, board) % 4 {
                0 => laid.base,
                1 => laid.alt,
                2 => blend(laid.base, laid.alt, 5),
                _ => blend(laid.base, laid.seam, 2),
            };
            let (left, right) = (x.max(0.0), x + LENGTH);
            if fine {
                let inner = (if x < 0.0 { left } else { left + PX_X }, right);
                laid.bounds.fill(r, (left, right), (y0, y1), laid.seam);
                laid.bounds.fill(r, inner, (y0, y1 - PX_Y), tone);
                let lit = blend(tone, (255, 255, 255), 1);
                laid.bounds.fill(r, inner, (y0, y0 + PX_Y), lit);
            } else {
                laid.bounds.fill(r, (left, right), (y0, y1), tone);
            }
            x += LENGTH;
        }
    }
}
