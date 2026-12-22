//! The Idle room's drinks machines and seating, in bolted-down steel: a
//! drinking fountain, a coffee urn on a steel counter, benches and a table
//! with a chessboard.

use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::Side;
use crate::scene::raster::{Raster, Rgb, blend, dark, light};

const STEEL: Rgb = (150, 158, 170);
const BOLT: Rgb = (70, 74, 84);
const SQUARE_LIGHT: Rgb = (222, 214, 190);
const SQUARE_DARK: Rgb = (86, 66, 52);

/// A stainless steel drinking fountain with its back-left corner at `(x, y)`.
pub fn cooler(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.5), (y, y + 0.08), (0.95, 1.5), dark(STEEL));
    r.cuboid(
        (x + 0.12, x + 0.38),
        (y + 0.1, y + 0.36),
        (0.0, 0.88),
        STEEL,
    );
    r.on_front(y + 0.36, (x + 0.16, x + 0.34), (0.08, 0.7), light(STEEL));
    r.cuboid(
        (x + 0.04, x + 0.46),
        (y + 0.04, y + 0.46),
        (0.88, 0.98),
        light(STEEL),
    );
    r.flat((x + 0.1, x + 0.4), (y + 0.12, y + 0.38), 0.98, p.dark);
    r.flat(
        (x + 0.14, x + 0.36),
        (y + 0.16, y + 0.34),
        0.98,
        blend(p.dark, (90, 150, 200), 3),
    );
    r.cuboid((x + 0.2, x + 0.3), (y + 0.1, y + 0.2), (0.98, 1.12), STEEL);
    r.cuboid(
        (x + 0.2, x + 0.3),
        (y + 0.16, y + 0.28),
        (1.08, 1.12),
        STEEL,
    );
    r.on_front(y + 0.08, (x + 0.2, x + 0.3), (1.18, 1.3), p.dark);
    r.on_front(y + 0.08, (x + 0.22, x + 0.28), (1.2, 1.28), (90, 150, 220));
}

/// A coffee urn on a steel counter, with a stack of tin cups, with its back-left corner at `(x, y)`.
pub fn coffee(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.0, 0.74), STEEL);
    r.on_front(y + 0.55, (x + 0.06, x + 0.64), (0.08, 0.66), light(STEEL));
    r.on_front(y + 0.55, (x + 0.3, x + 0.4), (0.4, 0.46), BOLT);
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.74, 0.8), light(STEEL));
    r.cuboid(
        (x + 0.1, x + 0.5),
        (y + 0.06, y + 0.46),
        (0.8, 1.42),
        light(STEEL),
    );
    r.on_front(y + 0.46, (x + 0.14, x + 0.46), (0.9, 1.34), STEEL);
    r.on_front(y + 0.46, (x + 0.2, x + 0.26), (1.0, 1.28), p.glass);
    r.on_front(y + 0.46, (x + 0.2, x + 0.26), (1.0, 1.12), p.coffee);
    r.cuboid(
        (x + 0.06, x + 0.54),
        (y + 0.02, y + 0.5),
        (1.42, 1.5),
        dark(STEEL),
    );
    r.cuboid(
        (x + 0.26, x + 0.34),
        (y + 0.4, y + 0.52),
        (0.88, 0.96),
        p.dark,
    );
    for cup in 0..3 {
        let z = 0.8 + 0.07 * cup as f32;
        r.cuboid(
            (x + 0.56, x + 0.66),
            (y + 0.2, y + 0.3),
            (z, z + 0.06),
            blend(STEEL, (255, 255, 255), 3),
        );
    }
}

/// A two-seat steel bench with its back-left corner at `(x, y)`, its backrest on `side`.
pub fn couch(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.14), (x + 0.14, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.14, x + COUCH_D), (x, x + COUCH_D - 0.14)),
    };
    let post = |r: &mut Raster, y0: f32| {
        r.cuboid(back, (y0, y0 + 0.1), (0.0, 0.95), dark(STEEL));
    };
    post(r, y);
    post(r, y + COUCH_L - 0.1);
    for z in [0.56, 0.72, 0.88] {
        r.cuboid(back, (y + 0.1, y + COUCH_L - 0.1), (z, z + 0.1), STEEL);
    }
    for y0 in [y + 0.12, y + COUCH_L - 0.32] {
        let leg = (seat.0 + 0.1, seat.1 - 0.1);
        r.cuboid(leg, (y0, y0 + 0.2), (0.0, 0.42), dark(STEEL));
    }
    r.cuboid(seat, (y, y + COUCH_L), (0.38, 0.46), light(STEEL));
    let (b0, b1) = (seat.0 + 0.1, seat.1 - 0.1);
    for i in 0..6 {
        let by = y + 0.2 + i as f32 * 0.3;
        r.flat((b0, b0 + 0.05), (by, by + 0.05), 0.46, BOLT);
        r.flat((b1 - 0.05, b1), (by, by + 0.05), 0.46, BOLT);
    }
}

/// The end of a bench nearest the viewer, with its back-left corner at `(x, y)`.
pub fn arm(r: &mut Raster, (x, y): (f32, f32)) {
    let (y0, y1) = (y, y + 0.25);
    r.cuboid(
        (x + 0.1, x + COUCH_D - 0.1),
        (y0 + 0.02, y1 - 0.02),
        (0.0, 0.42),
        dark(STEEL),
    );
    r.cuboid((x, x + COUCH_D), (y0, y1), (0.38, 0.46), light(STEEL));
    r.cuboid((x, x + COUCH_D), (y0, y1), (0.46, 0.52), STEEL);
}

/// A steel table with a chessboard and a tin cup, with its back-left corner at `(x, y)`.
pub fn coffee_table(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid(
        (x + 0.06, x + 0.54),
        (y + 0.9, y + 1.0),
        (0.0, 0.62),
        dark(STEEL),
    );
    r.cuboid(
        (x + 0.06, x + 0.54),
        (y + 0.1, y + 0.2),
        (0.0, 0.62),
        dark(STEEL),
    );
    r.cuboid((x, x + 0.6), (y, y + 1.1), (0.62, 0.7), STEEL);
    let (bx, by, cell) = (x + 0.1, y + 0.12, 0.1);
    for row in 0..4 {
        for col in 0..4 {
            let c = if (row + col) % 2 == 0 {
                SQUARE_LIGHT
            } else {
                SQUARE_DARK
            };
            let (sx, sy) = (bx + col as f32 * cell, by + row as f32 * cell);
            r.flat((sx, sx + cell), (sy, sy + cell), 0.7, c);
        }
    }
    for (px, py, c) in [
        (0.15, 0.17, SQUARE_DARK),
        (0.35, 0.37, SQUARE_LIGHT),
        (0.25, 0.27, SQUARE_LIGHT),
    ] {
        let (sx, sy) = (x + px, y + py);
        r.cuboid((sx, sx + 0.04), (sy, sy + 0.04), (0.7, 0.82), c);
    }
    r.cuboid(
        (x + 0.28, x + 0.4),
        (y + 0.7, y + 0.82),
        (0.7, 0.82),
        blend(STEEL, p.paper, 4),
    );
    r.flat((x + 0.3, x + 0.38), (y + 0.72, y + 0.8), 0.82, p.coffee);
}
