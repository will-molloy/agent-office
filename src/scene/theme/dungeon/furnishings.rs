//! The dungeon's water barrel, kettle on a hearth, oak benches and stump table.

use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::Side;
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, EMBER, GOLD, IRON, STEEL, hoop};

const WATER: (u8, u8, u8) = (110, 170, 224);

/// A water barrel with a brass tap and a jug on top.
pub fn cooler(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    for (inset, zs) in [(0.03, (0.0, 0.12)), (0.0, (0.12, 0.7)), (0.03, (0.7, 0.82))] {
        r.cuboid(
            (x + inset, x + 0.5 - inset),
            (y + inset, y + 0.5 - inset),
            zs,
            wood,
        );
    }
    r.on_front(y + 0.5, (x, x + 0.06), (0.12, 0.7), light(wood));
    hoop(r, (x, x + 0.5), y + 0.5, 0.2);
    hoop(r, (x, x + 0.5), y + 0.5, 0.74);
    r.cuboid((x + 0.12, x + 0.2), (y + 0.5, y + 0.58), (0.6, 0.68), GOLD);
    r.cuboid(
        (x + 0.14, x + 0.18),
        (y + 0.54, y + 0.58),
        (0.54, 0.62),
        GOLD,
    );
    r.cuboid(
        (x + 0.12, x + 0.38),
        (y + 0.12, y + 0.38),
        (0.82, 1.1),
        (96, 128, 170),
    );
    r.cuboid(
        (x + 0.18, x + 0.32),
        (y + 0.18, y + 0.32),
        (1.1, 1.22),
        (96, 128, 170),
    );
    r.on_front(y + 0.38, (x + 0.15, x + 0.2), (0.86, 1.06), light(WATER));
}

/// A kettle over glowing coals in a stone hearth.
pub fn coffee(r: &mut Raster, (x, y): (f32, f32)) {
    let stone = r.palette.shell.wall_alt;
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.0, 0.62), light(stone));
    r.on_front(y + 0.55, (x + 0.12, x + 0.58), (0.08, 0.34), (24, 20, 24));
    r.on_front(y + 0.56, (x + 0.16, x + 0.54), (0.08, 0.14), EMBER);
    r.on_front(y + 0.56, (x + 0.24, x + 0.42), (0.1, 0.12), (255, 210, 90));
    r.cuboid(
        (x + 0.1, x + 0.6),
        (y + 0.06, y + 0.5),
        (0.62, 0.7),
        dark(stone),
    );
    // The kettle: a round body, a lid, a spout and a handle.
    r.cuboid((x + 0.14, x + 0.56), (y + 0.1, y + 0.46), (0.7, 1.1), IRON);
    r.on_front(y + 0.46, (x + 0.14, x + 0.2), (0.7, 1.1), light(IRON));
    r.cuboid(
        (x + 0.2, x + 0.5),
        (y + 0.16, y + 0.4),
        (1.1, 1.18),
        light(IRON),
    );
    r.cuboid(
        (x + 0.32, x + 0.38),
        (y + 0.24, y + 0.3),
        (1.18, 1.26),
        STEEL,
    );
    r.cuboid(
        (x + 0.56, x + 0.68),
        (y + 0.22, y + 0.3),
        (0.86, 0.94),
        IRON,
    );
    r.cuboid((x + 0.64, x + 0.7), (y + 0.22, y + 0.3), (0.9, 1.0), IRON);
    r.cuboid(
        (x + 0.08, x + 0.14),
        (y + 0.24, y + 0.3),
        (0.8, 1.14),
        STEEL,
    );
}

const WALNUT: (u8, u8, u8) = (96, 62, 40);

/// A carved bench with a high back and a crimson cushion.
pub fn couch(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.22), (x + 0.22, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.22, x + COUCH_D), (x, x + COUCH_D - 0.22)),
    };
    r.cuboid(back, (y, y + COUCH_L), (0.0, 1.0), WALNUT);
    let panel = match side {
        Side::Left => (x + 0.22, x + 0.26),
        Side::Right => (x + COUCH_D - 0.26, x + COUCH_D - 0.22),
    };
    r.cuboid(
        panel,
        (y + 0.1, y + COUCH_L - 0.1),
        (0.5, 0.9),
        light(WALNUT),
    );
    for ey in [y, y + COUCH_L - 0.12] {
        r.cuboid(back, (ey, ey + 0.12), (1.0, 1.1), GOLD);
    }
    r.cuboid(seat, (y, y + 0.25), (0.0, 0.58), WALNUT);
    r.cuboid(
        seat,
        (y + 0.25, y + COUCH_L - 0.25),
        (0.0, 0.36),
        dark(WALNUT),
    );
    r.cuboid(seat, (y + 0.25, y + COUCH_L - 0.25), (0.36, 0.46), CLOTH);
    r.on_front(y + COUCH_L - 0.25, seat, (0.36, 0.38), light(CLOTH));
}

/// The bench's end nearest the viewer, with a gold knob.
pub fn arm(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + COUCH_D), (y, y + 0.25), (0.0, 0.58), WALNUT);
    r.on_front(
        y + 0.25,
        (x + 0.06, x + COUCH_D - 0.06),
        (0.4, 0.52),
        dark(WALNUT),
    );
    r.cuboid(
        (x + COUCH_D / 2.0 - 0.05, x + COUCH_D / 2.0 + 0.05),
        (y + 0.1, y + 0.2),
        (0.58, 0.66),
        GOLD,
    );
}

/// A table of rough oak planks on trestles, with a tankard.
pub fn coffee_table(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    for ty in [y + 0.1, y + 0.95] {
        r.cuboid(
            (x + 0.06, x + 0.54),
            (ty, ty + 0.06),
            (0.0, 0.64),
            dark(wood),
        );
    }
    r.cuboid((x, x + 0.6), (y, y + 1.1), (0.64, 0.72), wood);
    for py in [y + 0.36, y + 0.74] {
        r.flat((x, x + 0.6), (py, py + 0.02), 0.72, dark(wood));
    }
    r.cuboid(
        (x + 0.2, x + 0.32),
        (y + 0.25, y + 0.37),
        (0.72, 0.84),
        STEEL,
    );
    r.flat(
        (x + 0.21, x + 0.31),
        (y + 0.26, y + 0.36),
        0.84,
        (214, 150, 48),
    );
}
