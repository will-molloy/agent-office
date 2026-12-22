//! A table tennis table.

use crate::scene::desk::DESK_TOP;
use crate::scene::layout::Tiles;
use crate::scene::raster::{METAL, PAPER, Raster, light};

/// The table side on, standing on `foot`.
pub fn table(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    let centre = (x0 + x1) / 2.0;
    for lx in [x0 + 0.2, x1 - 0.28] {
        let leg = (0.0, DESK_TOP - 0.08);
        r.cuboid((lx, lx + 0.08), (y1 - 0.15, y1 - 0.07), leg, METAL);
    }
    r.cuboid(
        (x0, x1),
        (y0, y1),
        (DESK_TOP - 0.08, DESK_TOP),
        (40, 120, 80),
    );
    let middle = (y0 + y1) / 2.0;
    r.flat((x0, x1), (middle - 0.03, middle + 0.03), DESK_TOP, PAPER);
    let net = ((centre - 0.05, centre + 0.05), (y0 - 0.05, y1 + 0.05));
    r.cuboid(net.0, net.1, (DESK_TOP, DESK_TOP + 0.16), light(METAL));
}
