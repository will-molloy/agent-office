//! A garland of fairy lights hung along the top of the back wall.
//!
//! The garland is a green valance flush with the wall's top edge. Its lower
//! edge scallops between bows, and each scallop hangs three bulbs whose
//! colours chase along it on the beat.
//!
//! Everything lies on the art pixel grid, so the garland keeps its shape at
//! every zoom and stays put when the view pans. It never goes below the
//! height of a window or of a torch and banner, so it clears them, and it
//! hangs high above every prop.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::{Scale, WALL_Z};
use crate::scene::glow::{Glow, Kind};
use crate::scene::holiday::swag::{HANG, SAG, SPAN, bows, drop, swags as scallops};
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine};

const GREEN: Rgb = (44, 122, 66);
const BOW: Rgb = (208, 40, 48);

/// Where each bulb hangs along a scallop, in art pixels from its bow.
const BULBS: [i32; 3] = [4, 8, 12];

/// The colours the bulbs cycle through, one place along each beat.
pub const LIGHTS: [Rgb; 4] = [
    (240, 64, 64),
    (255, 218, 96),
    (98, 160, 255),
    (118, 232, 150),
];

/// How many frames the bulbs' cycle has.
const FRAMES: u8 = LIGHTS.len() as u8;

/// The bulbs of one scallop, anchored on the middle of its bows at the
/// lowest height a bulb hangs at.
pub static BULBS_KIND: Kind = Kind {
    name: "bulbs",
    frames: FRAMES,
    draw: bulbs,
};

/// The lowest art pixel row a bulb hangs in, which is where its glow is anchored.
const LOW: i32 = HANG - SAG - 1;

/// Draws the valance across the wall `layout`'s room has, with a bow at each
/// end of every scallop.
pub fn wall(r: &mut Raster, layout: &Layout) {
    let width = (layout.camera.floor_w / PX_X).floor() as i32;
    let scallops = scallops(layout);
    let fine = fine(r);
    for px in 0..width {
        let start = scallops
            .iter()
            .copied()
            .find(|&s| (s..s + SPAN).contains(&px));
        let low = HANG - start.map_or(0, |s| drop(px, s));
        let x = px as f32 * PX_X;
        let tone = match (fine, px % 3) {
            (true, 0) => light(GREEN),
            (true, 1) => dark(GREEN),
            _ => GREEN,
        };
        r.on_front(0.0, (x, x + PX_X), (low as f32 * PX_Z, WALL_Z), tone);
        if start.is_some() && low < HANG {
            let (z0, z1) = (low as f32 * PX_Z, (low + 1) as f32 * PX_Z);
            r.on_front(0.0, (x, x + PX_X), (z0, z1), dark(GREEN));
        }
    }
    for bow in bows(layout) {
        draw_bow(r, bow);
    }
}

/// A red bow whose knot is at art pixel `px` across the wall: two loops, a
/// knot and two tails, hanging from the top rows of the garland.
fn draw_bow(r: &mut Raster, px: i32) {
    let fill = |r: &mut Raster, (x0, x1): (i32, i32), z: i32, colour: Rgb| {
        let xs = (x0 as f32 * PX_X, x1 as f32 * PX_X);
        r.on_front(0.0, xs, (z as f32 * PX_Z, (z + 1) as f32 * PX_Z), colour);
    };
    fill(r, (px - 2, px + 3), HANG, BOW);
    fill(r, (px, px + 1), HANG, dark(BOW));
    fill(r, (px - 1, px + 2), HANG - 1, BOW);
    fill(r, (px, px + 1), HANG - 1, dark(BOW));
    fill(r, (px - 1, px), HANG - 2, dark(BOW));
    fill(r, (px + 1, px + 2), HANG - 2, dark(BOW));
}

/// One glow of bulbs for each scallop of the garland, centred on it.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    scallops(layout)
        .into_iter()
        .map(|start| {
            let middle = (start + SPAN / 2) as f32 * PX_X;
            Glow {
                kind: &BULBS_KIND,
                at: (middle, 0.0, LOW as f32 * PX_Z),
                front: 0.0,
            }
        })
        .collect()
}

/// One scallop's bulbs on `frame`, each hung under the lower edge and each
/// frame passing the colours one place along.
fn bulbs(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    canvas(palette, scale, (1.0, 5.0 * PX_Z, 0.1), |r| {
        for (i, &at) in BULBS.iter().enumerate() {
            let colour = LIGHTS[(i + usize::from(frame)) % LIGHTS.len()];
            let hang = HANG - drop(at, 0) - 1;
            let x = (at - SPAN / 2) as f32 * PX_X;
            let z = (hang - LOW) as f32 * PX_Z;
            r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), colour);
        }
    })
}
