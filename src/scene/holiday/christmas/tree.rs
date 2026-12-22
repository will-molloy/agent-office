//! A Christmas tree with presents, and its twinkling lights.
//!
//! The tree stands in the Idle room, in the first clear spot along the back
//! wall that is beside the windows.

use crate::domain::room::Room;
use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::{Glow, Kind};
use crate::scene::holiday::Decor;
use crate::scene::holiday::christmas::garland::LIGHTS;
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::layout::{Furniture, Layout, Piece};
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const LEAF: Rgb = (38, 128, 66);
const TUB: Rgb = (176, 52, 52);
const GOLD: Rgb = (250, 214, 92);
const SILVER: Rgb = (214, 220, 232);

pub static TREE: Decor = Decor {
    name: "christmas-tree",
    draw,
};

/// The tree's lights, anchored on the foot's middle.
static LIGHTS_KIND: Kind = Kind {
    name: "tree-lights",
    frames: LIGHTS.len() as u8,
    draw: lights,
};

/// The tree's size with its presents, across and front to back, and its
/// height with the star, in tiles.
const SIZE: (f32, f32) = (1.3, 0.55);
const HEIGHT: f32 = 1.45;

/// How far the tree's middle stands from the foot's back edge.
const MIDDLE_Y: f32 = 0.2;

/// How far along the back wall the search for a clear spot reaches, in tiles.
const REACH: f32 = 6.0;

/// Each bough's top, bottom and half width at the bottom, in tiles, lowest first.
const BOUGHS: [(f32, f32, f32); 3] = [(0.58, 0.14, 0.4), (0.92, 0.42, 0.32), (1.28, 0.76, 0.24)];

/// Where the lights hang, as tiles from the tree's middle and up.
const LIGHT_SPOTS: [(f32, f32); 9] = [
    (-0.25, 0.25),
    (0.0, 0.21),
    (0.26, 0.27),
    (-0.15, 0.52),
    (0.15, 0.56),
    (-0.1, 0.83),
    (0.1, 0.88),
    (0.0, 1.05),
    (-0.04, 1.2),
];

/// Where the baubles hang, with whether each is gold.
const BAUBLES: [(f32, f32, bool); 6] = [
    (-0.2, 0.33, false),
    (0.18, 0.36, true),
    (-0.1, 0.64, true),
    (0.12, 0.68, false),
    (0.04, 0.95, false),
    (-0.07, 1.0, true),
];

/// The tree in the Idle room's first clear spot along the back wall, from the
/// right end first.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    if layout.camera.room != Room::Idle {
        return Vec::new();
    }
    let ends = [End::Right, End::Left];
    let found = ends
        .into_iter()
        .find_map(|end| along_back(layout, SIZE, HEIGHT, end, REACH));
    let at = |foot: crate::scene::layout::Tiles| ((foot.x0 + foot.x1) / 2.0, foot.y0 + MIDDLE_Y);
    let piece = |foot| Piece::new(Furniture::Decor(TREE), at(foot), foot);
    found.map(piece).into_iter().collect()
}

/// The glow of the lights on each tree in `layout`.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let trees = layout
        .pieces
        .iter()
        .filter(|p| p.furniture == Furniture::Decor(TREE));
    trees
        .map(|piece| Glow {
            kind: &LIGHTS_KIND,
            at: (piece.at.0, piece.at.1, 0.0),
            front: (piece.foot.y1 * 16.0).round() / 16.0,
        })
        .collect()
}

/// Draws the tree standing at `piece`'s middle, with its presents.
fn draw(r: &mut Raster, piece: &Piece) {
    let (cx, cy) = piece.at;
    r.cuboid(
        (cx - 0.16, cx + 0.16),
        (cy - 0.1, cy + 0.1),
        (0.0, 0.13),
        TUB,
    );
    for (top, bottom, half) in BOUGHS {
        let apex = (cx, cy, top);
        let left = [apex, apex, (cx, cy, bottom), (cx - half, cy, bottom)];
        r.quad(left, light(LEAF));
        let right = [apex, apex, (cx + half, cy, bottom), (cx, cy, bottom)];
        r.quad(right, dark(LEAF));
    }
    r.on_front(cy, (cx - 0.04, cx + 0.04), (1.28, 1.42), GOLD);
    r.on_front(cy, (cx - 0.08, cx + 0.08), (1.32, 1.37), GOLD);
    for (dx, z, gold) in BAUBLES {
        let x = cx + dx;
        let colour = if gold { GOLD } else { TUB };
        r.on_front(cy + 0.01, (x, x + PX_X), (z, z + PX_Z), colour);
    }
    let boxes = [
        ((-0.55, -0.3), (0.12, 0.34), 0.2, (TUB, GOLD)),
        ((0.3, 0.53), (0.1, 0.3), 0.14, ((70, 110, 200), SILVER)),
        ((0.1, 0.26), (0.22, 0.36), 0.1, ((60, 150, 90), TUB)),
    ];
    for ((x0, x1), (y0, y1), height, colours) in boxes {
        present(r, (cx + x0, cx + x1), (cy + y0, cy + y1), height, colours);
    }
}

/// A box with a ribbon down its front and across its lid.
fn present(
    r: &mut Raster,
    xs: (f32, f32),
    ys: (f32, f32),
    height: f32,
    (colour, ribbon): (Rgb, Rgb),
) {
    r.cuboid(xs, ys, (0.0, height), colour);
    let middle = (xs.0 + xs.1) / 2.0;
    let band = (middle - 0.025, middle + 0.025);
    r.on_front(ys.1, band, (0.0, height), ribbon);
    r.flat(band, ys, height, ribbon);
}

/// The tree's lights on `frame`, each frame passing the colours one place along.
fn lights(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    canvas(palette, scale, (0.5, 1.5, 0.1), |r| {
        for (i, &(dx, z)) in LIGHT_SPOTS.iter().enumerate() {
            let colour = LIGHTS[(i + usize::from(frame)) % LIGHTS.len()];
            r.on_front(0.02, (dx, dx + PX_X), (z, z + PX_Z), colour);
        }
    })
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Dressing;
    use crate::scene::holiday::christmas::HOLIDAY;

    fn rooms(room: Room, size: (u32, u32)) -> (Layout, Layout) {
        let date = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let dressing = Dressing {
            holiday: &HOLIDAY,
            date,
        };
        let bare = Layout::new(Camera::new(room, 2, size.0, size.1));
        let dressed = Layout::new(bare.camera.dressed(Some(dressing)));
        (bare, dressed)
    }

    #[test]
    fn the_idle_room_has_one_tree_beside_the_windows_and_no_other_room_has_any() {
        for room in Room::ALL {
            for size in [(900, 600), (1400, 700), (592, 288)] {
                let (bare, dressed) = rooms(room, size);
                let trees: Vec<&Piece> = dressed.pieces[bare.pieces.len()..].iter().collect();
                let glows = glows(&dressed);

                assert!(trees.len() <= 1, "{room:?} {size:?}");
                assert_eq!(glows.len(), trees.len());
                assert!(room == Room::Idle || trees.is_empty(), "{room:?}");
                for tree in trees {
                    let foot = tree.foot;
                    for &x in &dressed.windows {
                        assert!(foot.x1 <= x || x + 1.6 <= foot.x0, "{room:?} {size:?}");
                    }
                }
            }
        }
        let (_, idle) = rooms(Room::Idle, (900, 600));
        assert_eq!(glows(&idle).len(), 1);
    }
}
