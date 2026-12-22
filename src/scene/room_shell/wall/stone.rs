//! A wall of rough stone blocks in courses, on a plinth of larger stones.

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, Rgb, blend, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine, hash};

/// A course's height and the widths a block takes, in art pixels.
const COURSE: i32 = 6;
const WIDTHS: [i32; 4] = [12, 16, 20, 24];

/// The most art pixels a course's first block starts before the wall's edge.
const STAGGER: i32 = 16;

/// The plinth's height, in art pixels, and the width of its stones.
const PLINTH: i32 = 3;
const PLINTH_STONE: i32 = 32;

const WHITE: Rgb = (255, 255, 255);

/// Draws the wall `w` tiles wide, from the floor to its top: blocks in courses
/// six art pixels high, each course starting a different distance in and each
/// block one of four widths and one of five tones.
///
/// A block has mortar along its bottom and left edges, a lit top edge, and
/// some have a chipped corner or a few specks. The top course is cut short by
/// the wall's top, so it reads as a coping. The wall's top edge is lit.
pub fn body(r: &mut Raster, w: f32) {
    let p = r.palette;
    let (stone, mortar) = (p.wall, p.shell.wall_alt);
    let fine = fine(r);
    let tones = [
        stone,
        blend(stone, mortar, 3),
        blend(stone, WHITE, 1),
        blend(stone, light(stone), 5),
        blend(stone, mortar, 1),
    ];
    let across = (w / PX_X).ceil() as i32;
    let top = WALL_Z / PX_Z;
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), mortar);
    for course in 0.. {
        let z0 = course * COURSE;
        if z0 as f32 >= top {
            break;
        }
        let z1 = ((course + 1) * COURSE) as f32;
        let z1 = z1.min(top);
        let mut x = -((hash(course, -1) % STAGGER as u32) as i32);
        for n in 0.. {
            if x >= across {
                break;
            }
            let h = hash(course, n);
            let width = WIDTHS[(h >> 3) as usize % WIDTHS.len()];
            let tone = tones[(h >> 9) as usize % tones.len()];
            let block = Block {
                h,
                xs: (x, x + width),
                zs: (z0 as f32, z1),
                tone,
            };
            match fine {
                true => block.draw(r, w),
                false => block.fill(r, w, tone),
            }
            x += width;
        }
    }
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(stone));
}

/// Draws the plinth along the wall's foot: larger, darker stones with a lit
/// top edge.
pub fn base(r: &mut Raster, w: f32) {
    let p = r.palette;
    let (stone, mortar) = (dark(p.wall), p.shell.wall_alt);
    let across = (w / PX_X).ceil() as i32;
    let height = PLINTH as f32 * PX_Z;
    r.on_front(0.0, (0.0, w), (0.0, height), mortar);
    let mut x = 0;
    for n in 0.. {
        if x >= across {
            break;
        }
        let right = (x + PLINTH_STONE).min(across);
        let xs = (x as f32 * PX_X, (right as f32 * PX_X).min(w));
        let inner = ((x + 1) as f32 * PX_X, xs.1);
        let tone = match hash(n, -3) % 3 {
            0 => stone,
            1 => blend(stone, mortar, 3),
            _ => blend(stone, WHITE, 1),
        };
        r.on_front(0.0, inner, (0.0, height - PX_Z), tone);
        r.on_front(
            0.0,
            inner,
            (height - 2.0 * PX_Z, height - PX_Z),
            light(tone),
        );
        x += PLINTH_STONE;
    }
    r.on_front(
        0.0,
        (0.0, w),
        (height - PX_Z, height),
        blend(mortar, WHITE, 1),
    );
}

/// One block of a course, its edges in art pixels from the wall's left end and
/// the floor, and a hash that picks its details.
struct Block {
    h: u32,
    xs: (i32, i32),
    zs: (f32, f32),
    tone: Rgb,
}

impl Block {
    /// Fills `xs` by `zs`, in art pixels from the block's own corner, with
    /// `colour`. Nothing is drawn outside the wall.
    fn fill_within(
        &self,
        r: &mut Raster,
        w: f32,
        (x0, x1): (i32, i32),
        (z0, z1): (f32, f32),
        colour: Rgb,
    ) {
        let left = (self.xs.0 + x0).max(0) as f32 * PX_X;
        let right = ((self.xs.0 + x1) as f32 * PX_X).min(w);
        let zs = ((self.zs.0 + z0) * PX_Z, (self.zs.0 + z1) * PX_Z);
        if left < right && zs.0 < zs.1 {
            r.on_front(0.0, (left, right), zs, colour);
        }
    }

    fn fill(&self, r: &mut Raster, w: f32, colour: Rgb) {
        let height = self.zs.1 - self.zs.0;
        self.fill_within(r, w, (0, self.xs.1 - self.xs.0), (0.0, height), colour);
    }

    /// Draws the block in full detail.
    fn draw(&self, r: &mut Raster, w: f32) {
        let width = self.xs.1 - self.xs.0;
        let height = self.zs.1 - self.zs.0;
        let inner = if self.xs.0 >= 0 { 1 } else { 0 };
        let tone = self.tone;
        self.fill_within(r, w, (inner, width), (1.0, height), tone);
        if height >= COURSE as f32 {
            self.fill_within(r, w, (inner, width), (height - 1.0, height), light(tone));
        }
        let shade = blend(tone, dark(tone), 5);
        self.fill_within(r, w, (inner, width), (1.0, 2.0), shade);
        self.specks(r, w, (inner, width, height));
        if (self.h >> 14).is_multiple_of(3) && height >= COURSE as f32 {
            // A chipped corner.
            let chip = blend(tone, dark(tone), 8);
            self.fill_within(r, w, (width - 2, width), (height - 1.0, height), chip);
        }
    }

    /// A few specks, one art pixel each, lighter or darker than the block.
    fn specks(&self, r: &mut Raster, w: f32, (inner, width, height): (i32, i32, f32)) {
        if height < COURSE as f32 {
            return;
        }
        for k in 0..2 {
            let h = hash(self.h as i32, k);
            let x = inner + 1 + (h % (width - inner - 2) as u32) as i32;
            let z = 2.0 + ((h >> 8) % 3) as f32;
            let colour = match (h >> 16) % 2 {
                0 => light(self.tone),
                _ => dark(self.tone),
            };
            self.fill_within(r, w, (x, x + 1), (z, z + 1.0), colour);
        }
    }
}
