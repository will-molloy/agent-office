//! A war-room table spread with a map, a candle and an inkwell.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, EMBER, GOLD, PARCHMENT, SPARK};
use crate::scene::uses::{Action, Uses, act, prop};

const LAND: Rgb = (150, 170, 96);
const SEA: Rgb = (116, 156, 176);

pub static PROP: Prop = Prop {
    name: "dungeon: map table",
    size: (1.7, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.7, 0.7),
        draw: side,
    }),
    uses: USES,
};

/// The table and the map on it, over `xs` by `ys`.
fn top(r: &mut Raster, xs: (f32, f32), ys: (f32, f32)) {
    let wood = r.palette.wood;
    for lx in [xs.0 + 0.06, xs.1 - 0.14] {
        for ly in [ys.0 + 0.06, ys.1 - 0.14] {
            r.cuboid(
                (lx, lx + 0.08),
                (ly, ly + 0.08),
                (0.0, DESK_TOP - 0.08),
                dark(wood),
            );
        }
    }
    r.cuboid(xs, ys, (DESK_TOP - 0.08, DESK_TOP), wood);
    let map = ((xs.0 + 0.1, xs.1 - 0.35), (ys.0 + 0.08, ys.1 - 0.08));
    r.flat(map.0, map.1, DESK_TOP, PARCHMENT);
    let w = map.0.1 - map.0.0;
    let d = map.1.1 - map.1.0;
    r.flat(
        (map.0.0 + w * 0.1, map.0.0 + w * 0.5),
        (map.1.0 + d * 0.2, map.1.1 - d * 0.1),
        DESK_TOP,
        SEA,
    );
    r.flat(
        (map.0.0 + w * 0.15, map.0.0 + w * 0.4),
        (map.1.0 + d * 0.3, map.1.0 + d * 0.8),
        DESK_TOP,
        LAND,
    );
    r.flat(
        (map.0.0 + w * 0.55, map.0.0 + w * 0.9),
        (map.1.0 + d * 0.15, map.1.0 + d * 0.6),
        DESK_TOP,
        LAND,
    );
    r.flat(
        (map.0.0 + w * 0.42, map.0.0 + w * 0.5),
        (map.1.0 + d * 0.45, map.1.0 + d * 0.5),
        DESK_TOP,
        CLOTH,
    );
    for (i, f) in [(0.2, 0.4), (0.65, 0.3), (0.8, 0.5)]
        .into_iter()
        .enumerate()
    {
        let (px, py) = (map.0.0 + w * f.0, map.1.0 + d * f.1);
        r.cuboid(
            (px, px + 0.02),
            (py, py + 0.02),
            (DESK_TOP, DESK_TOP + 0.14),
            light(wood),
        );
        r.cuboid(
            (px + 0.02, px + 0.1),
            (py, py + 0.02),
            (DESK_TOP + 0.08, DESK_TOP + 0.14),
            [CLOTH, GOLD, CLOTH][i],
        );
    }
    let (cx, cy) = (xs.1 - 0.2, ys.0 + 0.2);
    r.cuboid(
        (cx - 0.05, cx + 0.05),
        (cy - 0.05, cy + 0.05),
        (DESK_TOP, DESK_TOP + 0.16),
        (238, 226, 190),
    );
    r.cuboid(
        (cx - 0.015, cx + 0.015),
        (cy - 0.015, cy + 0.015),
        (DESK_TOP + 0.16, DESK_TOP + 0.24),
        EMBER,
    );
    r.cuboid(
        (cx - 0.008, cx + 0.008),
        (cy - 0.008, cy + 0.008),
        (DESK_TOP + 0.2, DESK_TOP + 0.26),
        SPARK,
    );
    let (ix, iy) = (xs.1 - 0.2, ys.1 - 0.3);
    r.cuboid(
        (ix, ix + 0.08),
        (iy, iy + 0.08),
        (DESK_TOP, DESK_TOP + 0.07),
        (30, 30, 50),
    );
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    top(r, (x, x + 1.7), (y, y + 0.7));
}

fn side(r: &mut Raster, w: Against) {
    // The table runs along the wall, so the front drawing turned a quarter.
    let wood = r.palette.wood;
    let t = w.foot;
    let xs = w.out(0.0, 0.7);
    for lx in [xs.0 + 0.06, xs.1 - 0.14] {
        for ly in [t.y0 + 0.06, t.y1 - 0.14] {
            r.cuboid(
                (lx, lx + 0.08),
                (ly, ly + 0.08),
                (0.0, DESK_TOP - 0.08),
                dark(wood),
            );
        }
    }
    r.cuboid(xs, (t.y0, t.y1), (DESK_TOP - 0.08, DESK_TOP), wood);
    let (a, b) = w.out(0.08, 0.62);
    r.flat((a, b), (t.y0 + 0.1, t.y1 - 0.35), DESK_TOP, PARCHMENT);
    r.flat((a + 0.05, b - 0.2), (t.y0 + 0.2, t.y0 + 0.6), DESK_TOP, SEA);
    r.flat(
        (a + 0.1, b - 0.05),
        (t.y0 + 0.7, t.y0 + 1.1),
        DESK_TOP,
        LAND,
    );
    let (c0, c1) = w.out(0.15, 0.25);
    r.cuboid(
        (c0, c1),
        (t.y1 - 0.25, t.y1 - 0.15),
        (DESK_TOP, DESK_TOP + 0.16),
        (238, 226, 190),
    );
    r.cuboid(
        (c0 + 0.04, c1 - 0.04),
        (t.y1 - 0.21, t.y1 - 0.19),
        (DESK_TOP + 0.16, DESK_TOP + 0.24),
        EMBER,
    );
}

const DRAW: Gesture = Gesture::new("dungeon: chart route", chart_shape, chart_draw);
const MOVE: Gesture = Gesture::new("dungeon: move marker", marker_shape, marker_draw);

const USES: Uses = prop(
    &[0.55, 1.1],
    &[
        Action::Solo(act(DRAW, 0.0, 0.1)),
        Action::Solo(act(MOVE, 0.0, 0.1)),
    ],
);

fn chart_shape(m: &Moment) -> Shape {
    let (f, u) = [(0.3, -0.06), (0.36, 0.0), (0.3, 0.06), (0.36, 0.0)][m.f];
    Shape::one((m.back + f - 0.2, u, DESK_TOP + 0.12)).leaning((0.08, 0.1))
}

fn chart_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.rod(
            r,
            h,
            (h.0 + 0.1, h.1 + 0.04, h.2 + 0.2),
            0.012,
            (236, 232, 214),
        );
        a.card(
            r,
            (h.0, h.1),
            (0.025, 0.025),
            (h.2 - 0.02, h.2),
            (30, 30, 50),
        );
    }
}

fn marker_shape(m: &Moment) -> Shape {
    let (f, u, z) = [
        (0.22, -0.1, 1.0),
        (0.3, 0.0, 0.92),
        (0.36, 0.12, 0.9),
        (0.28, 0.06, 0.96),
    ][m.f];
    Shape::one((m.back + f - 0.2, u, z)).leaning((0.07, 0.08))
}

fn marker_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.card(
            r,
            (h.0 + 0.02, h.1),
            (0.05, 0.05),
            (h.2 - 0.02, h.2 + 0.12),
            GOLD,
        );
    }
}
