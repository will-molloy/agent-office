//! Where a decoration hung along the top of the back wall sags between bows.
//!
//! A swag is a stretch of the wall's top edge that hangs `SAG` pixels in the
//! middle and is level at its two bows. Swags fill each run of wall between
//! openings and keep clear of them and of the wall's ends, so a decoration
//! built on them never meets a window, torch, banner or the wall's corner.
//!
//! Everything lies on the art pixel grid, so a decoration keeps its shape at
//! every zoom and stays put when the view pans.

use crate::scene::layout::Layout;
use crate::scene::room_shell::grain::PX_X;

/// How wide a swag is between two bows, in art pixels.
pub const SPAN: i32 = 16;

/// How far a swag hangs below its bows, at the deepest, in art pixels.
pub const SAG: i32 = 2;

/// The height of a swag's bows and of what hangs over an opening, in art
/// pixels above the floor. An opening's frame or banner rod reaches at most
/// one pixel below it.
pub const HANG: i32 = 25;

/// How far a swag keeps beyond an opening, and from the wall's ends, so a
/// bow is whole, in art pixels.
const OPENING_GAP: i32 = 5;
const END_GAP: i32 = 3;

/// How wide an opening is, in art pixels.
pub const OPENING: f32 = 25.6;

/// Each run of wall between openings, as the art pixels it spans from the
/// left. A run keeps `OPENING_GAP` pixels from each opening, so a decoration
/// that stays inside one never meets an opening or its torches.
pub fn runs(layout: &Layout) -> Vec<(i32, i32)> {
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

/// The art pixel of each bow along the wall of `layout`: as many swags as fit
/// in each run of wall between openings, centred in it.
pub fn bows(layout: &Layout) -> Vec<i32> {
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

/// How many art pixels a swag that starts at `start` hangs below its bows at
/// pixel `px`.
pub fn drop(px: i32, start: i32) -> i32 {
    let t = ((px - start) as f32 + 0.5) / SPAN as f32;
    (SAG as f32 * 4.0 * t * (1.0 - t)).round() as i32
}

/// The art pixel each swag starts at, for the wall of `layout`. The bow that
/// ends one run and the bow that starts the next belong to no swag.
pub fn swags(layout: &Layout) -> Vec<i32> {
    let bows = bows(layout);
    bows.windows(2)
        .filter(|w| w[1] - w[0] == SPAN)
        .map(|w| w[0])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;

    #[test]
    fn every_swag_hangs_clear_of_the_openings_and_the_walls_ends() {
        for room in Room::ALL {
            for (tier, (w, h)) in [(2, (900, 600)), (4, (900, 600)), (12, (1600, 900))] {
                let layout = Layout::new(Camera::new(room, tier, w, h));
                let width = (layout.camera.floor_w / PX_X).floor() as i32;
                let starts = swags(&layout);
                assert!(!starts.is_empty(), "{room:?} tier {tier}");
                for start in starts {
                    assert!(start >= END_GAP && start + SPAN <= width - END_GAP);
                    for &x in &layout.windows {
                        let (left, right) = (x / PX_X, x / PX_X + OPENING);
                        let apart = (start + SPAN) as f32 + OPENING_GAP as f32 <= left
                            || right + OPENING_GAP as f32 <= start as f32;
                        assert!(apart, "{room:?} tier {tier}: swag {start} at window {x}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_swag_is_level_at_its_bows_and_hangs_two_pixels_in_the_middle() {
        let drops: Vec<i32> = (0..SPAN).map(|px| drop(px, 0)).collect();

        assert_eq!(drops[0], 0);
        assert_eq!(drops[SPAN as usize - 1], 0);
        assert_eq!(drops[SPAN as usize / 2], 2);
        assert!(drops.windows(2).all(|w| (w[0] - w[1]).abs() <= 1));
    }
}
