//! The back wall's surface: its finish and its base. Openings go over it.

mod painted;
mod stone;

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine};
use crate::scene::room_shell::style::WallFinish;

/// How high the panelling stands, and how far apart its grooves and the wallpaper's stripes are, in tiles.
const PANELLING: f32 = 0.75;
const PANEL: f32 = 1.0;
const STRIPE: f32 = 0.5;

/// The skirting's height, in tiles.
const SKIRTING: f32 = 0.14;

/// Draws the wall `w` tiles wide, from the floor to its top.
pub fn body(r: &mut Raster, w: f32, finish: WallFinish) {
    let p = r.palette;
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), p.wall);
    match finish {
        WallFinish::Plain => {}
        WallFinish::Stone => stone::draw(r, w),
        WallFinish::Painted => painted::draw(r, w),
        WallFinish::Panelled => {
            if fine(r) {
                let stripes = (w / STRIPE).ceil() as u32;
                for k in 0..stripes {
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
                r.on_front(
                    0.0,
                    (x + PX_X, (x + 2.0 * PX_X).min(w)),
                    zs,
                    light(p.shell.dado),
                );
            }
            r.on_front(0.0, (0.0, w), (PANELLING, PANELLING + 0.1), p.shell.trim);
            r.on_front(
                0.0,
                (0.0, w),
                (PANELLING, PANELLING + PX_Z),
                light(p.shell.trim),
            );
        }
    }
}

/// Draws the base along the wall's foot, over everything that stands against it.
pub fn base(r: &mut Raster, w: f32, finish: WallFinish) {
    let p = r.palette;
    match finish {
        WallFinish::Plain => r.on_front(0.0, (0.0, w), (0.0, 0.1), dark(p.wall)),
        WallFinish::Stone => r.on_front(0.0, (0.0, w), (0.0, SKIRTING), dark(p.wall)),
        WallFinish::Painted => r.on_front(0.0, (0.0, w), (0.0, SKIRTING), p.shell.trim),
        WallFinish::Panelled => {
            r.on_front(0.0, (0.0, w), (0.0, SKIRTING), p.shell.trim);
            r.on_front(
                0.0,
                (0.0, w),
                (SKIRTING - PX_Z, SKIRTING),
                light(p.shell.trim),
            );
        }
    }
}
