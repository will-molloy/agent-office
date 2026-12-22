//! A cobweb in each top corner of the back wall.

use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const SILK: Rgb = (176, 182, 204);

/// The wall's top row, and how far a web's spokes reach, in art pixels.
const TOP: i32 = 25;
const REACH: i32 = 10;

/// Draws a web in each corner of a wall `w` tiles wide.
pub fn draw(r: &mut Raster, w: f32) {
    let right = (w * 16.0).floor() as i32 - 1;
    web(r, (0, 1));
    web(r, (right, -1));
}

/// A web whose corner is at art pixel column `corner`, spreading towards
/// `inward`, which is 1 or -1.
fn web(r: &mut Raster, (corner, inward): (i32, i32)) {
    let spokes = [
        (REACH * inward, 0),
        (REACH * inward * 2 / 3, -REACH * 2 / 3),
        (0, -REACH),
    ];
    let at = |(dx, dz): (i32, i32), f: i32| (corner + dx * f / 10, TOP + dz * f / 10);
    for spoke in spokes {
        line(r, at((0, 0), 0), at(spoke, 10));
    }

    // Threads join the spokes at three distances from the corner.
    for f in [4, 7, 10] {
        line(r, at(spokes[0], f), at(spokes[1], f));
        line(r, at(spokes[1], f), at(spokes[2], f));
    }
}

/// Draws a one pixel line between two art pixels.
fn line(r: &mut Raster, (x0, z0): (i32, i32), (x1, z1): (i32, i32)) {
    let steps = (x1 - x0).abs().max((z1 - z0).abs()).max(1);
    for i in 0..=steps {
        let x = x0 + ((x1 - x0) * i + steps / 2 * (x1 - x0).signum()) / steps;
        let z = z0 + ((z1 - z0) * i + steps / 2 * (z1 - z0).signum()) / steps;
        let (px, pz) = (x as f32 * PX_X, z as f32 * PX_Z);
        r.on_front(0.0, (px, px + PX_X), (pz, pz + PX_Z), SILK);
    }
}
