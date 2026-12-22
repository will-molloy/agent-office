//! A small Christmas tree with presents, and its twinkling lights.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::{Glow, Kind};
use crate::scene::holiday::christmas::garland::LIGHTS;
use crate::scene::holiday::decor::Decor;
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::layout::{Furniture, Layout, Piece};
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const LEAF: Rgb = (44, 124, 66);
const TUB: Rgb = (176, 52, 52);
const GOLD: Rgb = (250, 214, 92);
const SILVER: Rgb = (214, 220, 232);

/// The tree's size with its presents, across and front to back, in tiles.
const SIZE: (f32, f32) = (1.3, 0.55);

/// How far the tree's middle stands from the foot's back edge.
const MIDDLE_Y: f32 = 0.2;

/// How far along the back wall the search for a clear corner reaches, in tiles.
const REACH: f32 = 4.0;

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

/// The tree in the first clear corner of the back wall, the right one first.
pub fn piece(layout: &Layout) -> Option<Piece> {
    let found = [End::Right, End::Left]
        .into_iter()
        .find_map(|end| along_back(layout, SIZE, end, REACH))?;
    let middle = (found.x0 + found.x1) / 2.0;
    let at = (middle, found.y0 + MIDDLE_Y);
    Some(Piece::new(Furniture::Decor(Decor::Tree), at, found))
}

/// Draws the tree standing at `piece`'s middle, with its presents.
pub fn draw(r: &mut Raster, piece: &Piece) {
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
        let (x, z) = (cx + dx, z);
        let colour = if gold { GOLD } else { TUB };
        r.on_front(cy + 0.01, (x, x + PX_X), (z, z + PX_Z), colour);
    }
    present(
        r,
        (cx - 0.55, cx - 0.3),
        (cy + 0.12, cy + 0.34),
        0.2,
        (TUB, GOLD),
    );
    present(
        r,
        (cx + 0.3, cx + 0.53),
        (cy + 0.1, cy + 0.3),
        0.14,
        ((70, 110, 200), SILVER),
    );
    present(
        r,
        (cx + 0.1, cx + 0.26),
        (cy + 0.22, cy + 0.36),
        0.1,
        ((60, 150, 90), TUB),
    );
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
    r.on_front(
        ys.1,
        (middle - 0.025, middle + 0.025),
        (0.0, height),
        ribbon,
    );
    r.flat((middle - 0.025, middle + 0.025), ys, height, ribbon);
}

/// The glow of the lights on `piece`, a tree.
pub fn glow(piece: &Piece) -> impl Iterator<Item = Glow> {
    let front = (piece.foot.y1 * 16.0).round() / 16.0;
    std::iter::once(Glow {
        kind: Kind::TreeLights,
        at: piece.at,
        front,
    })
}

/// The tree's lights on `frame`, each frame passing the colours one place along.
pub fn lights(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    canvas(palette, scale, (0.5, 1.5, 0.1), |r| {
        for (i, &(dx, z)) in LIGHT_SPOTS.iter().enumerate() {
            let colour = LIGHTS[(i + usize::from(frame)) % LIGHTS.len()];
            r.on_front(0.02, (dx, dx + PX_X), (z, z + PX_Z), colour);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Holiday;

    #[test]
    fn the_tree_stands_clear_of_the_furniture_and_every_place() {
        for tier in [2, 4, 12, 40] {
            for (w, h) in [(640, 400), (360, 480), (960, 600)] {
                let camera = Camera::new(Room::Idle, tier, w, h).dressed(Some(Holiday::Christmas));
                let layout = Layout::new(camera);
                let trees: Vec<&Piece> = layout
                    .pieces
                    .iter()
                    .filter(|p| p.furniture == Furniture::Decor(Decor::Tree))
                    .collect();

                assert_eq!(trees.len(), 1, "tier {tier} at {w}x{h}");
                let foot = trees[0].foot;
                let others = layout
                    .pieces
                    .iter()
                    .filter(|p| p.furniture != trees[0].furniture);
                for piece in others {
                    let f = piece.foot;
                    let apart =
                        foot.x1 <= f.x0 || f.x1 <= foot.x0 || foot.y1 <= f.y0 || f.y1 <= foot.y0;
                    assert!(apart, "tier {tier} at {w}x{h}: {:?}", piece.furniture);
                }
                for place in layout.places.iter().chain(&layout.props) {
                    let inside = (foot.x0..=foot.x1).contains(&place.x)
                        && (foot.y0..=foot.y1).contains(&place.y);
                    assert!(!inside, "tier {tier} at {w}x{h}: a place is under the tree");
                }
            }
        }
    }
}
