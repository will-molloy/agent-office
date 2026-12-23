//! Striped wallpaper over panelling, with a rail above it and skirting below.

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine};

/// How high the panelling stands, and how far apart its grooves and the
/// wallpaper's stripes are, in tiles.
const PANELLING: f32 = 0.75;
const PANEL: f32 = 1.0;
const STRIPE: f32 = 0.5;

/// The skirting's height, in tiles.
const SKIRTING: f32 = 0.14;

/// Draws the wall `w` tiles wide, from the floor to its top: the wallpaper
/// with its stripes, the panelling with a groove between panels, the rail on
/// top of it, and the light top edge of the wall's thickness.
pub fn body(r: &mut Raster, w: f32) {
    let p = r.palette;
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), p.wall);
    if fine(r) {
        for k in 0..(w / STRIPE).ceil() as u32 {
            let x = k as f32 * STRIPE + STRIPE / 2.0;
            let zs = (PANELLING + 0.1, WALL_Z);
            r.on_front(0.0, (x, (x + PX_X).min(w)), zs, p.shell.wall_alt);
        }
    }
    r.on_front(0.0, (0.0, w), (0.0, PANELLING), p.shell.dado);
    for k in 0..(w / PANEL).ceil() as u32 {
        let x = k as f32 * PANEL;
        let zs = (SKIRTING + 0.08, PANELLING - 0.08);
        r.on_front(0.0, (x, (x + PX_X).min(w)), zs, dark(p.shell.dado));
        let lit = (x + PX_X, (x + 2.0 * PX_X).min(w));
        r.on_front(0.0, lit, zs, light(p.shell.dado));
    }
    r.on_front(0.0, (0.0, w), (PANELLING, PANELLING + 0.1), p.shell.trim);
    let top = (PANELLING, PANELLING + PX_Z);
    r.on_front(0.0, (0.0, w), top, light(p.shell.trim));
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(p.wall));
}

/// Draws the skirting along the wall's foot.
pub fn base(r: &mut Raster, w: f32) {
    let trim = r.palette.shell.trim;
    r.on_front(0.0, (0.0, w), (0.0, SKIRTING), trim);
    r.on_front(0.0, (0.0, w), (SKIRTING - PX_Z, SKIRTING), light(trim));
}
