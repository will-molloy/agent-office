//! A room's shell: the floor with its rugs and front slab, and the back wall
//! with its openings, all in the camera's theme. Furniture is drawn over it.
//!
//! The theme's `Style` picks a variant for each part, and each variant is a
//! small module of its own.

mod floor;
pub mod grain;
pub mod openings;
mod rugs;
pub mod style;
mod wall;

use crate::scene::camera::SLAB;
use crate::scene::glow::Glow;
use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, dark};

/// Draws `layout`'s floor and its front slab, then the back wall with its
/// openings, with its holiday's floor and wall decorations over them.
pub fn draw(r: &mut Raster, layout: &Layout) {
    let camera = layout.camera;
    let style = camera.theme.style;
    let (w, d) = (camera.floor_w, camera.depth);
    floor::draw(r, &camera, style.floor);
    rugs::desks(r, layout, style.rugs);
    rugs::couches(r, &layout.rugs);
    if let Some(dressing) = camera.holiday {
        (dressing.holiday.dress.floor)(r, layout);
    }
    r.on_front(d, (0.0, w), (-SLAB, 0.0), dark(r.palette.floor));
    wall::body(r, w, style.wall);
    openings::draw(r, layout, style.openings);
    wall::base(r, w, style.wall);
    if let Some(dressing) = camera.holiday {
        (dressing.holiday.dress.wall)(r, layout);
    }
}

/// The glows that go with the pictures `draw` makes, which move over them.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    openings::glows(layout, layout.camera.theme.style.openings)
}
