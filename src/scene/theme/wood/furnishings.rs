//! The Idle room's cabin furnishings: a water barrel, an enamel coffee urn,
//! flannel couches with log frames and a log-slab coffee table.

use crate::scene::desk::DESK_TOP;
use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::Side;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{BARK, BRASS, CREAM, IRON, PINE, RED, plaid_front, plaid_top};

const STAVES: Rgb = (206, 150, 88);
const ENAMEL: Rgb = (74, 128, 176);
const SPECKS: Rgb = (240, 240, 236);
const WATER: Rgb = (150, 205, 240);

/// A water barrel on a log stand, with a brass tap and a tin dipper on its
/// lid. Its back-left corner is at `(x, y)`.
pub fn cooler(r: &mut Raster, (x, y): (f32, f32)) {
    for lx in [x + 0.03, x + 0.4] {
        r.cuboid((lx, lx + 0.07), (y + 0.36, y + 0.46), (0.0, 0.34), BARK);
    }
    r.cuboid(
        (x + 0.03, x + 0.47),
        (y + 0.36, y + 0.46),
        (0.26, 0.32),
        BARK,
    );
    let tiers = [(0.02, 0.3, 0.42), (0.0, 0.42, 0.88), (0.02, 0.88, 0.98)];
    for (inset, z0, z1) in tiers {
        let (xs, ys) = ((x + inset, x + 0.5 - inset), (y + inset, y + 0.5 - inset));
        r.cuboid(xs, ys, (z0, z1), STAVES);
        let face = y + 0.5 - inset;
        let mut sx = x + inset + 0.07;
        while sx < x + 0.5 - inset - 0.03 {
            r.on_front(face, (sx, sx + 0.012), (z0, z1), dark(STAVES));
            sx += 0.085;
        }
    }
    for z in [0.4, 0.62, 0.84] {
        r.on_front(y + 0.5, (x, x + 0.5), (z, z + 0.05), IRON);
    }
    r.cuboid(
        (x + 0.12, x + 0.38),
        (y + 0.12, y + 0.38),
        (0.98, 1.0),
        light(STAVES),
    );
    r.cuboid(
        (x + 0.13, x + 0.21),
        (y + 0.5, y + 0.58),
        (0.62, 0.68),
        BRASS,
    );
    r.cuboid(
        (x + 0.15, x + 0.19),
        (y + 0.54, y + 0.58),
        (0.58, 0.62),
        BRASS,
    );
    r.cuboid(
        (x + 0.26, x + 0.38),
        (y + 0.2, y + 0.32),
        (1.0, 1.12),
        light(IRON),
    );
    r.flat((x + 0.28, x + 0.36), (y + 0.22, y + 0.3), 1.12, WATER);
}

/// A plank counter with an enamel coffee urn on it. Its back-left corner is
/// at `(x, y)`.
pub fn coffee(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.0, 0.8), PINE);
    let mut px = x + 0.1;
    while px < x + 0.68 {
        r.on_front(y + 0.55, (px, px + 0.012), (0.0, 0.76), dark(PINE));
        px += 0.14;
    }
    r.on_front(y + 0.55, (x + 0.08, x + 0.62), (0.06, 0.36), dark(PINE));
    r.on_front(y + 0.55, (x + 0.1, x + 0.6), (0.09, 0.33), PINE);
    r.cuboid((x + 0.3, x + 0.4), (y + 0.55, y + 0.58), (0.2, 0.25), BRASS);
    r.cuboid(
        (x - 0.02, x + 0.72),
        (y - 0.01, y + 0.57),
        (0.76, 0.8),
        light(PINE),
    );

    // A coffee pot with a lid, a spout on its left and a handle on its right.
    let (u0, u1) = (x + 0.24, x + 0.5);
    let face = y + 0.42;
    r.cuboid((u0, u1), (y + 0.16, face), (0.8, 1.22), ENAMEL);
    r.cuboid(
        (u0 + 0.02, u1 - 0.02),
        (y + 0.18, face),
        (1.22, 1.3),
        ENAMEL,
    );
    r.on_front(face, (u0, u1), (0.8, 0.86), dark(ENAMEL));
    for (sx, sz) in [(0.28, 0.92), (0.38, 1.08), (0.32, 1.18), (0.44, 0.96)] {
        r.on_front(face, (x + sx, x + sx + 0.025), (sz, sz + 0.025), SPECKS);
    }
    r.cuboid(
        (u0 + 0.05, u1 - 0.05),
        (y + 0.22, y + 0.38),
        (1.3, 1.36),
        IRON,
    );
    r.cuboid(
        (x + 0.35, x + 0.39),
        (y + 0.28, y + 0.32),
        (1.36, 1.42),
        IRON,
    );
    r.cuboid(
        (x + 0.15, x + 0.24),
        (y + 0.26, y + 0.34),
        (1.0, 1.1),
        ENAMEL,
    );
    r.cuboid(
        (x + 0.1, x + 0.17),
        (y + 0.26, y + 0.34),
        (1.08, 1.2),
        ENAMEL,
    );
    r.cuboid((x + 0.5, x + 0.6), (y + 0.26, y + 0.34), (1.14, 1.2), IRON);
    r.cuboid((x + 0.5, x + 0.6), (y + 0.26, y + 0.34), (0.88, 0.94), IRON);
    r.cuboid((x + 0.56, x + 0.6), (y + 0.26, y + 0.34), (0.88, 1.2), IRON);
}

