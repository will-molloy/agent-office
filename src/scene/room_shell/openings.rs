//! What fills the back wall's openings.

use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::style::Openings;

/// How far a torch stands from its opening's edges, in tiles, and how high its cup is.
const TORCH_INSET: f32 = 0.2;
pub const CUP_Z: f32 = 1.62;

/// How many bars a window has.
const BARS: u32 = 6;

/// Where each torch's flame stands across the wall, in tiles, for the windows
/// whose left edges are `windows`.
pub fn torches(windows: &[f32], openings: Openings) -> Vec<f32> {
    match openings {
        Openings::Windows | Openings::Bars => Vec::new(),
        Openings::Torches => windows
            .iter()
            .flat_map(|&x| [x + TORCH_INSET, x + 1.6 - TORCH_INSET])
            .collect(),
    }
}

/// Draws what `openings` says at each of `layout`'s windows.
pub fn draw(r: &mut Raster, layout: &Layout, openings: Openings) {
    match openings {
        Openings::Windows => layout.windows.iter().for_each(|&x| window(r, x)),
        Openings::Bars => layout.windows.iter().for_each(|&x| {
            window(r, x);
            bars(r, x);
        }),
        Openings::Torches => {
            for &x in &layout.windows {
                banner(r, x, r.palette.accents.of(layout.camera.room));
            }
            torches(&layout.windows, openings)
                .iter()
                .for_each(|&x| sconce(r, x));
        }
    }
}

fn window(r: &mut Raster, x: f32) {
    let p = r.palette;
    r.on_front(0.0, (x - 0.06, x + 1.66), (1.2, 2.0), p.frame);
    r.on_front(0.0, (x, x + 1.6), (1.26, 1.94), p.glass);
    r.on_front(0.0, (x + 0.77, x + 0.83), (1.26, 1.94), p.frame);
    r.on_front(0.0, (x + 0.15, x + 0.4), (1.6, 1.88), light(p.glass));
}

/// Iron bars over the window at `x`, in front of its glass, with a crossbar.
fn bars(r: &mut Raster, x: f32) {
    let iron = r.palette.shell.iron;
    let (z0, z1) = (1.26, 1.94);
    for k in 0..BARS {
        let bx = x + (k as f32 + 0.5) * 1.6 / BARS as f32;
        r.cuboid((bx - 0.03, bx + 0.03), (0.0, 0.06), (z0, z1), iron);
    }
    r.cuboid((x, x + 1.6), (0.0, 0.07), (1.58, 1.64), iron);
}

/// A cloth hanging from a rod between the two torches of the opening at `x`.
fn banner(r: &mut Raster, x: f32, colour: (u8, u8, u8)) {
    let p = r.palette;
    let (left, right) = (x + 0.5, x + 1.1);
    r.on_front(0.0, (left - 0.1, right + 0.1), (1.9, 1.97), p.shell.iron);
    r.on_front(0.0, (left, right), (1.36, 1.9), colour);
    for (a, b) in [(left, left + 0.22), (right - 0.22, right)] {
        r.on_front(0.0, (a, b), (1.16, 1.36), colour);
    }
    r.on_front(0.0, (left, left + PX_X), (1.16, 1.9), dark(colour));
    r.on_front(0.0, (right - PX_X, right), (1.16, 1.9), dark(colour));
    r.on_front(0.0, (left, right), (1.9 - 2.0 * PX_Z, 1.9), light(colour));
    r.on_front(
        0.0,
        (x + 0.72, x + 0.88),
        (1.52, 1.72),
        light(light(colour)),
    );
}

/// An iron cup on a bracket, its flame standing at `x` above the cup.
fn sconce(r: &mut Raster, x: f32) {
    let p = r.palette;
    r.cuboid((x - 0.1, x + 0.1), (0.0, 0.08), (1.18, 1.24), p.shell.iron);
    r.cuboid(
        (x - 0.04, x + 0.04),
        (0.0, 0.06),
        (1.24, CUP_Z - 0.1),
        dark(p.wood),
    );
    r.cuboid(
        (x - 0.1, x + 0.1),
        (0.0, 0.1),
        (CUP_Z - 0.1, CUP_Z),
        p.shell.iron,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torches_stand_either_side_of_each_opening_and_windows_have_none() {
        let windows = [2.0, 6.0];

        let tenths: Vec<f32> = torches(&windows, Openings::Torches)
            .iter()
            .map(|x| (x * 10.0).round() / 10.0)
            .collect();

        assert_eq!(tenths, [2.2, 3.4, 6.2, 7.4]);
        assert!(torches(&windows, Openings::Windows).is_empty());
    }
}
