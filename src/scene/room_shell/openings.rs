//! What fills the back wall's openings.

use crate::scene::raster::{Raster, light};
use crate::scene::room_shell::style::Openings;

/// Draws what `openings` says at each window's left edge in `windows`.
pub fn draw(r: &mut Raster, windows: &[f32], openings: Openings) {
    let p = r.palette;
    for &x in windows {
        match openings {
            Openings::Windows => {
                r.on_front(0.0, (x - 0.06, x + 1.66), (1.2, 2.0), p.frame);
                r.on_front(0.0, (x, x + 1.6), (1.26, 1.94), p.glass);
                r.on_front(0.0, (x + 0.77, x + 0.83), (1.26, 1.94), p.frame);
                r.on_front(0.0, (x + 0.15, x + 0.4), (1.6, 1.88), light(p.glass));
            }
        }
    }
}
