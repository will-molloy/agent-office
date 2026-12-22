//! A wall of rough stone blocks in courses.

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, blend, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine, hash};

/// A course's height, in tiles, and the widths a block takes.
const COURSE: f32 = 0.5;
const WIDTHS: [f32; 3] = [0.75, 1.0, 1.25];

/// Blocks in courses half a tile high, each course shifted from the one
/// below, every block a little different in tone. A block has mortar along
/// its bottom and left edges and a lit top edge.
pub fn draw(r: &mut Raster, w: f32) {
    let p = r.palette;
    let (stone, mortar) = (p.wall, p.shell.wall_alt);
    let fine = fine(r);
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), mortar);
    for course in 0..(WALL_Z / COURSE).ceil() as i32 {
        let (z0, z1) = (
            course as f32 * COURSE,
            ((course + 1) as f32 * COURSE).min(WALL_Z),
        );
        let mut x = -0.5 * (course % 2) as f32;
        for block in 0.. {
            if x >= w {
                break;
            }
            let h = hash(course, block);
            let width = WIDTHS[(h % 3) as usize];
            let tone = match (h >> 4) % 4 {
                0 => stone,
                1 => blend(stone, mortar, 3),
                2 => blend(stone, (255, 255, 255), 1),
                _ => blend(stone, light(stone), 5),
            };
            let (left, right) = (x.max(0.0), (x + width).min(w));
            if fine {
                let inner = (if x < 0.0 { left } else { left + PX_X }, right);
                r.on_front(0.0, inner, (z0 + PX_Z, z1), tone);
                r.on_front(0.0, inner, (z1 - PX_Z, z1), light(tone));
            } else {
                r.on_front(0.0, (left, right), (z0, z1), tone);
            }
            x += width;
        }
    }
}
