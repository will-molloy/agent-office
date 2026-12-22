//! A vending machine.

use crate::scene::props::{Against, SHARED_Z};
use crate::scene::raster::{DARK, METAL, ON, PAPER, Raster, Rgb, dark, light};

const VENDING_GLASS: Rgb = (36, 44, 64);
const VENDING: Rgb = (60, 100, 180);

/// A vending machine: snacks on shelves behind its glass, a keypad at its
/// right, and the tray along the bottom.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.6;
    r.cuboid((x, x + 0.9), (y, face), (0.0, SHARED_Z), VENDING);
    r.on_front(face, (x + 0.06, x + 0.64), (0.45, 1.52), VENDING_GLASS);
    let snacks = [
        (240, 190, 60),
        (230, 80, 70),
        (120, 210, 110),
        (250, 140, 60),
        (150, 110, 220),
    ];
    for row in 0..4 {
        let z = 0.52 + row as f32 * 0.25;
        r.on_front(face, (x + 0.08, x + 0.62), (z - 0.03, z), METAL);
        for col in 0..3 {
            let sx = x + 0.11 + col as f32 * 0.17;
            let colour = snacks[(row * 3 + col) % snacks.len()];
            r.on_front(face, (sx, sx + 0.12), (z, z + 0.15), colour);
        }
    }
    r.on_front(face, (x + 0.08, x + 0.2), (0.6, 1.5), light(VENDING_GLASS));
    r.on_front(face, (x + 0.68, x + 0.84), (0.95, 1.3), dark(VENDING));
    r.on_front(face, (x + 0.7, x + 0.82), (1.22, 1.28), ON);
    for row in 0..3 {
        for col in 0..2 {
            let (bx, bz) = (x + 0.71 + col as f32 * 0.06, 1.0 + row as f32 * 0.07);
            r.on_front(face, (bx, bx + 0.04), (bz, bz + 0.04), light(METAL));
        }
    }
    r.on_front(face, (x + 0.08, x + 0.82), (0.1, 0.32), DARK);
    r.on_front(face, (x + 0.1, x + 0.8), (0.27, 0.32), dark(VENDING));
}

pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.6), (y0, y1), (0.0, SHARED_Z), VENDING);
    let (e0, e1) = w.out(0.06, 0.54);
    r.on_front(y1, (e0, e1), (0.1, 1.5), light(VENDING));
    r.on_front(y1, (e0, e1), (1.2, 1.36), (230, 80, 70));
    r.on_front(y1, (e0, e1), (1.26, 1.3), PAPER);
    let glass = (y0 + 0.06, y0 + 0.64);
    w.block(r, (0.6, 0.62), glass, (0.45, 1.52), VENDING_GLASS);
    let keypad = (y0 + 0.68, y0 + 0.84);
    w.block(r, (0.6, 0.65), keypad, (0.95, 1.3), dark(VENDING));
    w.block(r, (0.65, 0.66), (y0 + 0.7, y0 + 0.82), (1.22, 1.28), ON);
    w.block(r, (0.6, 0.67), (y0 + 0.08, y0 + 0.82), (0.1, 0.32), DARK);
}
