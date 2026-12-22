//! A torch's flame, which flickers through a few frames on the beat.
//!
//! The wall holds the torch's sconce, so the flame is a small picture drawn
//! over it, and only it changes from beat to beat.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::palette::Palette;
use crate::scene::room_shell::CUP_Z;

/// How many frames a flame flickers through.
pub const FRAMES: u8 = 4;

/// How far in front of the wall the flame stands, in tiles.
const AT: f32 = 0.05;

/// How tall the flame stands and how far its tip leans, in tiles, on each frame.
const HEIGHT: [f32; FRAMES as usize] = [0.36, 0.44, 0.32, 0.40];
const LEAN: [f32; FRAMES as usize] = [0.0, 0.04, -0.04, 0.02];

/// The flame on `frame`, anchored on the wall at the middle of its torch's cup.
pub fn sprite(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    let i = usize::from(frame % FRAMES);
    let (h, lean) = (HEIGHT[i], LEAN[i]);
    let [outer, mid, core] = palette.shell.fire;
    canvas(palette, scale, (0.2, CUP_Z + 0.6, 0.1), |r| {
        let z = CUP_Z;
        r.on_front(AT, (-0.09, 0.09), (z, z + h * 0.7), outer);
        r.on_front(AT, (lean - 0.05, lean + 0.05), (z + h * 0.7, z + h), outer);
        r.on_front(AT, (-0.06, 0.06), (z, z + h * 0.6), mid);
        r.on_front(
            AT,
            (lean * 0.5 - 0.03, lean * 0.5 + 0.03),
            (z + h * 0.6, z + h * 0.8),
            mid,
        );
        r.on_front(AT, (-0.03, 0.03), (z, z + h * 0.35), core);
    })
}
