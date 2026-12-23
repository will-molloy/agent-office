//! The back wall's surface and its base. Openings go over the surface, and the
//! base goes over everything that stands against the wall.

mod painted;
mod panelled;
mod plain;
mod stone;

use crate::scene::raster::Raster;
use crate::scene::room_shell::style::WallFinish;

/// Draws the wall `w` tiles wide, from the floor to its top.
pub fn body(r: &mut Raster, w: f32, finish: WallFinish) {
    match finish {
        WallFinish::Plain => plain::body(r, w),
        WallFinish::Painted => painted::body(r, w),
        WallFinish::Panelled => panelled::body(r, w),
        WallFinish::Stone => stone::body(r, w),
    }
}

/// Draws the base along the wall's foot.
pub fn base(r: &mut Raster, w: f32, finish: WallFinish) {
    match finish {
        WallFinish::Plain => plain::base(r, w),
        WallFinish::Painted => painted::base(r, w),
        WallFinish::Panelled => panelled::base(r, w),
        WallFinish::Stone => stone::base(r, w),
    }
}
