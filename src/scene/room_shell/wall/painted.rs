//! A concrete wall in panels, painted over its lower part.

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine};

/// How high the paint reaches, and how wide a concrete panel is, in tiles.
const PAINT: f32 = 1.1;
const PANEL: f32 = 2.0;

/// Draws the wall `w` tiles wide: concrete above, paint below a dark line,
/// and a joint between each pair of panels.
pub fn draw(r: &mut Raster, w: f32) {
    let p = r.palette;
    r.on_front(0.0, (0.0, w), (0.0, PAINT), p.shell.dado);
    r.on_front(0.0, (0.0, w), (PAINT, PAINT + 2.0 * PX_Z), p.shell.trim);
    r.on_front(0.0, (0.0, w), (PAINT - PX_Z, PAINT), light(p.shell.dado));
    if fine(r) {
        for k in 0..(w / PANEL).ceil() as u32 {
            let x = k as f32 * PANEL;
            let joint = (x, (x + PX_X).min(w));
            r.on_front(0.0, joint, (PAINT + 2.0 * PX_Z, WALL_Z), p.shell.wall_alt);
            r.on_front(0.0, joint, (0.0, PAINT - PX_Z), dark(p.shell.dado));
        }
    }
}
