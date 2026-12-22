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
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z, fine};

const GREEN: Rgb = (44, 122, 66);
const BOW: Rgb = (208, 40, 48);

/// How wide a scallop is between two bows, in art pixels.
pub const SPAN: i32 = 16;

/// How far a scallop's lower edge hangs below its bows, at the deepest.
const SAG: f32 = 2.0;

/// The height of the garland's lower edge at a bow and over an opening, in
/// art pixels above the floor. An opening's frame or banner rod reaches at
/// most one pixel below it.
const HANG: i32 = 25;

/// How far the garland keeps beyond an opening, and from the wall's ends,
/// so a bow is whole, in art pixels.
const OPENING_GAP: i32 = 5;
const END_GAP: i32 = 3;

/// How wide an opening is, in art pixels.
const OPENING: f32 = 25.6;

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
const LOW: i32 = HANG - SAG as i32 - 1;

/// The bows' art pixels across the wall, in order, for each run of wall
/// between openings.
fn runs(layout: &Layout) -> Vec<(i32, i32)> {
    let wall = (layout.camera.floor_w / PX_X).floor() as i32;
    let mut edges: Vec<(i32, i32)> = layout
        .windows
        .iter()
        .map(|&x| {
            let left = (x / PX_X).floor() as i32 - OPENING_GAP;
            (left, (x / PX_X + OPENING).ceil() as i32 + OPENING_GAP)
        })
        .collect();
    edges.sort_unstable();
    let mut runs = Vec::new();
    let mut from = 0;
    for (left, right) in edges {
        runs.push((from, left));
        from = right;
    }
    runs.push((from, wall));
    runs
}

/// The art pixel each scallop starts at, for the wall of `layout`: as many as
/// fit in each run of wall between openings, centred in it.
fn bows(layout: &Layout) -> Vec<i32> {
    let mut bows = Vec::new();
    for (from, to) in runs(layout) {
        let room = to - from - 2 * END_GAP;
        let count = room.div_euclid(SPAN);
        if count < 1 {
            continue;
        }
        let first = from + (to - from - count * SPAN) / 2;
        bows.extend((0..=count).map(|k| first + k * SPAN));
    }
    bows
}

/// How many art pixels the lower edge hangs below its bows at pixel `px`,
/// when a scallop starts at `start`.
fn drop(px: i32, start: i32) -> i32 {
    let t = ((px - start) as f32 + 0.5) / SPAN as f32;
    (SAG * 4.0 * t * (1.0 - t)).round() as i32
}

/// The scallops' starting pixels, in pairs of a start and the next start, in
/// each run, without the bow that ends one run and the bow that starts the next.
fn scallops(layout: &Layout) -> Vec<i32> {
    let bows = bows(layout);
    bows.windows(2)
        .filter(|w| w[1] - w[0] == SPAN)
        .map(|w| w[0])
        .collect()
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;

    #[test]
    fn every_scallop_hangs_clear_of_the_openings_and_the_walls_ends() {
        for room in Room::ALL {
            for (tier, (w, h)) in [(2, (900, 600)), (4, (900, 600)), (12, (1600, 900))] {
                let layout = Layout::new(Camera::new(room, tier, w, h));
                let width = (layout.camera.floor_w / PX_X).floor() as i32;
                let starts = scallops(&layout);
                assert!(!starts.is_empty(), "{room:?} tier {tier}");
                for start in starts {
                    assert!(start >= END_GAP && start + SPAN <= width - END_GAP);
                    for &x in &layout.windows {
                        let (left, right) = (x / PX_X, x / PX_X + OPENING);
                        let apart = (start + SPAN) as f32 + OPENING_GAP as f32 <= left
                            || right + OPENING_GAP as f32 <= start as f32;
                        assert!(apart, "{room:?} tier {tier}: scallop {start} at window {x}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_scallop_is_flat_at_its_bows_and_hangs_two_pixels_in_the_middle() {
        let drops: Vec<i32> = (0..SPAN).map(|px| drop(px, 0)).collect();

        assert_eq!(drops[0], 0);
        assert_eq!(drops[SPAN as usize - 1], 0);
        assert_eq!(drops[SPAN as usize / 2], 2);
        assert!(drops.windows(2).all(|w| (w[0] - w[1]).abs() <= 1));
    }
}
