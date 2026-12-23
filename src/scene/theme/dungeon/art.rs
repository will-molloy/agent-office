//! Colours and small helpers the dungeon's props, outfit and game share.

use crate::scene::raster::{Raster, Rgb, dark};

pub const STEEL: Rgb = (170, 180, 194);
pub const IRON: Rgb = (66, 68, 80);
pub const GOLD: Rgb = (236, 188, 62);
pub const LEATHER: Rgb = (124, 80, 46);
pub const CLOTH: Rgb = (156, 42, 52);
pub const PARCHMENT: Rgb = (230, 212, 164);
pub const STRAW: Rgb = (216, 186, 98);
pub const SAND: Rgb = (190, 164, 112);
pub const EMBER: Rgb = (255, 140, 40);
pub const SPARK: Rgb = (255, 236, 150);
pub const POTION: [Rgb; 4] = [
    (150, 90, 210),
    (90, 190, 230),
    (230, 90, 90),
    (110, 210, 120),
];

/// A hoop of iron round a barrel or pot, drawn on its front face.
pub fn hoop(r: &mut Raster, xs: (f32, f32), y: f32, z: f32) {
    r.on_front(y, xs, (z, z + 0.04), dark(IRON));
}

/// A glint of light: a plus of four small boxes round `(x, y, z)`.
pub fn glint(r: &mut Raster, (x, y, z): (f32, f32, f32), size: f32, c: Rgb) {
    let s = size;
    r.cuboid(
        (x - s * 0.5, x + s * 0.5),
        (y - 0.01, y + 0.01),
        (z - s * 1.5, z + s * 1.5),
        c,
    );
    r.cuboid(
        (x - s * 1.5, x + s * 1.5),
        (y - 0.01, y + 0.01),
        (z - s * 0.5, z + s * 0.5),
        c,
    );
}
