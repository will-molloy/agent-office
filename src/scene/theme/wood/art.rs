//! Colours and shapes the wood theme's props draw with.

use std::f32::consts::TAU;

use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb, blend, dark, light};

/// The layer something carried out in front of an agent is drawn in. An
/// agent facing away from the viewer hides it behind its body.
pub fn carried(a: &Actor) -> Layer {
    match a.facing {
        Facing::Up => Layer::Behind,
        Facing::Down | Facing::Left | Facing::Right => Layer::Front,
    }
}

/// Bark, and freshly cut pine with its rings.
pub const BARK: Rgb = (120, 78, 46);
pub const PINE: Rgb = (232, 190, 124);
pub const RING: Rgb = (190, 138, 82);

/// Black cast iron, and a stove's hot glass.
pub const IRON: Rgb = (46, 46, 52);
pub const EMBER: Rgb = (255, 150, 40);

/// Flannel red and the cabin's other bright colours, which stand out from
/// brown planks and panelling.
pub const RED: Rgb = (196, 52, 46);
pub const GREEN: Rgb = (52, 112, 78);
pub const BLUE: Rgb = (60, 96, 150);
pub const CREAM: Rgb = (238, 226, 190);
pub const BRASS: Rgb = (226, 178, 70);

/// A round shape `radius` tiles across on the plane `y`, centred on `(cx, cz)`.
pub fn disc(r: &mut Raster, y: f32, (cx, cz): (f32, f32), radius: f32, colour: Rgb) {
    let points: Vec<(f32, f32)> = (0..14)
        .map(|i| {
            let a = i as f32 * TAU / 14.0;
            r.projection
                .project((cx + radius * a.cos(), y, cz + radius * a.sin()))
        })
        .collect();
    r.polygon(&points, colour);
}

/// A straight bar `width` tiles thick from `(x0, z0)` to `(x1, z1)` on the plane `y`.
pub fn bar(
    r: &mut Raster,
    y: f32,
    (x0, z0): (f32, f32),
    (x1, z1): (f32, f32),
    width: f32,
    colour: Rgb,
) {
    let (dx, dz) = (x1 - x0, z1 - z0);
    let length = dx.hypot(dz).max(f32::EPSILON);
    let (nx, nz) = (-dz / length * width / 2.0, dx / length * width / 2.0);
    let corners = [
        (x0 + nx, y, z0 + nz),
        (x1 + nx, y, z1 + nz),
        (x1 - nx, y, z1 - nz),
        (x0 - nx, y, z0 - nz),
    ];
    r.quad(corners, colour);
}

/// An oval `rx` by `ry` tiles on the plane at height `z`, centred on `(cx, cy)`.
pub fn oval(r: &mut Raster, (cx, cy): (f32, f32), (rx, ry): (f32, f32), z: f32, colour: Rgb) {
    let points: Vec<(f32, f32)> = (0..14)
        .map(|i| {
            let a = i as f32 * TAU / 14.0;
            r.projection
                .project((cx + rx * a.cos(), cy + ry * a.sin(), z))
        })
        .collect();
    r.polygon(&points, colour);
}

/// An upright round log standing on the floor at `(cx, cy)`, `radius` tiles
/// across and `height` tall, with its bark shaded round and its sawn top
/// showing rings.
pub fn stump(r: &mut Raster, (cx, cy): (f32, f32), radius: f32, height: f32) {
    let strips = 12;
    let step = 2.0 * radius / strips as f32;
    for i in 0..strips {
        let t = (i as f32 + 0.5) / strips as f32 * 2.0 - 1.0;
        let depth = cy + radius * (1.0 - t * t).sqrt();
        let shade = match i {
            0 | 1 => light(BARK),
            2..=7 => BARK,
            _ => dark(BARK),
        };
        let x = cx - radius + step * i as f32;
        r.on_front(depth, (x, x + step), (0.0, height), shade);
    }
    for (k, colour) in [
        (1.0, BARK),
        (0.86, PINE),
        (0.58, RING),
        (0.5, PINE),
        (0.26, RING),
        (0.2, PINE),
    ] {
        oval(r, (cx, cy), (radius * k, radius * k), height, colour);
    }
}

/// The sawn end of a log on the plane `y`, with its bark and a ring or two.
pub fn log_end(r: &mut Raster, y: f32, at: (f32, f32), radius: f32) {
    disc(r, y, at, radius, BARK);
    disc(r, y, at, radius * 0.82, PINE);
    disc(r, y, at, radius * 0.52, RING);
    disc(r, y, at, radius * 0.4, PINE);
    disc(r, y, at, radius * 0.1, RING);
}

/// A log lying with its end towards the viewer, from `y0` to `y1` deep.
pub fn log(r: &mut Raster, (cx, cz): (f32, f32), radius: f32, (y0, y1): (f32, f32)) {
    r.cuboid(
        (cx - radius * 0.8, cx + radius * 0.8),
        (y0, y1),
        (cz - radius * 0.8, cz + radius * 0.8),
        BARK,
    );
    log_end(r, y1 + 0.001, (cx, cz), radius);
}

/// Flannel on a face on the plane `y`: `base` with a darker band every
/// `pitch` tiles each way and a lighter line between them.
pub fn plaid_front(
    r: &mut Raster,
    y: f32,
    (x0, x1): (f32, f32),
    (z0, z1): (f32, f32),
    pitch: f32,
    base: Rgb,
) {
    r.on_front(y, (x0, x1), (z0, z1), base);
    let (band, cross, thread) = (dark(base), dark(dark(base)), light(base));
    let wide = pitch * 0.35;
    let thin = pitch * 0.12;
    let mut z = z0 + pitch * 0.15;
    while z + wide < z1 {
        r.on_front(y, (x0, x1), (z, z + wide), band);
        z += pitch;
    }
    let mut x = x0 + pitch * 0.15;
    while x + wide < x1 {
        r.on_front(y, (x, x + wide), (z0, z1), band);
        let mut z = z0 + pitch * 0.15;
        while z + wide < z1 {
            r.on_front(y, (x, x + wide), (z, z + wide), cross);
            z += pitch;
        }
        x += pitch;
    }
    let mut z = z0 + pitch * 0.7;
    while z + thin < z1 {
        r.on_front(y, (x0, x1), (z, z + thin), thread);
        z += pitch;
    }
    let mut x = x0 + pitch * 0.7;
    while x + thin < x1 {
        r.on_front(y, (x, x + thin), (z0, z1), thread);
        x += pitch;
    }
}

/// Flannel on a face at height `z`, the same weave as `plaid_front`.
pub fn plaid_top(
    r: &mut Raster,
    z: f32,
    (x0, x1): (f32, f32),
    (y0, y1): (f32, f32),
    pitch: f32,
    base: Rgb,
) {
    r.flat((x0, x1), (y0, y1), z, light(base));
    let band = base;
    let mut x = x0 + pitch * 0.25;
    while x + pitch * 0.4 < x1 {
        r.flat((x, x + pitch * 0.4), (y0, y1), z, band);
        x += pitch;
    }
    let mut y = y0 + pitch * 0.25;
    while y + pitch * 0.4 < y1 {
        r.flat((x0, x1), (y, y + pitch * 0.4), z, band);
        y += pitch;
    }
}

/// A shade between `a` and `b`, for flecks and wear.
pub fn mix(a: Rgb, b: Rgb) -> Rgb {
    blend(a, b, 5)
}
