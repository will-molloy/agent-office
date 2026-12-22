//! A server rack.

use crate::scene::props::{Against, SHARED_Z};
use crate::scene::raster::{DARK, ON, Raster, Rgb};

const AMBER: Rgb = (250, 180, 60);
const UNIT: Rgb = (70, 74, 90);

/// A rack unit's status light: every third amber.
fn led(unit: usize) -> Rgb {
    if unit.is_multiple_of(3) { AMBER } else { ON }
}

/// A server rack of six units, each with a status light.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.8), (y, y + 0.7), (0.0, SHARED_Z), DARK);
    for unit in 0..6 {
        let z = 0.2 + unit as f32 * 0.22;
        r.on_front(y + 0.7, (x + 0.08, x + 0.72), (z, z + 0.14), UNIT);
        r.on_front(
            y + 0.7,
            (x + 0.56, x + 0.64),
            (z + 0.03, z + 0.1),
            led(unit),
        );
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.7), (y0, y1), (0.0, SHARED_Z), DARK);
    let (v0, v1) = w.out(0.1, 0.6);
    for unit in 0..6 {
        let z = 0.25 + unit as f32 * 0.22;
        r.on_front(y1, (v0, v1), (z, z + 0.05), UNIT);
    }
    let (t0, t1) = w.out(0.15, 0.55);
    r.flat((t0, t1), (y0 + 0.1, y1 - 0.1), SHARED_Z, UNIT);
    for unit in 0..6 {
        let z = 0.2 + unit as f32 * 0.22;
        w.block(
            r,
            (0.7, 0.75),
            (y1 - 0.2, y1 - 0.14),
            (z, z + 0.08),
            led(unit),
        );
    }
}
