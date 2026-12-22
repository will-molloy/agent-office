//! Snow falling past each window, a pixel a beat.

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::glow::{Glow, Kind, band};
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::Rgb;
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::style::Openings;

const FLAKE: Rgb = (244, 248, 255);

/// How many frames a flake takes to fall past the glass, which is as many
/// pixels tall as it is.
pub const FRAMES: u8 = 8;

/// The columns flakes fall in, in art pixels either side of the window's
/// middle, each with the frame it starts on. They stay clear of the mullion
/// and of the gaps a window's bars leave.
const FLAKES: [(i32, u8); 8] = [
    (-9, 0),
    (-8, 4),
    (-5, 2),
    (-4, 6),
    (4, 1),
    (5, 5),
    (8, 3),
    (9, 7),
];

/// The glass rows a flake falls through, top first, as art pixels up from the
/// floor of the top row. The row of a window's crossbar is left empty.
const TOP: i32 = 22;
const ROWS: i32 = 7;
const CROSSBAR: i32 = 3;

/// The window `x` tiles from the wall's left edge, snapped to the pixel grid.
fn middle(x: f32) -> f32 {
    ((x + 0.8) * 16.0).round() * PX_X
}

/// A glow of falling snow for each window that has glass.
pub fn glows(layout: &Layout) -> impl Iterator<Item = Glow> {
    let glass = match layout.camera.theme.style().openings {
        Openings::Windows | Openings::Bars => layout.windows.as_slice(),
        Openings::Torches => &[],
    };
    glass.iter().map(|&x| Glow {
        kind: Kind::Flakes,
        at: (middle(x), 0.0),
        front: 0.0,
    })
}

/// A window's snow on `frame`.
pub fn sprite(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    band(palette, scale, 0.8, (1.2, 2.0), |r| {
        for &(column, start) in &FLAKES {
            let row = (i32::from(start) + i32::from(frame)) % i32::from(FRAMES);
            if row >= ROWS || row == CROSSBAR {
                continue;
            }
            let x = column as f32 * PX_X;
            let z = (TOP - row) as f32 * PX_Z;
            r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), FLAKE);
        }
    })
}
