//! A floor of flagstones laid in staggered rows.

use crate::scene::raster::{Raster, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine, hash};

/// A row's depth in tiles, and the widths a stone takes.
const ROW: f32 = 2.0 / 3.0;
const WIDTHS: [f32; 3] = [1.0, 1.5, 2.0];

/// Flagstones in rows two thirds of a tile deep, each stone one of three
/// widths and a little different in tone, some cracked. A stone has a seam
/// along its bottom and left edges and a lit top edge.
pub fn draw(r: &mut Raster, laid: Laid) {
    let fine = fine(r);
    let rows = (laid.bounds.d / ROW).ceil() as i32;
    for row in 0..rows {
        let (y0, y1) = (row as f32 * ROW, (row + 1) as f32 * ROW);
        let mut x = -((hash(row, -1) % 4) as f32) * 0.5;
        for stone in 0.. {
            if x >= laid.bounds.w {
                break;
            }
            let h = hash(row, stone);
            let width = WIDTHS[(h % 3) as usize];
            let tone = match (h >> 4) % 4 {
                0 => laid.base,
                1 => laid.alt,
                2 => blend(laid.base, laid.alt, 5),
                _ => blend(laid.base, laid.seam, 2),
            };
            let (left, right) = (x.max(0.0), x + width);
            if fine {
                let inner = (if x < 0.0 { left } else { left + PX_X }, right);
                laid.bounds.fill(r, (left, right), (y0, y1), laid.seam);
                laid.bounds.fill(r, inner, (y0, y1 - PX_Y), tone);
                let lit = blend(tone, (255, 255, 255), 1);
                laid.bounds.fill(r, inner, (y0, y0 + PX_Y), lit);
                if (h >> 8).is_multiple_of(3) {
                    let cx = left + 0.25 + ((h >> 12) % 6) as f32 * 0.1;
                    let cy = y0 + 0.2 + ((h >> 16) % 3) as f32 * 0.1;
                    laid.bounds
                        .fill(r, (cx, cx + 3.0 * PX_X), (cy, cy + PX_Y), laid.seam);
                    laid.bounds.fill(
                        r,
                        (cx + 3.0 * PX_X, cx + 5.0 * PX_X),
                        (cy + PX_Y, cy + 2.0 * PX_Y),
                        laid.seam,
                    );
                }
            } else {
                laid.bounds.fill(r, (left, right), (y0, y1), tone);
            }
            x += width;
        }
    }
}
