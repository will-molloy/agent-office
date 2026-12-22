//! A torch's flame, which flickers through a few frames on the beat.
//!
//! Each frame is a small pixel drawing, five art pixels wide. Its anchor is the
//! left edge of the middle column, on the cup's rim.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::Kind;
use crate::scene::palette::Palette;
use crate::scene::room_shell::grain::{PX_X, PX_Z};

/// The frames a flame flickers through, top row first. An outer, middle and
/// core pixel is an `o`, an `m` and a `c`.
#[rustfmt::skip]
const ART: [&[&str]; 4] = [
    &["..o..",
      ".ooo.",
      ".omo.",
      ".omo.",
      "omcmo",
      "omcmo",
      ".omo."],
    &["...o.",
      "..oo.",
      ".ooo.",
      ".omo.",
      ".omo.",
      "omcmo",
      "omcmo",
      ".omo."],
    &[".o...",
      ".oo..",
      ".omo.",
      "omcmo",
      "omcmo",
      ".omo."],
    &["..o..",
      ".....",
      "..o..",
      ".ooo.",
      ".omo.",
      "omcmo",
      "omcmo",
      ".omo."],
];

/// How many frames a flame flickers through.
pub const FRAMES: u8 = ART.len() as u8;

/// The most rows a frame has, which sets the picture's height.
const TALLEST: usize = 8;

/// A torch's flame, anchored on the middle of its cup's rim.
pub static KIND: Kind = Kind {
    name: "flame",
    frames: FRAMES,
    draw: sprite,
};

/// The flame on `frame`.
fn sprite(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    let art = ART[usize::from(frame % FRAMES)];
    let [outer, mid, core] = palette.shell.fire;
    let up = (TALLEST + 1) as f32 * PX_Z;
    canvas(palette, scale, (4.0 * PX_X, up, 0.0), |r| {
        for (row, line) in art.iter().enumerate() {
            let z = (art.len() - 1 - row) as f32 * PX_Z;
            for (col, c) in line.chars().enumerate() {
                let colour = match c {
                    'o' => outer,
                    'm' => mid,
                    'c' => core,
                    _ => continue,
                };
                let x = (col as f32 - 2.0) * PX_X;
                r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), colour);
            }
        }
    })
}
