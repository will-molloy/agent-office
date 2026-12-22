//! A lab bench.

use crate::scene::desk::DESK_TOP;
use crate::scene::props::{Against, SHARED_Z};
use crate::scene::raster::{DARK, FLASKS, METAL, PAPER, Raster, Rgb, WOOD, light};

const TUBES: [Rgb; 3] = [(240, 200, 60), (90, 210, 220), (230, 80, 70)];
const BOTTLES: [Rgb; 4] = [
    (150, 90, 200),
    (90, 170, 220),
    (230, 150, 60),
    (110, 190, 110),
];

/// A lab bench: cupboards under a dark top, a shelf of reagent bottles at its
/// back, and a microscope, flasks and a rack of test tubes on it.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 1.8), (y, y + 0.6), (0.0, DESK_TOP - 0.06), PAPER);
    for door in 0..3 {
        let dx = x + 0.08 + door as f32 * 0.58;
        r.on_front(y + 0.6, (dx, dx + 0.5), (0.1, 0.7), light(METAL));
        r.on_front(y + 0.6, (dx + 0.2, dx + 0.3), (0.6, 0.64), DARK);
    }
    r.cuboid(
        (x, x + 1.8),
        (y, y + 0.6),
        (DESK_TOP - 0.06, DESK_TOP),
        DARK,
    );
    let z = DESK_TOP;
    r.cuboid((x, x + 1.8), (y, y + 0.1), (z, SHARED_Z), light(METAL));
    r.cuboid((x, x + 1.8), (y, y + 0.22), (1.3, 1.34), METAL);
    for (i, bottle) in BOTTLES.into_iter().enumerate() {
        let bx = x + 0.2 + i as f32 * 0.4;
        r.cuboid((bx, bx + 0.14), (y + 0.04, y + 0.18), (1.34, 1.52), bottle);
    }
    r.cuboid(
        (x + 0.15, x + 0.45),
        (y + 0.15, y + 0.4),
        (z, z + 0.05),
        DARK,
    );
    r.cuboid(
        (x + 0.25, x + 0.35),
        (y + 0.15, y + 0.25),
        (z, z + 0.42),
        METAL,
    );
    r.cuboid(
        (x + 0.2, x + 0.4),
        (y + 0.2, y + 0.35),
        (z + 0.32, z + 0.4),
        DARK,
    );
    for (i, liquid) in FLASKS.into_iter().enumerate() {
        let fx = x + 0.7 + i as f32 * 0.25;
        r.cuboid((fx, fx + 0.16), (y + 0.2, y + 0.36), (z, z + 0.16), liquid);
        let neck = (y + 0.24, y + 0.32);
        r.cuboid((fx + 0.04, fx + 0.12), neck, (z + 0.16, z + 0.3), PAPER);
    }
    r.cuboid((x + 1.45, x + 1.7), (y + 0.2, y + 0.4), (z, z + 0.08), WOOD);
    for (i, liquid) in TUBES.into_iter().enumerate() {
        let tx = x + 1.48 + i as f32 * 0.07;
        r.cuboid(
            (tx, tx + 0.04),
            (y + 0.27, y + 0.31),
            (z + 0.08, z + 0.24),
            liquid,
        );
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.6), (y0, y1), (0.0, DESK_TOP - 0.06), PAPER);
    let (d0, d1) = w.out(0.1, 0.5);
    r.on_front(y1, (d0, d1), (0.1, 0.7), light(METAL));
    r.on_front(y1, (d0, d1), (0.38, 0.42), METAL);
    w.block(r, (0.0, 0.6), (y0, y1), (DESK_TOP - 0.06, DESK_TOP), DARK);
    let z = DESK_TOP;
    w.block(r, (0.0, 0.1), (y0, y1), (z, SHARED_Z), light(METAL));
    w.block(r, (0.0, 0.22), (y0, y1), (1.3, 1.34), METAL);
    for (i, bottle) in BOTTLES.into_iter().enumerate() {
        let by = y0 + 0.2 + i as f32 * 0.4;
        w.block(r, (0.04, 0.18), (by, by + 0.14), (1.34, 1.52), bottle);
    }
    w.block(r, (0.15, 0.4), (y0 + 0.15, y0 + 0.45), (z, z + 0.05), DARK);
    w.block(
        r,
        (0.15, 0.25),
        (y0 + 0.25, y0 + 0.35),
        (z, z + 0.42),
        METAL,
    );
    w.block(
        r,
        (0.2, 0.35),
        (y0 + 0.2, y0 + 0.4),
        (z + 0.32, z + 0.4),
        DARK,
    );
    for (i, liquid) in FLASKS.into_iter().enumerate() {
        let fy = y0 + 0.7 + i as f32 * 0.25;
        w.block(r, (0.2, 0.36), (fy, fy + 0.16), (z, z + 0.16), liquid);
        let neck = (fy + 0.04, fy + 0.12);
        w.block(r, (0.24, 0.32), neck, (z + 0.16, z + 0.3), PAPER);
    }
    w.block(r, (0.2, 0.4), (y1 - 0.35, y1 - 0.1), (z, z + 0.08), WOOD);
    for (i, liquid) in TUBES.into_iter().enumerate() {
        let ty = y1 - 0.32 + i as f32 * 0.07;
        w.block(
            r,
            (0.27, 0.31),
            (ty, ty + 0.04),
            (z + 0.08, z + 0.24),
            liquid,
        );
    }
}
