//! Finding floor for decorations that agents don't use.
//!
//! A decoration stands only where it takes nothing from the room: clear of
//! every piece of furniture, every place an agent sits or stands, and the lane
//! walkers come in by.

use crate::scene::layout::idle::{CORNER_W, COUCH_L};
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

/// How far a rug reaches past its desk pair, with a little to spare, across
/// and front to back, in tiles.
const RUG_GAP: (f32, f32) = (0.4, 0.2);

/// Whether `foot` lies clear of every rug, under a desk pair or between the
/// couches of a couch set.
pub fn off_rugs(layout: &Layout, foot: &Tiles) -> bool {
    let apart = |other: Tiles| {
        foot.x1 <= other.x0 || other.x1 <= foot.x0 || foot.y1 <= other.y0 || other.y1 <= foot.y0
    };
    let desks = layout.desk_pairs.iter().map(|d| {
        let (gx, gy) = RUG_GAP;
        Tiles::new((d.x0 - gx, d.x1 + gx), (d.y0 - gy, d.y1 + gy))
    });
    let couches = layout
        .rugs
        .iter()
        .map(|&(x, y)| Tiles::new((x, x + CORNER_W), (y, y + COUCH_L)));
    desks.chain(couches).all(apart)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;

    fn square(x: f32, y: f32) -> Tiles {
        Tiles::new((x, x + 0.2), (y, y + 0.2))
    }

    #[test]
    fn a_desk_pair_rug_reaches_past_the_desks_and_chairs_it_lies_under() {
        let layout = Layout::new(Camera::new(Room::Department(Department::Dev), 2, 900, 600));
        let pair = layout.desk_pairs[0];
        let middle = ((pair.x0 + pair.x1) / 2.0, (pair.y0 + pair.y1) / 2.0);

        assert!(!off_rugs(&layout, &square(middle.0, middle.1)));
        assert!(!off_rugs(&layout, &square(pair.x1 + 0.2, middle.1)));
        assert!(off_rugs(&layout, &square(pair.x1 + 0.5, middle.1)));
    }

    #[test]
    fn a_couch_rug_fills_the_space_between_the_couches() {
        let layout = Layout::new(Camera::new(Room::Idle, 12, 1400, 900));
        let &(x, y) = layout.rugs.first().expect("a couch set");

        assert!(!off_rugs(
            &layout,
            &square(x + CORNER_W / 2.0, y + COUCH_L / 2.0)
        ));
        assert!(off_rugs(&layout, &square(x + CORNER_W + 0.1, y)));
    }
}
