//! A water cooler and coffee machine.

use crate::scene::raster::{DARK, GLASS, METAL, PAPER, Raster, Rgb, WOOD, light};

const WATER: Rgb = (150, 205, 240);

/// A water cooler with its back-left corner at `(x, y)`.
pub fn cooler(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.5), (y, y + 0.5), (0.0, 0.85), PAPER);
    r.on_front(y + 0.5, (x + 0.08, x + 0.42), (0.1, 0.5), light(METAL));
    for (tx, tap) in [(x + 0.13, (90, 140, 230)), (x + 0.3, (220, 70, 60))] {
        r.on_front(y + 0.5, (tx, tx + 0.07), (0.62, 0.72), tap);
    }
    r.cuboid((x + 0.1, x + 0.4), (y + 0.1, y + 0.4), (0.85, 1.35), WATER);
    let cap = (110, 170, 220);
    r.cuboid(
        (x + 0.18, x + 0.32),
        (y + 0.18, y + 0.32),
        (1.35, 1.42),
        cap,
    );
    r.on_front(y + 0.4, (x + 0.14, x + 0.2), (0.95, 1.28), light(GLASS));
}

/// A coffee machine on a counter, with its back-left corner at `(x, y)`.
pub fn coffee(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.0, 0.8), WOOD);
    r.cuboid((x + 0.1, x + 0.6), (y + 0.05, y + 0.45), (0.8, 1.45), DARK);
    r.on_front(y + 0.45, (x + 0.18, x + 0.52), (1.2, 1.35), (90, 200, 230));
    r.on_front(y + 0.45, (x + 0.26, x + 0.44), (0.86, 1.0), PAPER);
    let lid = (210, 70, 60);
    r.cuboid(
        (x + 0.08, x + 0.62),
        (y + 0.03, y + 0.47),
        (1.45, 1.52),
        lid,
    );
}
