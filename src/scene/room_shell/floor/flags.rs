//! A floor of flagstones laid in staggered rows.

use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine, hash};

/// A row's depth, a tile, and the widths a stone takes, in art pixels.
const DEPTH: i32 = 12;
const WIDTHS: [i32; 6] = [16, 20, 24, 28, 32, 40];

/// The most art pixels a row's first stone starts before the floor's edge.
const STAGGER: i32 = 20;

const WHITE: Rgb = (255, 255, 255);

/// Stones in rows a tile deep, each stone one of six widths and one of six
/// tones, some cracked.
///
/// A stone has a seam along its bottom and left edges, a shaded edge above the
/// seam, a lit top edge and a few specks. The stones of a row depend only on
/// the row, so a floor of any size lays the same stones, and the rows lie on
/// the tile grid the furniture stands on.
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
    let across = (laid.bounds.w / PX_X).ceil() as i32;
    let down = (laid.bounds.d / PX_Y).ceil() as i32;
    for row in 0..(down + DEPTH - 1) / DEPTH {
        let (y, depth) = (row * DEPTH, DEPTH);
        let mut x = -((hash(row, -1) % STAGGER as u32) as i32);
        for stone in 0.. {
            if x >= across {
                break;
            }
            let h = hash(row, stone);
            let width = WIDTHS[(h >> 3) as usize % WIDTHS.len()];
            let flag = Flag {
                h,
                xs: (x, x + width),
                ys: (y, y + depth),
                tone: tones[(h >> 9) as usize % tones.len()],
            };
            match fine {
                true => flag.draw(r, laid),
                false => flag.fill(r, laid, flag.tone),
            }
            x += width;
        }
    }
}

/// One stone of a row, its edges in art pixels from the floor's corner, and a
/// hash that picks its details.
struct Flag {
    h: u32,
    xs: (i32, i32),
    ys: (i32, i32),
    tone: Rgb,
}

impl Flag {
    /// Fills the part of `xs` by `ys`, in art pixels from the stone's own
    /// corner, with `colour`. Nothing is drawn before the floor's left edge.
    fn fill(&self, r: &mut Raster, laid: Laid, colour: Rgb) {
        self.fill_within(
            r,
            laid,
            (0, self.xs.1 - self.xs.0),
            (0, self.ys.1 - self.ys.0),
            colour,
        );
    }

    fn fill_within(
        &self,
        r: &mut Raster,
        laid: Laid,
        (x0, x1): (i32, i32),
        (y0, y1): (i32, i32),
        colour: Rgb,
    ) {
        let left = (self.xs.0 + x0).max(0);
        let right = self.xs.0 + x1;
        if left >= right {
            return;
        }
        let xs = (left as f32 * PX_X, right as f32 * PX_X);
        let ys = (
            (self.ys.0 + y0) as f32 * PX_Y,
            (self.ys.0 + y1) as f32 * PX_Y,
        );
        laid.bounds.fill(r, xs, ys, colour);
    }

    /// Draws the stone in full detail.
    fn draw(&self, r: &mut Raster, laid: Laid) {
        let (w, d) = (self.xs.1 - self.xs.0, self.ys.1 - self.ys.0);
        let whole = self.xs.0 >= 0;
        let inner = if whole { 1 } else { 0 };
        let seam = blend(self.tone, laid.seam, 7);
        self.fill_within(r, laid, (0, w), (0, d), laid.seam);
        self.fill_within(r, laid, (inner, w), (0, d - 1), self.tone);
        self.fill_within(
            r,
            laid,
            (inner, w),
            (d - 2, d - 1),
            blend(self.tone, laid.seam, 2),
        );
        self.fill_within(r, laid, (inner, w), (0, 1), blend(self.tone, WHITE, 1));
        self.specks(r, laid, (inner, w, d));
        if (self.h >> 14).is_multiple_of(6) {
            self.crack(r, laid, (inner, w, d), seam);
        }
        if (self.h >> 16).is_multiple_of(3) && whole {
            // A chipped corner.
            self.fill_within(r, laid, (w - 2, w), (0, 1), laid.seam);
        }
    }

    /// A few specks, one art pixel each, lighter or darker than the stone.
    fn specks(&self, r: &mut Raster, laid: Laid, (inner, w, d): (i32, i32, i32)) {
        for k in 0..3 {
            let h = hash(self.h as i32, k);
            let (x, y) = (
                inner + 1 + (h % (w - inner - 2) as u32) as i32,
                1 + ((h >> 8) % (d - 4) as u32) as i32,
            );
            let colour = match (h >> 16) % 2 {
                0 => blend(self.tone, WHITE, 1),
                _ => blend(self.tone, laid.seam, 3),
            };
            self.fill_within(r, laid, (x, x + 1), (y, y + 1), colour);
        }
    }

    /// A crack running down and across the stone, a pixel wide, in `colour`.
    fn crack(&self, r: &mut Raster, laid: Laid, (inner, w, d): (i32, i32, i32), colour: Rgb) {
        let start = inner + 4 + ((self.h >> 18) % (w - inner - 12) as u32) as i32;
        let (mut x, lean) = (
            start,
            if (self.h >> 24).is_multiple_of(2) {
                1
            } else {
                -1
            },
        );
        for y in 2..d - 3 {
            self.fill_within(r, laid, (x, x + 1), (y, y + 1), colour);
            if y % 2 == 1 {
                x += lean;
                self.fill_within(r, laid, (x, x + 1), (y, y + 1), colour);
            }
        }
    }
}