/// A two-seat couch with a log frame and flannel cushions. Its back-left
/// corner is at `(x, y)`, and its back is on `side` of its set.
pub fn couch(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.3), (x + 0.3, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.3, x + COUCH_D), (x, x + COUCH_D - 0.3)),
    };
    let (y0, y1) = (y, y + COUCH_L);
    r.cuboid(back, (y0, y1), (0.0, 0.5), BARK);
    r.cuboid(seat, (y0, y1), (0.0, 0.26), BARK);
    r.cuboid(back, (y0, y1), (0.5, 0.95), dark(RED));
    plaid_front(r, y1 + 0.001, back, (0.5, 0.95), 0.12, RED);
    plaid_top(r, 0.95, back, (y0, y1), 0.12, RED);

    // Two seat cushions, each with a plaid top, and a log rail behind the back.
    let mid = (y0 + y1) / 2.0;
    for (c0, c1) in [(y0 + 0.02, mid - 0.01), (mid + 0.01, y1 - 0.26)] {
        r.cuboid(seat, (c0, c1), (0.26, 0.42), dark(RED));
        plaid_top(r, 0.42, seat, (c0, c1), 0.12, RED);
    }
    r.cuboid(seat, (y1 - 0.26, y1 - 0.02), (0.26, 0.3), dark(BARK));
    let post = match side {
        Side::Left => (back.0 - 0.05, back.0 + 0.04),
        Side::Right => (back.1 - 0.04, back.1 + 0.05),
    };
    r.cuboid(post, (y1 - 0.06, y1), (0.0, 1.0), BARK);
    r.cuboid(post, (y0, y0 + 0.06), (0.0, 1.0), BARK);
}

/// A couch's near arm, a log with a flannel cushion on top. Its back-left
/// corner is at `(x, y)`.
pub fn arm(r: &mut Raster, (x, y): (f32, f32)) {
    let (xs, ys) = ((x, x + COUCH_D), (y, y + 0.25));
    r.cuboid(xs, ys, (0.0, 0.46), BARK);
    let face = y + 0.251;
    r.on_front(face, (x + 0.02, x + COUCH_D - 0.02), (0.02, 0.44), PINE);
    for z in [0.15, 0.29] {
        r.on_front(
            face,
            (x + 0.02, x + COUCH_D - 0.02),
            (z, z + 0.02),
            dark(PINE),
        );
    }
    r.cuboid((x + 0.02, x + COUCH_D - 0.02), ys, (0.46, 0.62), dark(RED));
    plaid_front(
        r,
        y + 0.251,
        (x + 0.02, x + COUCH_D - 0.02),
        (0.46, 0.62),
        0.12,
        RED,
    );
    plaid_top(r, 0.62, (x + 0.02, x + COUCH_D - 0.02), ys, 0.12, RED);
}

/// A slab of log on four stumps, with a mug and a candle. Its back-left
/// corner is at `(x, y)`.
pub fn coffee_table(r: &mut Raster, (x, y): (f32, f32)) {
    for (lx, ly) in [
        (x + 0.04, y + 0.9),
        (x + 0.46, y + 0.9),
        (x + 0.04, y + 0.12),
    ] {
        r.cuboid((lx, lx + 0.1), (ly, ly + 0.1), (0.0, DESK_TOP - 0.1), BARK);
    }
    r.cuboid((x, x + 0.6), (y, y + 1.1), (DESK_TOP - 0.1, DESK_TOP), PINE);
    r.cuboid(
        (x - 0.02, x + 0.03),
        (y, y + 1.1),
        (DESK_TOP - 0.1, DESK_TOP),
        BARK,
    );
    r.cuboid(
        (x + 0.57, x + 0.62),
        (y, y + 1.1),
        (DESK_TOP - 0.1, DESK_TOP),
        BARK,
    );
    r.on_front(
        y + 1.1,
        (x + 0.03, x + 0.57),
        (DESK_TOP - 0.1, DESK_TOP - 0.085),
        dark(PINE),
    );
    let top = DESK_TOP;
    r.cuboid(
        (x + 0.18, x + 0.32),
        (y + 0.25, y + 0.39),
        (top, top + 0.12),
        ENAMEL,
    );
    r.on_front(
        y + 0.39,
        (x + 0.18, x + 0.32),
        (top + 0.1, top + 0.12),
        CREAM,
    );
    r.cuboid(
        (x + 0.38, x + 0.5),
        (y + 0.7, y + 0.82),
        (top, top + 0.1),
        CREAM,
    );
    r.cuboid(
        (x + 0.43, x + 0.45),
        (y + 0.75, y + 0.77),
        (top + 0.1, top + 0.15),
        BRASS,
    );
}
