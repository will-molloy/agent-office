//! The Idle room's own drinks machines and seats: a stoneware water filter,
//! a brass espresso machine, velvet armchairs and a tea table.
//!
//! Each stands where the classic one does, with its taps, spout and seats
//! at the same heights, so agents use it the same way.

use super::decor::{BRASS, CREAM, GILT, INK, MAHOGANY, OAK, PORCELAIN, disc_front};
use crate::scene::desk::DESK_TOP;
use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::{Furnishings, Side};
use crate::scene::raster::{Raster, Rgb, dark, light};

const VELVET: Rgb = (146, 42, 46);
const VELVET_LIT: Rgb = (186, 66, 62);
const BUTTON: Rgb = (82, 24, 30);
const GLAZE: Rgb = (238, 230, 208);
const BLUE: Rgb = (60, 98, 168);
const COPPER: Rgb = (190, 112, 66);

pub const FURNISHINGS: Furnishings = Furnishings {
    cooler: water_filter,
    coffee: espresso,
    couch: armchair,
    arm: armchair_arm,
    coffee_table: tea_table,
};

/// A stoneware water filter on a wooden stand, with a brass tap over a drip tray.
fn water_filter(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.5;
    for (lx, ly) in [
        (x + 0.03, y + 0.05),
        (x + 0.43, y + 0.05),
        (x + 0.03, face - 0.1),
        (x + 0.43, face - 0.1),
    ] {
        r.cuboid((lx, lx + 0.04), (ly, ly + 0.05), (0.0, 0.3), MAHOGANY);
    }
    r.cuboid((x, x + 0.5), (y + 0.02, face), (0.3, 0.34), light(MAHOGANY));
    r.cuboid(
        (x + 0.1, x + 0.4),
        (y + 0.2, face - 0.02),
        (0.34, 0.36),
        dark(BRASS),
    );
    r.cuboid(
        (x + 0.04, x + 0.46),
        (y + 0.06, face - 0.06),
        (0.5, 1.08),
        GLAZE,
    );
    r.on_front(face - 0.06, (x + 0.04, x + 0.46), (0.5, 0.56), dark(GLAZE));
    r.on_front(face - 0.06, (x + 0.04, x + 0.46), (0.86, 0.92), BLUE);
    r.on_front(face - 0.06, (x + 0.04, x + 0.46), (0.98, 1.02), BLUE);
    for k in 0..5 {
        let fx = x + 0.1 + k as f32 * 0.075;
        r.on_front(face - 0.06, (fx, fx + 0.04), (0.93, 0.97), BLUE);
    }
    r.cuboid(
        (x + 0.1, x + 0.4),
        (y + 0.1, face - 0.1),
        (1.08, 1.16),
        GLAZE,
    );
    r.cuboid(
        (x + 0.2, x + 0.3),
        (y + 0.2, face - 0.2),
        (1.16, 1.22),
        BRASS,
    );
    r.cuboid(
        (x + 0.15, x + 0.19),
        (face - 0.06, face + 0.0),
        (0.66, 0.74),
        BRASS,
    );
    r.cuboid(
        (x + 0.145, x + 0.195),
        (face - 0.01, face + 0.04),
        (0.62, 0.68),
        BRASS,
    );
    r.cuboid(
        (x + 0.3, x + 0.34),
        (face - 0.06, face - 0.02),
        (0.7, 0.76),
        (190, 60, 56),
    );
    r.on_front(face - 0.06, (x + 0.12, x + 0.2), (0.64, 0.66), CREAM);
}

