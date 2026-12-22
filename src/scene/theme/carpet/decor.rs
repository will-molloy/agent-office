//! The colours and small shapes the carpet theme's props are drawn from.

use crate::scene::raster::{Raster, Rgb};

pub const MAHOGANY: Rgb = (122, 66, 44);
pub const WALNUT: Rgb = (92, 60, 42);
pub const OAK: Rgb = (176, 128, 84);
pub const BRASS: Rgb = (214, 172, 80);
pub const GILT: Rgb = (218, 182, 94);
pub const CREAM: Rgb = (240, 228, 200);
pub const BRICK: Rgb = (150, 78, 60);
pub const INK: Rgb = (30, 26, 34);
pub const GLASS: Rgb = (170, 206, 214);
pub const PORCELAIN: Rgb = (244, 240, 230);

/// Spines in the colours of old leather and cloth.
pub const SPINES: [Rgb; 8] = [
    (124, 44, 46),
    (46, 86, 64),
    (46, 64, 112),
    (150, 100, 52),
    (96, 52, 84),
    (190, 150, 70),
    (70, 52, 44),
    (170, 78, 52),
];

/// A disc on the vertical plane `y`, centred at `(cx, cz)`, that looks round
/// on screen with a radius of `rz` tiles of height.
pub fn disc_front(r: &mut Raster, y: f32, (cx, cz): (f32, f32), rz: f32, colour: Rgb) {
    let rx = rz * 0.75;
    let ring: Vec<(f32, f32)> = (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            r.projection
                .project((cx + rx * a.cos(), y, cz + rz * a.sin()))
        })
        .collect();
    r.polygon(&ring, colour);
}

/// A disc lying flat at height `z`, `rad` tiles across from its centre.
pub fn disc_flat(r: &mut Raster, (cx, cy): (f32, f32), z: f32, rad: f32, colour: Rgb) {
    let ring: Vec<(f32, f32)> = (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            r.projection
                .project((cx + rad * a.cos(), cy + rad * a.sin(), z))
        })
        .collect();
    r.polygon(&ring, colour);
}

/// A row of book spines on the plane `y`, standing on `z` between `x0` and
/// `x1`, `variant` shifting which colours and heights come first.
pub fn books(r: &mut Raster, y: f32, (x0, x1): (f32, f32), (z, top): (f32, f32), variant: usize) {
    let mut x = x0;
    let mut i = variant;
    while x < x1 - 0.04 {
        let width = 0.07 + ((i * 7) % 4) as f32 * 0.02;
        let right = (x + width).min(x1);
        let height = top - ((i * 5) % 3) as f32 * 0.04;
        let colour = SPINES[(i * 3 + variant) % SPINES.len()];
        r.on_front(y, (x, right), (z, height), colour);
        let band = height - 0.08;
        r.on_front(y, (x, right), (band, band + 0.015), GILT);
        x = right + 0.012;
        i += 1;
    }
}
