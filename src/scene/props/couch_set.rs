//! A couch set.

use crate::scene::desk::DESK_TOP;
use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::Side;
use crate::scene::raster::{PAPER, Raster, Rgb, WOOD, dark, light};

const COUCH: Rgb = (70, 150, 170);

/// A two-seat couch with its back-left corner at `(x, y)`, its back on `side`
/// of its couch set, away from where its sitters face.
pub fn couch(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.3), (x + 0.3, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.3, x + COUCH_D), (x, x + COUCH_D - 0.3)),
    };
    r.cuboid(back, (y, y + COUCH_L), (0.0, 0.95), COUCH);
    r.cuboid(seat, (y, y + 0.25), (0.0, 0.62), COUCH);
    r.cuboid(
        seat,
        (y + 0.25, y + COUCH_L - 0.25),
        (0.0, 0.42),
        light(COUCH),
    );
}

/// A couch's arm nearest the viewer, with its back-left corner at `(x, y)`.
pub fn arm(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + COUCH_D), (y, y + 0.25), (0.0, 0.62), COUCH);
}

/// A coffee table with a paper cup on it, its back-left corner at `(x, y)`.
pub fn coffee_table(r: &mut Raster, (x, y): (f32, f32)) {
    for (lx, ly) in [(x + 0.05, y + 0.95), (x + 0.47, y + 0.95)] {
        r.cuboid(
            (lx, lx + 0.08),
            (ly, ly + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(WOOD),
        );
    }
    r.cuboid(
        (x, x + 0.6),
        (y, y + 1.1),
        (DESK_TOP - 0.08, DESK_TOP),
        WOOD,
    );
    let cup = (DESK_TOP, DESK_TOP + 0.12);
    r.cuboid((x + 0.2, x + 0.32), (y + 0.25, y + 0.37), cup, PAPER);
}