/// A brass espresso machine with a dome, a pressure gauge and a group head
/// over a drip tray, on a mahogany stand.
fn espresso(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.55;
    r.cuboid((x, x + 0.7), (y, face), (0.0, DESK_TOP), MAHOGANY);
    r.on_front(face, (x + 0.06, x + 0.64), (0.08, 0.7), light(MAHOGANY));
    r.on_front(face, (x + 0.3, x + 0.4), (0.4, 0.44), BRASS);
    r.cuboid(
        (x - 0.02, x + 0.72),
        (y, face + 0.02),
        (DESK_TOP, DESK_TOP + 0.04),
        OAK,
    );

    // The drip tray, under the spout.
    r.cuboid(
        (x + 0.2, x + 0.5),
        (y + 0.34, face - 0.0),
        (DESK_TOP + 0.04, 0.86),
        dark(BRASS),
    );
    r.on_front(face, (x + 0.22, x + 0.48), (0.84, 0.86), INK);

    // The boiler, its dome, the gauge and the group head.
    r.cuboid((x + 0.1, x + 0.6), (y + 0.06, y + 0.46), (0.86, 1.2), BRASS);
    r.on_front(y + 0.46, (x + 0.1, x + 0.6), (1.1, 1.14), dark(BRASS));
    r.on_front(y + 0.46, (x + 0.1, x + 0.6), (0.9, 0.93), COPPER);
    disc_front(r, y + 0.46, (x + 0.35, 1.2), 0.24, BRASS);
    disc_front(r, y + 0.462, (x + 0.35, 1.2), 0.2, light(BRASS));
    r.cuboid(
        (x + 0.32, x + 0.38),
        (y + 0.2, y + 0.26),
        (1.42, 1.5),
        BRASS,
    );
    disc_front(r, y + 0.47, (x + 0.2, 1.02), 0.06, PORCELAIN);
    r.on_front(y + 0.472, (x + 0.2, x + 0.205), (1.0, 1.04), INK);
    disc_front(r, y + 0.47, (x + 0.5, 1.02), 0.04, (190, 60, 56));
    r.cuboid(
        (x + 0.3, x + 0.4),
        (y + 0.4, y + 0.5),
        (0.96, 1.1),
        dark(BRASS),
    );
    r.cuboid(
        (x + 0.325, x + 0.375),
        (y + 0.46, y + 0.52),
        (0.96, 1.0),
        INK,
    );
    for lx in [x + 0.02, x + 0.62] {
        r.cuboid((lx, lx + 0.06), (y + 0.2, y + 0.26), (1.0, 1.04), INK);
        r.cuboid((lx + 0.01, lx + 0.05), (y + 0.2, y + 0.26), (0.9, 1.0), INK);
    }
}

/// A box with its front face in `front` and its top in `top`.
fn slab(r: &mut Raster, xs: (f32, f32), ys: (f32, f32), zs: (f32, f32), (front, top): (Rgb, Rgb)) {
    r.cuboid(xs, ys, zs, front);
    r.flat(xs, ys, zs.1, top);
}

/// A velvet armchair, from its back-left corner: a tufted back with a rolled
/// top, a rolled far arm and a seat cushion piped in gilt, on turned feet.
/// Its near arm is `armchair_arm`.
fn armchair(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.34), (x + 0.34, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.34, x + COUCH_D), (x, x + COUCH_D - 0.34)),
    };
    for fy in [y + 0.06, y + COUCH_L - 0.12] {
        for fx in [x + 0.06, x + COUCH_D - 0.14] {
            r.cuboid((fx, fx + 0.08), (fy, fy + 0.06), (0.0, 0.1), dark(MAHOGANY));
        }
    }

    // The back, a roll along its top and buttons down its middle.
    slab(r, back, (y, y + COUCH_L), (0.1, 1.0), (VELVET, VELVET_LIT));
    let roll = (back.0 - 0.02, back.1 + 0.02);
    slab(
        r,
        roll,
        (y, y + COUCH_L),
        (0.98, 1.1),
        (VELVET_LIT, light(VELVET_LIT)),
    );
    let middle = f32::midpoint(back.0, back.1);
    for k in 0..6 {
        let by = y + 0.2 + k as f32 * 0.3;
        r.flat(
            (middle - 0.025, middle + 0.025),
            (by, by + 0.05),
            1.1,
            BUTTON,
        );
    }

    // The far arm, rolled.
    slab(r, seat, (y, y + 0.3), (0.1, 0.62), (VELVET, VELVET_LIT));
    let roll = (seat.0 - 0.02, seat.1 + 0.02);
    slab(
        r,
        roll,
        (y, y + 0.3),
        (0.6, 0.72),
        (VELVET_LIT, light(VELVET_LIT)),
    );

    // The seat: a dark base, and a cushion with a gilt seam round its top.
    let cushion = (y + 0.3, y + COUCH_L - 0.25);
    slab(r, seat, cushion, (0.1, 0.32), (dark(VELVET), dark(VELVET)));
    slab(r, seat, cushion, (0.32, 0.5), (VELVET, dark(VELVET)));
    let inset = |(a, b): (f32, f32)| (a + 0.04, b - 0.04);
    r.flat(inset(seat), inset(cushion), 0.5, VELVET_LIT);
    r.on_front(cushion.1, (seat.0, seat.1), (0.48, 0.5), GILT);
}

