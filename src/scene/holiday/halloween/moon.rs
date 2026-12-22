//! A full moon and a few stars in the night sky of each window.
//!
//! The sky is the night palette's glass. The moon hangs in the right pane, and
//! behind a window's bars, so the bars cut across it. An opening with no glass,
//! such as a banner between torches, has no moon and keeps its flames.

use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::openings::{self, Face};
use crate::scene::room_shell::style::Openings;

const MOON: Rgb = (246, 238, 190);
const STAR: Rgb = (236, 238, 255);

/// The moon's rows, top first, where `#` is bright and `o` is a crater.
const DISC: [&str; 6] = ["..##..", ".####.", "##o###", "####o#", ".####.", "..##.."];

/// Where the moon's top-left pixel is, in art pixels from the right pane's
/// left edge and down from its top.
const MOON_AT: (i32, i32) = (3, 1);

/// Where the stars are, in art pixels from the pane's left edge and down from
/// its top, for the left and the right pane.
const STARS: [&[(i32, i32)]; 2] = [&[(5, 1), (9, 5), (2, 6)], &[(10, 7), (1, 5)]];

/// Draws the sky's moon and stars in each of `layout`'s openings that has glass.
pub fn wall(r: &mut Raster, layout: &Layout) {
    let openings = layout.camera.theme.style.openings;
    if openings == Openings::Torches {
        return;
    }
    for &x in &layout.windows {
        let panes = openings::faces(x, openings);
        for (pane, stars) in panes.into_iter().zip(STARS) {
            for &at in stars {
                dot(r, pane, at, STAR);
            }
        }
        for (row, line) in DISC.iter().enumerate() {
            for (col, c) in line.chars().enumerate() {
                let at = (MOON_AT.0 + col as i32, MOON_AT.1 + row as i32);
                match c {
                    '#' => dot(r, panes[1], at, MOON),
                    'o' => dot(r, panes[1], at, dark(MOON)),
                    _ => {}
                }
            }
        }
        openings::in_front(r, x, openings);
    }
}

/// Fills the art pixel `(across, down)` pixels in from the top-left of `pane`.
fn dot(r: &mut Raster, ((x0, _), (_, z1)): Face, (across, down): (i32, i32), colour: Rgb) {
    let x = (x0 / PX_X).round() as i32 + across;
    let z = (z1 / PX_Z).round() as i32 - 1 - down;
    let (px, pz) = (x as f32 * PX_X, z as f32 * PX_Z);
    r.on_front(0.0, (px, px + PX_X), (pz, pz + PX_Z), colour);
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Dressing;
    use crate::scene::holiday::halloween::HOLIDAY;
    use crate::scene::render;
    use crate::scene::theme::THEMES;

    #[test]
    fn a_moon_shows_in_every_theme_with_glass_and_in_none_without() {
        let dressing = Dressing {
            holiday: &HOLIDAY,
            date: NaiveDate::from_ymd_opt(2026, 10, 31).unwrap(),
        };
        for theme in THEMES {
            let camera = Camera::new(Room::Department(Department::Dev), 2, 900, 600)
                .themed(theme)
                .dressed(Some(dressing));
            let layers = render::layers(&Layout::new(camera), None);
            let moon = layers
                .background
                .pixels()
                .filter(|p| (p.0[0], p.0[1], p.0[2]) == MOON)
                .count();

            let glass = theme.style.openings != Openings::Torches;
            assert_eq!(moon > 0, glass, "{}", theme.name);
        }
    }
}
