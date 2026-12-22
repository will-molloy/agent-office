//! Finding floor for decorations that agents don't use.

use crate::scene::layout::{Layout, Tiles};

/// How far a decoration keeps from furniture, in tiles.
const FURNITURE_GAP: f32 = 0.1;

/// How far across and front to back it keeps from where an agent stands.
const PLACE_GAP: (f32, f32) = (0.45, 0.35);

/// How far from the front edge the walkers' lane begins, in tiles.
const LANE: f32 = 0.9;

/// Whether `foot` is on the floor and clear of every piece, every place
/// an agent sits or stands, and the lane walkers come in by.
pub fn clear(layout: &Layout, foot: &Tiles) -> bool {
    let camera = &layout.camera;
    let on_floor = foot.x0 >= 0.1
        && foot.x1 <= camera.floor_w - 0.1
        && foot.y0 >= 0.1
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

/// The nearest clear `w` by `d` box against the back wall, searched from
/// `end` along the first `reach` tiles.
pub fn along_back(layout: &Layout, (w, d): (f32, f32), end: End, reach: f32) -> Option<Tiles> {
    let floor_w = layout.camera.floor_w;
    let steps = (reach / 0.125) as u32;
    (0..steps)
        .map(|k| {
            let x = 0.15 + k as f32 * 0.125;
            match end {
                End::Left => (x, x + w),
                End::Right => (floor_w - x - w, floor_w - x),
            }
        })
        .map(|xs| Tiles::new(xs, (0.15, 0.15 + d)))
        .find(|foot| clear(layout, foot))
}