/// The near arm of an armchair, rolled and as high as the far one.
fn armchair_arm(r: &mut Raster, (x, y): (f32, f32)) {
    slab(
        r,
        (x, x + COUCH_D),
        (y, y + 0.25),
        (0.1, 0.62),
        (VELVET, VELVET_LIT),
    );
    slab(
        r,
        (x - 0.02, x + COUCH_D + 0.02),
        (y, y + 0.25),
        (0.6, 0.72),
        (VELVET_LIT, light(VELVET_LIT)),
    );
    for fx in [x + 0.06, x + COUCH_D - 0.14] {
        r.cuboid(
            (fx, fx + 0.08),
            (y + 0.15, y + 0.21),
            (0.0, 0.1),
            dark(MAHOGANY),
        );
    }
    r.on_front(y + 0.25, (x + 0.04, x + COUCH_D - 0.04), (0.14, 0.18), GILT);
    for k in 0..3 {
        let bx = x + 0.2 + k as f32 * 0.3;
        r.on_front(y + 0.25, (bx, bx + 0.05), (0.36, 0.41), BUTTON);
    }
}

/// A low polished table with a teapot, a pair of cups and a candle.
fn tea_table(r: &mut Raster, (x, y): (f32, f32)) {
    for (lx, ly) in [
        (x + 0.05, y + 0.95),
        (x + 0.47, y + 0.95),
        (x + 0.05, y + 0.08),
        (x + 0.47, y + 0.08),
    ] {
        r.cuboid(
            (lx, lx + 0.08),
            (ly, ly + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(MAHOGANY),
        );
    }
    r.cuboid(
        (x, x + 0.6),
        (y, y + 1.1),
        (DESK_TOP - 0.08, DESK_TOP),
        MAHOGANY,
    );
    r.flat(
        (x + 0.04, x + 0.56),
        (y + 0.04, y + 1.06),
        DESK_TOP,
        light(MAHOGANY),
    );
    r.cuboid(
        (x + 0.18, x + 0.38),
        (y + 0.2, y + 0.4),
        (DESK_TOP, DESK_TOP + 0.12),
        PORCELAIN,
    );
    r.on_front(
        y + 0.4,
        (x + 0.18, x + 0.38),
        (DESK_TOP + 0.04, DESK_TOP + 0.07),
        BLUE,
    );
    r.cuboid(
        (x + 0.22, x + 0.34),
        (y + 0.24, y + 0.36),
        (DESK_TOP + 0.12, DESK_TOP + 0.16),
        PORCELAIN,
    );
    r.cuboid(
        (x + 0.2, x + 0.32),
        (y + 0.52, y + 0.62),
        (DESK_TOP, DESK_TOP + 0.05),
        PORCELAIN,
    );
    r.cuboid(
        (x + 0.22, x + 0.3),
        (y + 0.54, y + 0.6),
        (DESK_TOP + 0.05, DESK_TOP + 0.14),
        CREAM,
    );
    r.cuboid(
        (x + 0.36, x + 0.4),
        (y + 0.8, y + 0.84),
        (DESK_TOP, DESK_TOP + 0.12),
        BRASS,
    );
    r.cuboid(
        (x + 0.365, x + 0.395),
        (y + 0.805, y + 0.835),
        (DESK_TOP + 0.12, DESK_TOP + 0.2),
        CREAM,
    );
    r.on_front(
        y + 0.84,
        (x + 0.372, x + 0.388),
        (DESK_TOP + 0.2, DESK_TOP + 0.24),
        (252, 210, 90),
    );
}
