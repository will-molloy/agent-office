//! A wicker basket of painted eggs on a nest of grass.
//!
//! The basket stands in the Idle room, in the first clear spot along the back
//! wall, from the left end first.

use crate::domain::room::Room;
use crate::scene::holiday::Decor;
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::layout::{Furniture, Layout, Piece, Tiles};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const WICKER: Rgb = (190, 140, 78);
const GRASS: Rgb = (96, 176, 78);

/// The eggs' paint and markings, left to right.
const EGGS: [(Rgb, Rgb); 3] = [
    ((250, 164, 190), (252, 250, 244)),
    ((160, 206, 250), (250, 224, 120)),
    ((250, 226, 120), (240, 140, 170)),
];

pub static BASKET: Decor = Decor {
    name: "easter-basket",
    draw,
};

/// The basket's size across and front to back, and its height with the
/// handle, in tiles.
const SIZE: (f32, f32) = (1.0, 0.55);
const HEIGHT: f32 = 0.9;

/// How tall the woven body is, in art pixels.
const BODY: i32 = 3;

/// How far along the back wall the search for a clear spot reaches, in tiles.
const REACH: f32 = 6.0;

/// An egg's rows, top first, where a `p` is paint and an `m` is marking.
const EGG: [&str; 5] = [".pp.", "pmmp", "pppp", "pppp", ".pp."];

/// The basket in the Idle room's first clear spot along the back wall, from
/// the left end first.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    if layout.camera.room != Room::Idle {
        return Vec::new();
    }
    let found = [End::Left, End::Right]
        .into_iter()
        .find_map(|end| along_back(layout, SIZE, HEIGHT, end, REACH));
    let at = |foot: Tiles| ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
    let piece = |foot| Piece::new(Furniture::Decor(BASKET), at(foot), foot);
    found.map(piece).into_iter().collect()
}

/// Draws the basket standing at `piece`'s middle.
fn draw(r: &mut Raster, piece: &Piece) {
    let foot = piece.foot;
    let (xs, ys) = ((foot.x0, foot.x1), (foot.y0, foot.y1));
    let rim = BODY as f32 * PX_Z;
    let middle = piece.at.1;

    // The handle arches over the eggs, behind them.
    let post = |x: f32| (x, x + 2.0 * PX_X);
    for x in [xs.0 + 0.03, xs.1 - 0.03 - 2.0 * PX_X] {
        r.cuboid(
            post(x),
            (middle - 0.03, middle + 0.03),
            (rim, HEIGHT),
            dark(WICKER),
        );
    }
    let bar = (xs.0 + 0.03, xs.1 - 0.03);
    r.cuboid(
        bar,
        (middle - 0.03, middle + 0.03),
        (HEIGHT - PX_Z, HEIGHT),
        WICKER,
    );

    // The body, woven in a checker of light and dark, under a plain rim.
    r.cuboid(xs, ys, (0.0, rim), WICKER);
    let weave = ((xs.1 - xs.0) / PX_X).round() as i32;
    for row in 0..BODY - 1 {
        for col in 0..weave {
            if (row + col) % 2 == 0 {
                continue;
            }
            let x = xs.0 + col as f32 * PX_X;
            let z = row as f32 * PX_Z;
            r.on_front(ys.1, (x, x + PX_X), (z, z + PX_Z), dark(WICKER));
        }
    }
    r.on_front(ys.1, xs, (rim - PX_Z, rim), light(WICKER));

    // A nest of grass inside the rim, with the eggs standing in it.
    let inner = ((xs.0 + 0.05, xs.1 - 0.05), (ys.0 + 0.05, ys.1 - 0.05));
    r.flat(inner.0, inner.1, rim, GRASS);
    let step = (xs.1 - xs.0) / EGGS.len() as f32;
    for (i, &(paint, marking)) in EGGS.iter().enumerate() {
        let x = xs.0 + (i as f32 + 0.5) * step - 2.0 * PX_X;
        let z = rim + PX_Z * (i % 2) as f32;
        egg(r, (x, middle + 0.04, z), (paint, marking));
    }
    for k in [1.0, 4.0, 7.0, 10.0] {
        let x = xs.0 + 0.05 + k * PX_X;
        r.on_front(ys.1 - 0.06, (x, x + PX_X), (rim, rim + PX_Z), GRASS);
    }
}

/// An egg standing with its left edge at `x`, on the plane `y`, from `z` up.
fn egg(r: &mut Raster, (x, y, z): (f32, f32, f32), (paint, marking): (Rgb, Rgb)) {
    for (row, line) in EGG.into_iter().enumerate() {
        for (col, c) in line.chars().enumerate() {
            let colour = match (c, row, col) {
                ('p', 0, _) | ('p', _, 0) => light(paint),
                ('p', 4, _) | ('p', _, 3) => dark(paint),
                ('p', ..) => paint,
                ('m', ..) => marking,
                _ => continue,
            };
            let (px, pz) = (x + col as f32 * PX_X, z + (4 - row) as f32 * PX_Z);
            r.on_front(y, (px, px + PX_X), (pz, pz + PX_Z), colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Dressing;
    use crate::scene::holiday::easter::HOLIDAY;

    #[test]
    fn the_idle_room_has_one_basket_and_no_other_room_has_any() {
        let date = NaiveDate::from_ymd_opt(2026, 4, 5).unwrap();
        let dressing = Dressing {
            holiday: &HOLIDAY,
            date,
        };
        for room in Room::ALL {
            for size in [(900, 600), (1400, 700), (592, 288)] {
                let bare = Layout::new(Camera::new(room, 2, size.0, size.1));
                let dressed = Layout::new(bare.camera.dressed(Some(dressing)));
                let baskets = &dressed.pieces[bare.pieces.len()..];

                assert!(baskets.len() <= 1, "{room:?} {size:?}");
                assert!(room == Room::Idle || baskets.is_empty(), "{room:?}");
                assert!(room != Room::Idle || baskets.len() == 1, "{size:?}");
                for basket in baskets {
                    assert_eq!(basket.furniture, Furniture::Decor(BASKET));
                }
            }
        }
    }
}
