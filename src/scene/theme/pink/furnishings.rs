//! The Idle room's drinks machines, couches and coffee table in pastels.

use crate::scene::desk::DESK_TOP;
use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::{Furnishings, Side};
use crate::scene::raster::{Raster, light};
use crate::scene::theme::pink::art::{
    BLUSH, BUTTER, CHARCOAL, CREAM, GLASS, GOLD, HEART_SMALL, HOT, LAVENDER, MINT, PLUM, TEAL,
    WHITE, bloom, heart,
};

pub const FURNISHINGS: Furnishings = Furnishings {
    cooler,
    coffee,
    couch,
    arm,
    coffee_table,
};

/// A water cooler with a pink-lemonade bottle, from its back-left corner.
fn cooler(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.5), (y, y + 0.5), (0.0, 0.85), MINT);
    r.on_front(y + 0.5, (x + 0.08, x + 0.42), (0.1, 0.5), light(MINT));
    for (tx, tap) in [(x + 0.13, (90, 140, 230)), (x + 0.3, HOT)] {
        r.on_front(y + 0.5, (tx, tx + 0.07), (0.62, 0.72), tap);
    }
    r.cuboid(
        (x + 0.1, x + 0.4),
        (y + 0.1, y + 0.4),
        (0.85, 1.35),
        (250, 170, 200),
    );
    r.on_front(y + 0.4, (x + 0.14, x + 0.2), (0.95, 1.28), WHITE);
    r.cuboid(
        (x + 0.18, x + 0.32),
        (y + 0.18, y + 0.32),
        (1.35, 1.42),
        HOT,
    );
    heart(r, y + 0.5, (x + 0.25, 0.33), HEART_SMALL, WHITE);
}

/// A retro espresso machine on a counter, from its back-left corner.
fn coffee(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.0, 0.8), WHITE);
    r.on_front(y + 0.55, (x + 0.05, x + 0.65), (0.06, 0.12), GOLD);
    r.cuboid((x + 0.1, x + 0.6), (y + 0.05, y + 0.45), (0.8, 1.4), TEAL);
    r.on_front(y + 0.45, (x + 0.16, x + 0.54), (1.1, 1.38), CREAM);
    heart(r, y + 0.45, (x + 0.35, 1.3), HEART_SMALL, HOT);
    r.on_front(y + 0.45, (x + 0.3, x + 0.4), (0.96, 1.08), CHARCOAL);
    r.on_front(y + 0.45, (x + 0.22, x + 0.48), (0.86, 0.9), GOLD);
    r.cuboid((x + 0.08, x + 0.62), (y + 0.03, y + 0.47), (1.4, 1.5), GOLD);
    r.cuboid((x + 0.3, x + 0.4), (y + 0.2, y + 0.3), (1.5, 1.58), HOT);
}

const VELVET: (u8, u8, u8) = LAVENDER;

/// A two-seat velvet couch with a heart cushion, from its back-left corner.
fn couch(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.3), (x + 0.3, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.3, x + COUCH_D), (x, x + COUCH_D - 0.3)),
    };
    r.cuboid(back, (y, y + COUCH_L), (0.0, 0.95), VELVET);
    r.cuboid(seat, (y, y + 0.25), (0.0, 0.62), VELVET);
    r.cuboid(
        seat,
        (y + 0.25, y + COUCH_L - 0.25),
        (0.0, 0.42),
        light(VELVET),
    );
    r.cuboid(
        (back.0.min(back.1) + 0.02, back.0.max(back.1) - 0.02),
        (y + 0.35, y + 0.7),
        (0.95, 0.99),
        GOLD,
    );
}

/// A couch's arm nearest the viewer, with a gold trim.
fn arm(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + COUCH_D), (y, y + 0.25), (0.0, 0.62), VELVET);
    r.on_front(y + 0.25, (x + 0.04, x + COUCH_D - 0.04), (0.5, 0.54), GOLD);
    r.cuboid((x + 0.2, x + 0.4), (y + 0.05, y + 0.2), (0.62, 0.7), PLUM);
}

/// A round-topped table on gold legs with a posy, from its back-left corner.
fn coffee_table(r: &mut Raster, (x, y): (f32, f32)) {
    for (lx, ly) in [(x + 0.05, y + 0.95), (x + 0.47, y + 0.95)] {
        r.cuboid(
            (lx, lx + 0.07),
            (ly, ly + 0.07),
            (0.0, DESK_TOP - 0.08),
            GOLD,
        );
    }
    r.cuboid(
        (x, x + 0.6),
        (y, y + 1.1),
        (DESK_TOP - 0.08, DESK_TOP),
        WHITE,
    );
    r.cuboid(
        (x + 0.02, x + 0.58),
        (y + 0.02, y + 1.08),
        (DESK_TOP - 0.1, DESK_TOP - 0.08),
        BLUSH,
    );
    let (vx, vy) = (x + 0.3, y + 0.45);
    r.cuboid(
        (vx - 0.05, vx + 0.05),
        (vy - 0.05, vy + 0.05),
        (DESK_TOP, DESK_TOP + 0.14),
        GLASS,
    );
    bloom(r, vy + 0.06, (vx - 0.03, DESK_TOP + 0.2), HOT);
    bloom(r, vy + 0.06, (vx + 0.04, DESK_TOP + 0.24), BUTTER);
    let cup = (DESK_TOP, DESK_TOP + 0.1);
    r.cuboid((x + 0.38, x + 0.5), (y + 0.75, y + 0.87), cup, CREAM);
}
