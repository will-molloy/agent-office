//! The sparring ring: a patch of sand with a low plank edge, a rope between
//! four posts and a pennant on each back post. It lies flat enough that
//! fighters stand on it.

use crate::scene::layout::Tiles;
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, SAND};

/// The ring's width across and depth down, in tiles.
pub const SIZE: (f32, f32) = (2.4, 1.5);

const ROPE: Rgb = (206, 168, 98);
const ROPE_Z: (f32, f32) = (0.36, 0.4);
const POST_TOP: f32 = 0.52;

/// Which of three shades the sand square `(i, j)` has, scattered but fixed.
fn grain(i: i32, j: i32) -> u32 {
    match (i * 7 + j * 13 + i * j * 3).rem_euclid(11) {
        0..=2 => 0,
        3..=7 => 1,
        _ => 2,
    }
}

pub fn draw(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    let wood = r.palette.wood;
    let tile = 0.2;
    let (nx, ny) = (
        ((x1 - x0) / tile).round() as i32,
        ((y1 - y0) / tile).round() as i32,
    );
    for j in 0..ny {
        for i in 0..nx {
            let colour = match grain(i, j) {
                0 => (184, 158, 108),
                1 => (190, 164, 112),
                _ => (196, 170, 118),
            };
            let (x, y) = (x0 + i as f32 * tile, y0 + j as f32 * tile);
            let (w, d) = (tile.min(x1 - x), tile.min(y1 - y));
            r.flat((x, x + w), (y, y + d), 0.0, colour);
        }
    }

    // Scuff marks where the fighters have dragged their feet.
    for (sx, sy, len) in [(0.22, 0.4, 0.3), (0.5, 0.62, 0.22), (0.68, 0.3, 0.26)] {
        let (x, y) = (x0 + (x1 - x0) * sx, y0 + (y1 - y0) * sy);
        r.flat((x, x + len), (y, y + 0.03), 0.0, dark(dark(SAND)));
    }

    // A few tufts of straw and pebbles in the sand.
    for (tx, ty, c) in [
        (0.3, 0.25, (150, 128, 84)),
        (0.62, 0.7, (150, 128, 84)),
        (0.8, 0.3, (120, 118, 112)),
    ] {
        let (x, y) = (x0 + (x1 - x0) * tx, y0 + (y1 - y0) * ty);
        r.cuboid((x, x + 0.06), (y, y + 0.04), (0.0, 0.03), c);
    }

    // The plank edge.
    let edge = 0.07;
    r.cuboid((x0, x1), (y0, y0 + edge), (0.0, 0.06), dark(wood));
    r.cuboid((x0, x0 + edge), (y0, y1), (0.0, 0.06), wood);
    r.cuboid((x1 - edge, x1), (y0, y1), (0.0, 0.06), wood);
    r.cuboid((x0, x1), (y1 - edge, y1), (0.0, 0.06), wood);

    // The rope runs behind the fighters at the back, between the posts at
    // the ends and in front of them at the front.
    let post = 0.1;
    r.cuboid(
        (x0 + post, x1 - post),
        (y0 + 0.03, y0 + 0.06),
        ROPE_Z,
        dark(ROPE),
    );
    r.cuboid((x0 + 0.03, x0 + 0.06), (y0 + post, y1 - post), ROPE_Z, ROPE);
    r.cuboid((x1 - 0.06, x1 - 0.03), (y0 + post, y1 - post), ROPE_Z, ROPE);
    for (px, py, tall) in [
        (x0, y0, true),
        (x1 - post, y0, true),
        (x0, y1 - post, false),
        (x1 - post, y1 - post, false),
    ] {
        let top = if tall { 0.92 } else { POST_TOP };
        r.cuboid((px, px + post), (py, py + post), (0.0, top), wood);
        r.cuboid(
            (px - 0.01, px + post + 0.01),
            (py - 0.01, py + post + 0.01),
            (top, top + 0.04),
            GOLD,
        );
        if tall {
            let flag = if px == x0 {
                (px + post, px + post + 0.2)
            } else {
                (px - 0.2, px)
            };
            r.on_front(py + post * 0.5, flag, (top - 0.14, top - 0.02), CLOTH);
            r.on_front(py + post * 0.5, flag, (top - 0.14, top - 0.12), dark(CLOTH));
        }
    }
    r.cuboid((x0 + post, x1 - post), (y1 - 0.06, y1 - 0.03), ROPE_Z, ROPE);
    r.on_front(
        y1 - 0.03,
        (x0 + post, x1 - post),
        (ROPE_Z.0, ROPE_Z.0 + 0.01),
        dark(ROPE),
    );
}
