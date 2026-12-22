//! The year being rung in, in gold on a night sky, in one opening of the back
//! wall.
//!
//! The first opening of the wall shows it, in whatever way the room's openings
//! have room for. A window shows two digits in each pane, a barred window
//! shows them in front of its bars, and a banner turns into a sign with the
//! two digits over the other two.

use crate::scene::layout::Layout;
use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::openings::{self, Face};

use super::digits;

const SKY: Rgb = (14, 20, 54);
const GOLD: Rgb = (250, 206, 72);

/// Draws `year` over the first opening of `layout`'s back wall, if it has one.
pub fn draw(r: &mut Raster, layout: &Layout, year: u16) {
    let Some(&x) = layout.windows.first() else {
        return;
    };
    let openings = layout.camera.theme.style.openings;
    let text = format!("{:04}", year % 10_000);
    let faces = openings::faces(x, openings);
    for &(xs, zs) in &faces {
        r.on_front(0.0, xs, zs, SKY);
    }
    openings::in_front(r, x, openings);
    for (face, digits) in faces.into_iter().zip(text.as_bytes().chunks(2)) {
        let digits = std::str::from_utf8(digits).expect("digits are ASCII");
        show(r, face, digits);
    }
}

/// Draws `digits` in the middle of `face`.
fn show(r: &mut Raster, (xs, zs): Face, digits: &str) {
    let left = ((xs.0 + xs.1) / 2.0 / PX_X - digits::width(digits) as f32 / 2.0).round();
    let top = ((zs.0 + zs.1) / 2.0 / PX_Z + digits::HEIGHT as f32 / 2.0).round();
    for (col, row) in digits::pixels(digits) {
        let (x, z) = ((left + col as f32) * PX_X, (top - row as f32 - 1.0) * PX_Z);
        r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), GOLD);
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Dressing;
    use crate::scene::holiday::new_year::HOLIDAY;
    use crate::scene::render::{compose, layers};
    use crate::scene::theme::THEMES;

    #[test]
    fn every_room_of_every_theme_shows_the_year_inside_its_first_opening() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let dressing = Dressing {
            holiday: &HOLIDAY,
            date,
        };
        let lit: usize = ["20", "27"].iter().map(|d| digits::pixels(d).len()).sum();
        for theme in THEMES {
            for room in Room::ALL {
                for (w, h) in [(900, 600), (592, 288), (1400, 500)] {
                    let camera = Camera::new(room, 2, w, h)
                        .themed(theme)
                        .dressed(Some(dressing));
                    let layout = Layout::new(camera);
                    let layers = layers(&layout, None);
                    let image = compose(&layers, &camera, &[], &[], (&[], 0));
                    let x = layout.windows[0];
                    let (from, _) = camera.pixel_at((x, 0.0, 0.0));
                    let (to, _) = camera.pixel_at((x + 1.6, 0.0, 0.0));
                    let [r, g, b] = GOLD.into();
                    let gold: Vec<i64> = image
                        .enumerate_pixels()
                        .filter(|(.., p)| p.0 == [r, g, b, 255])
                        .map(|(px, ..)| i64::from(px))
                        .collect();

                    let what = format!("{} {room:?} {w}x{h}", theme.name);
                    assert!(gold.len() >= lit, "{what}: {} gold pixels", gold.len());
                    assert!(gold.iter().all(|px| (from..=to).contains(px)), "{what}");
                }
            }
        }
    }
}
