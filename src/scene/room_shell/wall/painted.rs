//! A poured concrete wall in panels, painted over its lower part.

use crate::scene::camera::WALL_Z;
use crate::scene::raster::{Raster, Rgb, blend, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine, hash};

/// A panel's width, and how high the paint reaches, in art pixels.
const PANEL: i32 = 32;
const PAINT: i32 = 14;

/// The plinth's height, in art pixels.
const PLINTH: i32 = 2;

/// Where a panel's two tie holes are, across it and up the wall, in art pixels.
const HOLES: [(i32, i32); 4] = [(8, 20), (24, 20), (8, 24), (24, 24)];

/// Draws the wall `w` tiles wide, from the floor to its top: concrete panels
/// with a joint between each pair, tie holes and specks, and paint below a
/// dark line, with scuffs near its foot. The wall's top edge is lit.
pub fn body(r: &mut Raster, w: f32) {
    let p = r.palette;
    let (concrete, joint) = (p.wall, p.shell.wall_alt);
    let paint = p.shell.dado;
    let fine = fine(r);
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), concrete);
    r.on_front(0.0, (0.0, w), (0.0, PAINT as f32 * PX_Z), paint);
    let top = (PAINT as f32 * PX_Z, (PAINT + 2) as f32 * PX_Z);
    r.on_front(0.0, (0.0, w), top, p.shell.trim);
    r.on_front(0.0, (0.0, w), (top.1, top.1 + PX_Z), light(concrete));
    r.on_front(0.0, (0.0, w), (top.0 - PX_Z, top.0), light(paint));
    if fine {
        let panels = (w / PX_X / PANEL as f32).ceil() as i32;
        for k in 0..panels {
            let x = k * PANEL;
            fill(
                r,
                w,
                (x, x + 1),
                (PAINT + 2, (WALL_Z / PX_Z) as i32 + 1),
                joint,
            );
            fill(r, w, (x, x + 1), (0, PAINT - 1), dark(paint));
            for (i, &(hx, hz)) in HOLES.iter().enumerate() {
                if !hash(k, i as i32).is_multiple_of(3) {
                    fill(r, w, (x + hx, x + hx + 2), (hz, hz + 1), dark(concrete));
                    fill(r, w, (x + hx, x + hx + 2), (hz - 1, hz), light(concrete));
                }
            }
            for n in 0..6 {
                let h = hash(k, 10 + n);
                let hx = x + 2 + (h % 28) as i32;
                let hz = PAINT + 3 + ((h >> 8) % 10) as i32;
                let colour = match (h >> 16) % 2 {
                    0 => blend(concrete, joint, 3),
                    _ => light(concrete),
                };
                fill(r, w, (hx, hx + 1), (hz, hz + 1), colour);
            }
            for n in 0..4 {
                let h = hash(k, 20 + n);
                let hx = x + 2 + (h % 28) as i32;
                let hz = 1 + ((h >> 8) % (PAINT as u32 - 3)) as i32;
                fill(r, w, (hx, hx + 2), (hz, hz + 1), light(paint));
            }
        }
    }
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(concrete));
}

/// Fills `xs` by `zs`, in art pixels along the wall and up from the floor,
/// where the wall is `w` tiles wide.
fn fill(r: &mut Raster, w: f32, (x0, x1): (i32, i32), (z0, z1): (i32, i32), colour: Rgb) {
    let xs = (x0 as f32 * PX_X, (x1 as f32 * PX_X).min(w));
    if xs.0 < xs.1 {
        r.on_front(0.0, xs, (z0 as f32 * PX_Z, z1 as f32 * PX_Z), colour);
    }
}

/// Draws the plinth along the wall's foot, a dark strip with a lit top edge.
pub fn base(r: &mut Raster, w: f32) {
    let paint = r.palette.shell.dado;
    let height = PLINTH as f32 * PX_Z;
    r.on_front(0.0, (0.0, w), (0.0, height), dark(dark(paint)));
    r.on_front(
        0.0,
        (0.0, w),
        (height - PX_Z, height),
        blend(paint, dark(paint), 5),
    );
}
