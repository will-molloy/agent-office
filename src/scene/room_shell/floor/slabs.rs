//! A poured concrete floor cut into large slabs by joints.

use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::floor::Laid;
use crate::scene::room_shell::grain::{PX_X, PX_Y, fine, hash};

/// A slab's width and depth, in art pixels: two tiles square.
const ACROSS: i32 = 32;
const DOWN: i32 = 24;

/// How many specks of grit a slab has.
const SPECKS: i32 = 14;

const WHITE: Rgb = (255, 255, 255);

/// Slabs two tiles square, each a touch different in tone.
///
/// A slab has a joint along its bottom and left edges, a shaded edge above
/// the joint, a lit top edge, specks of grit, and some have a stain or a
/// hairline crack. The slabs lie on the tile grid the furniture stands on.
pub fn draw(r: &mut Raster, laid: Laid) {
    let fine = fine(r);
    let tones = [
        laid.alt,
        laid.base,
        blend(laid.base, laid.alt, 5),
        blend(laid.base, laid.seam, 1),
    ];
    let (across, down) = (
        (laid.bounds.w / PX_X).ceil() as i32,
        (laid.bounds.d / PX_Y).ceil() as i32,
    );
    for sy in 0..(down + DOWN - 1) / DOWN {
        for sx in 0..(across + ACROSS - 1) / ACROSS {
            let h = hash(sx, sy);
            let slab = Slab {
                h,
                at: (sx * ACROSS, sy * DOWN),
                tone: tones[(h >> 5) as usize % tones.len()],
            };
            match fine {
                true => slab.draw(r, laid),
                false => slab.fill(r, laid, (0, ACROSS), (0, DOWN), slab.tone),
            }
        }
    }
}

/// One slab, its top-left corner in art pixels from the floor's corner, and a
/// hash that picks its details.
struct Slab {
    h: u32,
    at: (i32, i32),
    tone: Rgb,
}

impl Slab {
    /// Fills `xs` by `ys`, in art pixels from the slab's corner, with `colour`.
    fn fill(&self, r: &mut Raster, laid: Laid, xs: (i32, i32), ys: (i32, i32), colour: Rgb) {
        let x = |n: i32| (self.at.0 + n) as f32 * PX_X;
        let y = |n: i32| (self.at.1 + n) as f32 * PX_Y;
        laid.bounds
            .fill(r, (x(xs.0), x(xs.1)), (y(ys.0), y(ys.1)), colour);
    }

    fn draw(&self, r: &mut Raster, laid: Laid) {
        let tone = self.tone;
        self.fill(r, laid, (0, ACROSS), (0, DOWN), laid.seam);
        self.fill(r, laid, (1, ACROSS), (0, DOWN - 1), tone);
        self.fill(
            r,
            laid,
            (1, ACROSS),
            (DOWN - 2, DOWN - 1),
            blend(tone, laid.seam, 2),
        );
        self.fill(r, laid, (1, ACROSS), (0, 1), blend(tone, WHITE, 1));
        self.stain(r, laid);
        self.specks(r, laid);
        if (self.h >> 12).is_multiple_of(8) {
            self.crack(r, laid);
        }
    }

    /// A darker, ragged patch on some slabs.
    fn stain(&self, r: &mut Raster, laid: Laid) {
        if !(self.h >> 20).is_multiple_of(3) {
            return;
        }
        let (x, y) = (3 + (self.h >> 3) as i32 % 20, 3 + (self.h >> 9) as i32 % 14);
        let colour = blend(self.tone, laid.seam, 2);
        self.fill(r, laid, (x + 1, x + 6), (y, y + 1), colour);
        self.fill(r, laid, (x, x + 7), (y + 1, y + 3), colour);
        self.fill(r, laid, (x + 2, x + 5), (y + 3, y + 4), colour);
    }

    /// Grit, one art pixel each, lighter or darker than the slab.
    fn specks(&self, r: &mut Raster, laid: Laid) {
        for k in 0..SPECKS {
            let h = hash(self.h as i32, k);
            let (x, y) = (2 + (h % 29) as i32, 1 + ((h >> 8) % 20) as i32);
            let colour = match (h >> 16) % 3 {
                0 => laid.seam,
                1 => blend(self.tone, WHITE, 1),
                _ => blend(self.tone, laid.seam, 3),
            };
            self.fill(r, laid, (x, x + 1), (y, y + 1), colour);
        }
    }

    /// A hairline crack of art pixels, running down and across the slab.
    fn crack(&self, r: &mut Raster, laid: Laid) {
        let colour = blend(self.tone, laid.seam, 5);
        let (mut x, lean) = (
            6 + (self.h >> 14) as i32 % 18,
            1 - 2 * ((self.h >> 26) & 1) as i32,
        );
        for y in 3..DOWN - 4 {
            self.fill(r, laid, (x, x + 1), (y, y + 1), colour);
            if y % 3 == 0 {
                x += lean;
                self.fill(r, laid, (x, x + 1), (y, y + 1), colour);
            }
        }
    }
}
