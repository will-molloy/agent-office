//! Filing cabinets.

use crate::scene::desk::DESK_TOP;
use crate::scene::props::Against;
use crate::scene::raster::{DARK, METAL, Raster, Rgb, light};

const FOLDER: Rgb = (214, 170, 96);

/// Two filing cabinets at desk height, with folders on top to read.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    for i in 0..2 {
        let cx = x + i as f32 * 0.68;
        r.cuboid((cx, cx + 0.62), (y, y + 0.55), (0.0, DESK_TOP), METAL);
        for drawer in 0..2 {
            let z = 0.06 + drawer as f32 * 0.36;
            r.on_front(y + 0.55, (cx + 0.06, cx + 0.56), (z, z + 0.3), light(METAL));
            r.on_front(y + 0.55, (cx + 0.24, cx + 0.38), (z + 0.2, z + 0.24), DARK);
        }
        let folder = (DESK_TOP, DESK_TOP + 0.06);
        r.cuboid((cx + 0.1, cx + 0.42), (y + 0.08, y + 0.3), folder, FOLDER);
    }
}

pub fn side(r: &mut Raster, w: Against) {
    for i in 0..2 {
        let cy = w.foot.y0 + i as f32 * 0.68;
        w.block(r, (0.0, 0.55), (cy, cy + 0.62), (0.0, DESK_TOP), METAL);
        let (e0, e1) = w.out(0.06, 0.49);
        r.on_front(cy + 0.62, (e0, e1), (0.06, DESK_TOP - 0.06), light(METAL));
        for drawer in 0..2 {
            let z = 0.06 + drawer as f32 * 0.36;
            w.block(
                r,
                (0.55, 0.6),
                (cy + 0.24, cy + 0.38),
                (z + 0.2, z + 0.24),
                DARK,
            );
        }
        let folder = (DESK_TOP, DESK_TOP + 0.06);
        w.block(r, (0.08, 0.3), (cy + 0.1, cy + 0.42), folder, FOLDER);
    }
}
