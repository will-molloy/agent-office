//! A wall in one flat colour above a dark base.

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, dark, light};

/// Draws the wall `w` tiles wide, and the light top edge of its thickness.
pub fn body(r: &mut Raster, w: f32) {
    let wall = r.palette.wall;
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), wall);
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(wall));
}

/// Draws the dark base along the wall's foot.
pub fn base(r: &mut Raster, w: f32) {
    r.on_front(0.0, (0.0, w), (0.0, 0.1), dark(r.palette.wall));
}
