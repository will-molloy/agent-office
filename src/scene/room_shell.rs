//! A room's shell: the floor with its rugs and front slab, and the back wall
//! with its openings, all drawn in the camera's theme. Furniture is drawn over it.

mod floor;
pub mod grain;
mod openings;
mod rugs;
pub mod style;
mod wall;

pub use openings::CUP_Z;

use crate::scene::camera::{SLAB, WALL_Z};
use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, dark, light};

/// Draws `layout`'s floor and its front slab, then the back wall with its
/// openings, with its holiday's floor and wall decorations over them.
pub fn draw(r: &mut Raster, layout: &Layout) {
    let camera = layout.camera;
    let p = camera.palette();
    let style = camera.theme.style();
    let (w, d) = (camera.floor_w, camera.depth);
    floor::draw(r, &camera, style.floor);
    if style.rugs {
        rugs::desks(r, layout);
    }
    rugs::couches(r, &layout.rugs);
    if let Some(holiday) = camera.holiday {
        holiday.floor(r, layout);
    }
    r.on_front(d, (0.0, w), (-SLAB, 0.0), dark(p.floor));
    wall::body(r, w, style.wall);
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(p.wall));
    openings::draw(r, layout, style.openings);
    wall::base(r, w, style.wall);
    if let Some(holiday) = camera.holiday {
        holiday.wall(r, layout);
    }
}

/// Where each of `layout`'s torches burns across the back wall, in tiles.
pub fn torches(layout: &Layout) -> Vec<f32> {
    openings::torches(&layout.windows, layout.camera.theme.style().openings)
}
