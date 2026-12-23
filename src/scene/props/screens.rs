//! Test screens.

use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::{Raster, Rgb};
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "screens",
    size: (1.8, 0.3),
    origin: Origin::Corner,
    front,
    side: None,
    uses: uses::NONE,
};

const PASS: Rgb = (90, 210, 110);

/// Two screens on stands, each a grid of passing and failing tests.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for i in 0..2 {
        let sx = x + i as f32 * 0.95;
        r.cuboid(
            (sx + 0.36, sx + 0.48),
            (y + 0.1, y + 0.2),
            (0.0, 0.9),
            p.metal,
        );
        r.cuboid((sx, sx + 0.85), (y + 0.1, y + 0.3), (0.9, SHARED_Z), p.dark);
        for row in 0..3 {
            for col in 0..3 {
                let pass = (i * 9 + row * 3 + col) % 5 != 3;
                let colour = if pass { PASS } else { p.fail };
                let (cx, cz) = (sx + 0.1 + col as f32 * 0.24, 1.0 + row as f32 * 0.2);
                r.on_front(y + 0.3, (cx, cx + 0.18), (cz, cz + 0.13), colour);
            }
        }
    }
}
