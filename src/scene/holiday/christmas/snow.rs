//! Snow falling past each window, a pixel a beat.
//!
//! Only an opening with glass has snow, which the theme's style says. A
//! window behind bars has flakes that fall between the bars and disappear
//! behind the crossbar, and an opening filled with torches and a banner has
//! none.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::style::Openings;

const FLAKE: Rgb = (246, 250, 255);

/// How many frames a flake takes to fall past the glass and out of sight,
/// which is one more than the glass has rows.
const FRAMES: u8 = 8;

/// The window's width, and how many bars a window behind bars has, which
/// leave a gap between each pair for a flake to fall through.
const WIDTH: f32 = 25.6;
const GAPS: i32 = 6;

/// The frame each column of flakes starts on, which spreads them out.
const STARTS: [u8; GAPS as usize] = [0, 5, 2, 7, 4, 1];

/// The rows of glass a flake falls through, as the art pixel up from the
/// floor of the top row, and how many there are.
const TOP: i32 = 22;
const ROWS: i32 = 7;

/// The rows a flake hides behind the crossbar of a window with bars.
const BEHIND_BAR: [i32; 2] = [3, 4];

/// Snow past an open window, anchored on the middle of the window at the
/// glass's lowest row.
static OPEN: Kind = Kind {
    name: "snow",
    frames: FRAMES,
    draw: open,
};

/// Snow past a window behind bars.
static BARRED: Kind = Kind {
    name: "snow-behind-bars",
    frames: FRAMES,
    draw: barred,
};

/// The lowest row a flake shows in, where the snow's glow is anchored, in
/// art pixels up from the floor.
const LOW: i32 = TOP - ROWS + 1;

/// A glow of falling snow for each window that has glass.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let kind = match layout.camera.theme.style.openings {
        Openings::Windows => &OPEN,
        Openings::Bars => &BARRED,
        Openings::Torches => return Vec::new(),
    };
    let glow = |&x: &f32| Glow {
        kind,
        at: (x + WIDTH / 2.0 * PX_X, 0.0, LOW as f32 * PX_Z),
        front: 0.0,
    };
    layout.windows.iter().map(glow).collect()
}

fn open(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    flakes(palette, scale, frame, &[])
}

fn barred(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    flakes(palette, scale, frame, &BEHIND_BAR)
}

/// A window's flakes on `frame`, one in each gap between the bars, none in
/// the rows `hidden`.
fn flakes(palette: &Palette, scale: Scale, frame: u8, hidden: &[i32]) -> Sprite {
    canvas(
        palette,
        scale,
        (1.0, ROWS as f32 * PX_Z, 0.1),
        |r: &mut Raster| {
            for (column, &start) in STARTS.iter().enumerate() {
                // The middle of the gap between two bars, a flake wide.
                let across = (column as i32 + 1) as f32 * WIDTH / (GAPS + 1) as f32 - 0.5;
                let x = (across - WIDTH / 2.0) * PX_X;
                for lag in [0, FRAMES / 2] {
                    let on = i32::from(start + lag + frame);
                    let row = on % i32::from(FRAMES);
                    if row >= ROWS || hidden.contains(&row) {
                        continue;
                    }
                    let z = (TOP - row - LOW) as f32 * PX_Z;
                    r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), FLAKE);
                }
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;
    use crate::scene::glow::BEATS;
    use crate::scene::holiday::Dressing;
    use crate::scene::holiday::christmas::HOLIDAY;
    use crate::scene::raster::light;
    use crate::scene::render::{compose, layers};
    use crate::scene::theme::THEMES;

    fn christmas() -> Option<Dressing> {
        let date = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        Some(Dressing {
            holiday: &HOLIDAY,
            date,
        })
    }

    #[test]
    fn flakes_show_only_on_glass_and_never_over_a_frame_or_a_bar() {
        let dev = Room::Department(Department::Dev);
        let mut falling = 0;
        for theme in THEMES {
            for (w, h) in [(900, 600), (592, 288), (1400, 500), (360, 480)] {
                let camera = Camera::new(dev, 2, w, h).themed(theme).dressed(christmas());
                let layout = Layout::new(camera);
                let snow = |g: &&Glow| g.kind.name.starts_with("snow");
                let (snowing, others): (Vec<Glow>, Vec<Glow>) =
                    layout.glows.iter().partition(|g| snow(g));
                let layers = layers(&layout, None);
                let palette = camera.palette();
                let glass = [palette.glass, light(palette.glass)].map(|(r, g, b)| [r, g, b, 255]);
                for beat in 0..BEATS {
                    let drawn = compose(&layers, &camera, &[], &[], (&layout.glows, beat));
                    let bare = compose(&layers, &camera, &[], &[], (&others, beat));
                    for (x, y, pixel) in drawn.enumerate_pixels() {
                        let behind = *bare.get_pixel(x, y);
                        if *pixel != behind {
                            let (r, g, b) = FLAKE;
                            let what = format!("{} {w}x{h} beat {beat} ({x}, {y})", theme.name);
                            assert_eq!(pixel.0, [r, g, b, 255], "{what}");
                            assert!(glass.contains(&behind.0), "{what}: over {:?}", behind.0);
                            falling += 1;
                        }
                    }
                }
                assert_eq!(
                    snowing.is_empty(),
                    theme.style.openings == Openings::Torches
                );
            }
        }
        assert!(falling > 0);
    }
}
