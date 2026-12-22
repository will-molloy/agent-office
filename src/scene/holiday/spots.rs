//! Finding floor for decorations that agents don't use.
//!
//! A decoration stands only where it takes nothing from the room: clear of
//! every piece of furniture, every place an agent sits or stands, and the lane
//! walkers come in by.

use crate::scene::layout::{Layout, Tiles, WALL_ALONG};

/// How far a decoration keeps from furniture, in tiles.
const FURNITURE_GAP: f32 = 0.1;

/// How far across and front to back it keeps from where an agent stands.
const PLACE_GAP: (f32, f32) = (0.45, 0.35);

/// How far from the front edge the walkers' lane begins, in tiles.
const LANE: f32 = 0.9;

/// How far in from the side walls it stands, in tiles.
const SIDE_GAP: f32 = 0.15;

/// The height above which a decoration is seen against a window, in tiles.
const SILL: f32 = 1.15;

/// How far a tall decoration keeps from a window's glass, and how wide the
/// glass is, in tiles.
const WINDOW_GAP: f32 = 0.2;
const WINDOW_W: f32 = 1.6;

/// The step the search along the wall takes, in tiles.
const STEP: f32 = 0.125;

/// Whether `foot` is on the floor and clear of every piece, every place an
/// agent sits or stands, and the lane walkers come in by.
pub fn clear(layout: &Layout, foot: &Tiles) -> bool {
    let camera = &layout.camera;
    let on_floor = foot.x0 >= SIDE_GAP
        && foot.x1 <= camera.floor_w - SIDE_GAP
        && foot.y0 >= WALL_ALONG
        && foot.y1 <= camera.depth - LANE;
    let apart = |other: &Tiles, (gx, gy): (f32, f32)| {
        foot.x1 + gx <= other.x0
            || other.x1 + gx <= foot.x0
            || foot.y1 + gy <= other.y0
            || other.y1 + gy <= foot.y0
    };
    let at = |x: f32, y: f32| Tiles::new((x, x), (y, y));
    let spots = layout
        .places
        .iter()
        .chain(&layout.props)
        .map(|p| at(p.x, p.y))
        .chain(layout.stations.iter().map(|&(_, (x, y))| at(x, y)));
    on_floor
        && layout
            .pieces
            .iter()
            .all(|p| apart(&p.foot, (FURNITURE_GAP, FURNITURE_GAP)))
        && spots.into_iter().all(|s| apart(&s, PLACE_GAP))
}

/// Which end of the back wall to search from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Left,
    Right,
}

/// The nearest clear box `size` across and deep, `height` tall, against the
/// back wall, searched from `end` along the first `reach` tiles. A box tall
/// enough to hide the lower part of a window stays beside the windows.
pub fn along_back(
    layout: &Layout,
    (w, d): (f32, f32),
    height: f32,
    end: End,
    reach: f32,
) -> Option<Tiles> {
    let floor_w = layout.camera.floor_w;
    let windows = |xs: (f32, f32)| {
        layout.windows.iter().any(|&x| {
            let (from, to) = (x - WINDOW_GAP, x + WINDOW_W + WINDOW_GAP);
            height > SILL && xs.0 < to && from < xs.1
        })
    };
    let steps = (reach / STEP) as u32;
    (0..steps)
        .map(|k| {
            let x = SIDE_GAP + k as f32 * STEP;
            match end {
                End::Left => (x, x + w),
                End::Right => (floor_w - x - w, floor_w - x),
            }
        })
        .filter(|&xs| !windows(xs))
        .map(|xs| Tiles::new(xs, (WALL_ALONG, WALL_ALONG + d)))
        .find(|foot| clear(layout, foot))
}
