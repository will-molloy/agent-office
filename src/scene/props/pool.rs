//! A pool table and its balls.

use crate::scene::desk::DESK_TOP;
use crate::scene::layout::Tiles;
use crate::scene::raster::{Raster, Rgb, WOOD, dark};

/// How far across and up from a pool table's front player its balls reach, in tiles.
pub const RACK_HALF: f32 = 1.45;
pub const RACK_UP: f32 = 2.35;

/// Where the front player stands, in from the pool table's right end and
/// out from its front, in tiles.
pub const POOL_FRONT: (f32, f32) = (0.7, 0.35);

/// The balls as a game leaves them before its first shot, about the front
/// player's feet: three object balls, then the cue ball.
const POOL_BALLS: [((f32, f32), Rgb); 4] = [
    ((-0.42, -0.95), (230, 70, 60)),
    ((-0.52, -1.05), (240, 200, 60)),
    ((-0.55, -0.86), (70, 110, 220)),
    ((-0.06, -0.92), (240, 240, 240)),
];

const FELT: Rgb = (50, 150, 90);

/// The table side on, standing on `foot`.
pub fn table(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    let base = (0.0, DESK_TOP - 0.17);
    r.cuboid((x0 + 0.2, x1 - 0.2), (y1 - 0.3, y1 - 0.2), base, WOOD);
    r.cuboid((x0, x1), (y0, y1), (DESK_TOP - 0.17, DESK_TOP), dark(WOOD));
    r.flat(
        (x0 + 0.12, x1 - 0.12),
        (y0 + 0.12, y1 - 0.12),
        DESK_TOP,
        FELT,
    );
}

/// A pool table's balls at rest, about its front player's feet at the origin.
pub fn balls(r: &mut Raster) {
    for ((x, y), colour) in POOL_BALLS {
        let zs = (DESK_TOP, DESK_TOP + 0.08);
        r.cuboid((x - 0.05, x + 0.05), (y - 0.05, y + 0.05), zs, colour);
    }
}
