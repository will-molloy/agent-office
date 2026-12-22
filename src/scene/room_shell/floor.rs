//! A room's floor, laid in one of a theme's patterns.
//!
//! Every pattern is laid out in floor coordinates and fills only the floor.

mod checker;
mod flags;
mod planks;
mod slabs;
mod weave;

use crate::scene::camera::Camera;
use crate::scene::raster::{Raster, Rgb, blend};
use crate::scene::room_shell::grain::Bounds;
use crate::scene::room_shell::style::FloorPattern;

/// A floor to lay, with its colours already leaning towards its room's accent.
#[derive(Clone, Copy)]
struct Laid {
    bounds: Bounds,
    base: Rgb,
    alt: Rgb,
    seam: Rgb,
}

/// Draws `camera`'s floor in `pattern`.
pub fn draw(r: &mut Raster, camera: &Camera, pattern: FloorPattern) {
    let p = r.palette;
    let accent = p.accents.of(camera.room);
    let lean = |colour| blend(colour, accent, p.shell.tint);
    let laid = Laid {
        bounds: Bounds {
            w: camera.floor_w,
            d: camera.depth,
        },
        base: lean(p.floor),
        alt: lean(p.shell.floor_alt),
        seam: lean(p.shell.seam),
    };
    match pattern {
        FloorPattern::Checker => checker::draw(r, laid),
        FloorPattern::Weave => weave::draw(r, laid),
        FloorPattern::Planks => planks::draw(r, laid),
        FloorPattern::Flags => flags::draw(r, laid),
        FloorPattern::Slabs => slabs::draw(r, laid),
    }
}

/// Calls `tile` with the corner of each square tile of `laid`'s floor and
/// whether it is an even one.
fn each_tile(laid: Laid, mut tile: impl FnMut((f32, f32), bool)) {
    let (across, down) = (laid.bounds.w.ceil() as u32, laid.bounds.d.ceil() as u32);
    for ty in 0..down {
        for tx in 0..across {
            tile((tx as f32, ty as f32), (tx + ty) % 2 == 0);
        }
    }
}
