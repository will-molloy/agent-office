//! A green garland swagged along the top of the back wall, with a red bow
//! at each pin and fairy lights that chase along it.

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::glow::{Glow, Kind, band};
use crate::scene::holiday::swag::{self, SPAN_PX};
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine};

const GREEN: Rgb = (46, 120, 66);
const BOW: Rgb = (200, 44, 48);

/// Where each fairy light hangs along a swag, in art pixels from its pin.
pub const BULBS: [i32; 4] = [4, 10, 14, 20];

/// The colours the lights cycle through.
pub const LIGHTS: [Rgb; 4] = [
    (236, 64, 64),
    (255, 214, 90),
    (96, 156, 255),
    (120, 232, 150),
];

/// Draws the garland's cord and a bow at each pin across a wall `w` tiles wide.
pub fn draw(r: &mut Raster, w: f32) {
    let swags = swag::layout(w);
    let fine = fine(r);
    swag::cord(r, swags, |i| match (fine, i % 3) {
        (true, 0) => light(GREEN),
        (true, 1) => dark(GREEN),
        _ => GREEN,
    });
    for pin in swag::pins(swags) {
        let x = (pin - 1) as f32 * PX_X;
        let (z0, z1) = swag::row(pin, swags.1);
        r.on_front(0.0, (x, x + 3.0 * PX_X), (z0 - PX_Z, z1), BOW);
        r.on_front(0.0, (x + PX_X, x + 2.0 * PX_X), (z0 - PX_Z, z0), dark(BOW));
    }
}

/// One glow of bulbs for each swag, centred on it.
pub fn glows(w: f32) -> impl Iterator<Item = Glow> {
    let swags = swag::layout(w);
    (0..swags.0).map(move |k| {
        let middle = swags.1 + k * SPAN_PX + SPAN_PX / 2;
        Glow {
            kind: Kind::Bulbs,
            at: (middle as f32 * PX_X, 0.0),
            front: 0.0,
        }
    })
}

/// One swag's fairy lights on `frame`, each hung below the cord and each
/// frame passing the colours one place along.
pub fn sprite(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    let half = SPAN_PX / 2;
    band(palette, scale, 0.8, (1.7, 2.2), |r| {
        for (i, &at) in BULBS.iter().enumerate() {
            let colour = LIGHTS[(i + usize::from(frame)) % LIGHTS.len()];
            let (z0, _) = swag::row(at, 0);
            let x = (at - half) as f32 * PX_X;
            r.on_front(0.0, (x, x + PX_X), (z0 - PX_Z, z0), colour);
        }
    })
}
