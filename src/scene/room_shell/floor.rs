//! A room's floor, laid in one of a theme's patterns.

mod checker;

use crate::scene::camera::Camera;
use crate::scene::raster::Raster;
use crate::scene::room_shell::style::FloorPattern;

/// Draws `camera`'s floor in `pattern`.
pub fn draw(r: &mut Raster, camera: &Camera, pattern: FloorPattern) {
    match pattern {
        FloorPattern::Checker => checker::draw(r, camera),
    }
}
