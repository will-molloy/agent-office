//! A dartboard.

use std::f32::consts::TAU;

use crate::scene::props::SHARED_Z;
use crate::scene::raster::{DARK, Raster, Rgb, WOOD, dark, light};
use crate::scene::render::FLOOR;

/// How many segments a dartboard's face shows.
const SEGMENTS: u8 = 8;
const THROW_BACK: f32 = 1.5;

/// How high the dartboard's bull is, and how far from the board its thrower
/// stands, in tiles.
const BULL_Z: f32 = 1.3;

/// A dartboard on a backing board on the wall, with the throw line on the floor in front.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.15;
    let bull = (x + 0.45, BULL_Z);
    r.cuboid(
        (x + 0.1, x + 0.8),
        (y, face - 0.04),
        (0.95, SHARED_Z),
        dark(WOOD),
    );
    disc(r, face, bull, 0.27, DARK);

    // Segments alternate black and cream inside a red and green double ring.
    let (red, green) = ((200, 50, 50), (40, 140, 70));
    for i in 0..SEGMENTS {
        let (ring, segment) = match i % 2 {
            0 => (red, DARK),
            _ => (green, (236, 226, 196)),
        };
        wedge(r, face, bull, (0.23, i), ring);
        wedge(r, face, bull, (0.19, i), segment);
    }
    disc(r, face, bull, 0.06, green);
    disc(r, face, bull, 0.03, red);

    // The throw line, at the thrower's toes.
    let line = face + THROW_BACK - 0.14;
    r.flat((x + 0.2, x + 0.7), (line, line + 0.04), 0.0, light(FLOOR));
}

/// Segment `i` of `SEGMENTS`, `radius` tiles long, on the plane `y` about `(x, z)`.
fn wedge(r: &mut Raster, y: f32, (x, z): (f32, f32), (radius, i): (f32, u8), colour: Rgb) {
    let step = TAU / f32::from(SEGMENTS);
    let mut points = vec![r.projection.project((x, y, z))];
    points.extend((0..=2u8).map(|k| {
        let a = (f32::from(i) + f32::from(k) / 2.0 - 0.5) * step;
        r.projection
            .project((x + radius * a.cos(), y, z + radius * a.sin()))
    }));
    r.polygon(&points, colour);
}

/// A round shape `radius` tiles across on the plane `y`, centred on `(x, z)`.
fn disc(r: &mut Raster, y: f32, (x, z): (f32, f32), radius: f32, colour: Rgb) {
    let points: Vec<(f32, f32)> = (0..12)
        .map(|i| {
            let a = i as f32 * TAU / 12.0;
            r.projection
                .project((x + radius * a.cos(), y, z + radius * a.sin()))
        })
        .collect();
    r.polygon(&points, colour);
}
