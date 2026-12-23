//! A torch's flame, which flickers through a few frames on the beat.
//!
//! Each frame is a small pixel drawing, five art pixels wide. Its anchor is the
//! left edge of the middle column, on the cup's rim.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::Kind;
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::theme::Theme;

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

/// A torch's flame.
pub static FLAME: Kind = Kind::new("torch: flame", ART.len() as u8, sprite);

/// The most rows a frame has, which sets the picture's height.
const TALLEST: usize = 8;

/// The flame on `frame`.
fn sprite(theme: &Theme, scale: Scale, frame: u8) -> Sprite {
    let art = ART[usize::from(frame)];
    let [outer, mid, core] = theme.palette.shell.fire;
    let up = (TALLEST + 1) as f32 * PX_Z;
    canvas(theme, scale, (4.0 * PX_X, up, 0.0), |r| {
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
