//! The flash where two blades clash, and the star where a hit lands.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::theme::Theme;
use crate::scene::theme::dungeon::art::{EMBER, SPARK};

/// A flash over the ring, `dx` hundredths of a tile across from its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spark {
    pub dx: i16,

    /// Whether a blow lands rather than two blades meeting.
    pub hit: bool,
}

/// How high above the sand the flash is, in tiles.
const HEIGHT: f32 = 0.95;

/// The flash, anchored at the ring's middle.
pub fn sprite(theme: &Theme, scale: Scale, spark: Spark) -> Sprite {
    canvas(theme, scale, (1.6, 1.6, 0.1), |r| {
        let x = f32::from(spark.dx) / 100.0;
        let reach = if spark.hit { 0.2 } else { 0.15 };
        let bit = |r: &mut crate::scene::raster::Raster, (dx, dz): (f32, f32), size: f32, c| {
            let (cx, cz) = (x + dx, HEIGHT + dz);
            r.cuboid(
                (cx - size, cx + size),
                (-0.02, 0.02),
                (cz - size, cz + size),
                c,
            );
        };
        let ray = if spark.hit { EMBER } else { SPARK };
        for k in 1..=2 {
            let d = reach * k as f32 * 0.6;
            let size = 0.04 - 0.01 * k as f32;
            for (dx, dz) in [(d, 0.0), (-d, 0.0), (0.0, d), (0.0, -d)] {
                bit(r, (dx, dz), size, ray);
            }
        }
        let d = reach * 0.55;
        for (dx, dz) in [(d, d), (-d, d), (d, -d), (-d, -d)] {
            bit(r, (dx, dz), 0.025, SPARK);
        }
        bit(r, (0.0, 0.0), 0.06, (255, 255, 244));
    })
}
