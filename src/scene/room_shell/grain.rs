//! Units and helpers for patterns drawn in floor coordinates.
//!
//! A pattern is laid out in tiles, so it lines up with the furniture grid and
//! scales with the floor instead of moving over it. Its cells are whole
//! multiples of an art pixel, so they stay square at any scale from 1 up.

use crate::scene::camera::{TILE_D, TILE_W, TILE_Z};
use crate::scene::raster::Raster;

/// An art pixel across, front to back and up, in tiles.
pub const PX_X: f32 = 1.0 / TILE_W;
pub const PX_Y: f32 = 1.0 / TILE_D;
pub const PX_Z: f32 = 1.0 / TILE_Z;

/// Whether art pixels are big enough on screen for a texture one or two of them wide.
pub fn fine(r: &Raster) -> bool {
    r.projection.scale.px() >= 1.0
}

/// A hash of two cell coordinates, which picks the same variation for a cell
/// every time and on every platform.
pub fn hash(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// A floor `w` by `d` tiles, which fills only what lies on it.
#[derive(Clone, Copy)]
pub struct Bounds {
    pub w: f32,
    pub d: f32,
}

impl Bounds {
    /// Fills the part of `xs` by `ys` on the floor.
    pub fn fill(
        self,
        r: &mut Raster,
        (x0, x1): (f32, f32),
        (y0, y1): (f32, f32),
        colour: (u8, u8, u8),
    ) {
        let (x1, y1) = (x1.min(self.w), y1.min(self.d));
        if x0 < x1 && y0 < y1 {
            r.flat((x0, x1), (y0, y1), 0.0, colour);
        }
    }
}
