//! A floor of boards laid across the room in staggered rows.

use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine};

/// How many rows a tile holds, so a row is six art pixels deep: a lit edge,
/// four rows of wood and a seam.
const ROWS: u32 = 2;

/// How many art pixels of wood lie between a board's lit edge and its seam.
const WOOD: u32 = 4;

/// The lengths a board comes in, in quarter tiles.
const LENGTHS: [u32; 4] = [6, 8, 10, 12];

/// The most quarter tiles a row's first board starts before the floor's edge.
const STAGGER: u32 = 12;

/// How many grain streaks a board has, and how long they are, in art pixels.
const STREAKS: i32 = 2;
const STREAK: (u32, u32) = (6, 12);

const WHITE: Rgb = (255, 255, 255);

/// A hash of a row and a board, which picks the same variation for a board
/// every time and on every platform.
fn hash(row: i32, board: i32) -> u32 {
    let mut h = (row as u32).wrapping_mul(0x9E37_79B1) ^ (board as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// Boards in rows half a tile deep, each row starting a different
/// distance in and each board one of four lengths and one of six tones.
///
/// A board has a dark seam along its bottom and left edges, a lit top edge, a
/// nail near each end and a couple of grain streaks. The boards of a row
/// depend only on the row, so a floor of any size lays the same boards.
pub fn draw(r: &mut Raster, laid: Laid) {
    let fine = fine(r);
    let tones = [
        laid.base,
        laid.alt,
        blend(laid.base, laid.alt, 5),
        blend(laid.base, laid.seam, 2),
        blend(laid.alt, WHITE, 1),
        blend(laid.base, laid.seam, 1),
    ];
    let rows = (laid.bounds.d * ROWS as f32).ceil() as i32;
    for row in 0..rows {
        let (y0, y1) = (row as f32 / ROWS as f32, (row + 1) as f32 / ROWS as f32);
        let mut x = -((hash(row, -1) % STAGGER) as f32) / 4.0;
        for board in 0.. {
            if x >= laid.bounds.w {
                break;
            }
            let h = hash(row, board);
            let length = LENGTHS[(h >> 4) as usize % LENGTHS.len()] as f32 / 4.0;
            let tone = tones[(h >> 8) as usize % tones.len()];
            let plank = Plank {
                row,
                board,
                xs: (x, x + length),
                ys: (y0, y1),
                tone,
            };
            match fine {
                true => plank.draw(r, laid),
                false => laid.bounds.fill(r, plank.xs, plank.ys, tone),
            }
            x += length;
        }
    }
}

/// One board of a row.
struct Plank {
    row: i32,
    board: i32,
    xs: (f32, f32),
    ys: (f32, f32),
    tone: Rgb,
}

impl Plank {
    /// Draws the board in full detail.
    fn draw(&self, r: &mut Raster, laid: Laid) {
        let ((x0, x1), (y0, y1)) = (self.xs, self.ys);
        let ends = x0 >= 0.0;
        let left = if ends { x0 + PX_X } else { 0.0 };
        let (inner_xs, inner_ys) = ((left, x1), (y0, y1 - PX_Y));
        laid.bounds.fill(r, (x0.max(0.0), x1), (y0, y1), laid.seam);
        laid.bounds.fill(r, inner_xs, inner_ys, self.tone);
        let lit = blend(self.tone, WHITE, 1);
        laid.bounds.fill(r, inner_xs, (y0, y0 + PX_Y), lit);
        self.grain(r, laid, left);
        self.nails(r, laid, ends);
    }

    /// A few streaks along the grain, one art pixel deep, in the two rows
    /// between the lit edge and the seam.
    fn grain(&self, r: &mut Raster, laid: Laid, left: f32) {
        let ((x0, x1), (y0, _)) = (self.xs, self.ys);
        let across = ((x1 - x0) / PX_X) as u32;
        for streak in 0..STREAKS {
            let h = hash(self.row * 31 + self.board, streak + 1);
            let long = STREAK.0 + (h >> 4) % (STREAK.1 - STREAK.0);
            let start = (h >> 10) % (across - STREAK.0);
            let depth = 1 + (h & 3) % WOOD;
            let colour = match (h >> 20) % 3 {
                0 => blend(self.tone, WHITE, 1),
                _ => blend(self.tone, laid.seam, 2),
            };
            let xs = (x0 + start as f32 * PX_X, x0 + (start + long) as f32 * PX_X);
            let ys = (y0 + depth as f32 * PX_Y, y0 + (depth + 1) as f32 * PX_Y);
            laid.bounds
                .fill(r, (xs.0.max(left), xs.1.min(x1)), ys, colour);
        }
    }

    /// A nail one art pixel in from each end of the board, where the end is on the floor.
    fn nails(&self, r: &mut Raster, laid: Laid, ends: bool) {
        let ((x0, x1), (y0, _)) = (self.xs, self.ys);
        let nail = blend(self.tone, laid.seam, 6);
        let ys = (y0 + 2.0 * PX_Y, y0 + 3.0 * PX_Y);
        if ends {
            let x = x0 + 2.0 * PX_X;
            laid.bounds.fill(r, (x, x + PX_X), ys, nail);
        }
        let x = x1 - 3.0 * PX_X;
        laid.bounds.fill(r, (x, x + PX_X), ys, nail);
    }
}
