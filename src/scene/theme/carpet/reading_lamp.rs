//! A fringed floor lamp beside a small table with a book and a cup of tea,
//! which agents read under.

use super::bookcase::READ;
use super::decor::{BRASS, CREAM, MAHOGANY, PORCELAIN};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const SHADE: Rgb = (240, 190, 104);
const FRINGE: Rgb = (150, 86, 48);

pub static PROP: Prop = Prop {
    name: "carpet: reading lamp",
    size: (0.9, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.5),
        draw: side,
    }),
    uses: USES,
};

/// Tilting the shade to get the light on the page.
const ADJUST: Gesture = Gesture::bare("carpet: adjust lamp", |m| {
    Shape::one((
        m.back - 0.02,
        0.32 + [0.0, 0.02, 0.0, -0.02][m.f],
        1.36 + [0.0, 0.03, 0.05, 0.02][m.f],
    ))
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(READ),
        first: Some(ADJUST),
    },
    ..prop(
        &[0.35],
        &[
            Action::Solo(act(READ, 0.0, REACH_BACK)),
            Action::Solo(act(ADJUST, 0.0, REACH_BACK)),
        ],
    )
};

/// A lamp with a pleated shade and fringe, beside a round table.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let mid = y + 0.25;

    // The table: a top on a pedestal, with a book and a cup.
    r.cuboid(
        (x + 0.1, x + 0.14),
        (mid - 0.02, mid + 0.02),
        (0.05, 0.5),
        dark(MAHOGANY),
    );
    r.cuboid(
        (x + 0.04, x + 0.2),
        (mid - 0.1, mid + 0.1),
        (0.0, 0.05),
        dark(MAHOGANY),
    );
    r.cuboid(
        (x, x + 0.34),
        (mid - 0.17, mid + 0.17),
        (0.5, 0.55),
        MAHOGANY,
    );
    r.cuboid(
        (x + 0.04, x + 0.22),
        (mid - 0.1, mid + 0.06),
        (0.55, 0.59),
        (124, 44, 46),
    );
    r.flat((x + 0.06, x + 0.2), (mid - 0.08, mid + 0.04), 0.59, CREAM);
    r.cuboid(
        (x + 0.24, x + 0.32),
        (mid - 0.03, mid + 0.05),
        (0.55, 0.565),
        CREAM,
    );
    r.cuboid(
        (x + 0.26, x + 0.3),
        (mid - 0.01, mid + 0.03),
        (0.565, 0.61),
        PORCELAIN,
    );

    // The lamp: a weighted foot, a brass pole and a tapered shade.
    let lx = x + 0.62;
    let plane = mid + 0.02;
    r.cuboid(
        (lx - 0.12, lx + 0.12),
        (mid - 0.1, mid + 0.1),
        (0.0, 0.05),
        dark(BRASS),
    );
    r.cuboid(
        (lx - 0.03, lx + 0.03),
        (mid - 0.03, mid + 0.03),
        (0.05, 1.4),
        BRASS,
    );
    r.cuboid(
        (lx - 0.05, lx + 0.05),
        (mid - 0.05, mid + 0.05),
        (0.4, 0.46),
        light(BRASS),
    );
    shade(r, plane, lx);
}

/// A solid shade, wide at the bottom, with a darker rim and a lit middle.
fn shade(r: &mut Raster, plane: f32, cx: f32) {
    r.quad(
        [
            (cx - 0.11, plane, 1.78),
            (cx + 0.11, plane, 1.78),
            (cx + 0.22, plane, 1.38),
            (cx - 0.22, plane, 1.38),
        ],
        SHADE,
    );
    r.quad(
        [
            (cx - 0.05, plane, 1.76),
            (cx + 0.05, plane, 1.76),
            (cx + 0.1, plane, 1.4),
            (cx - 0.1, plane, 1.4),
        ],
        light(SHADE),
    );
    r.on_front(plane, (cx - 0.22, cx + 0.22), (1.36, 1.4), FRINGE);
    r.on_front(plane, (cx - 0.11, cx + 0.11), (1.78, 1.81), FRINGE);
}

/// The lamp and table side on.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let table = (y0 + 0.17, y0 + 0.51);
    w.block(
        r,
        (0.22, 0.26),
        (table.0 + 0.1, table.0 + 0.14),
        (0.05, 0.5),
        dark(MAHOGANY),
    );
    w.block(
        r,
        (0.1, 0.5),
        (table.0 + 0.04, table.0 + 0.2),
        (0.0, 0.05),
        dark(MAHOGANY),
    );
    w.block(r, (0.1, 0.5), (table.0, table.1), (0.5, 0.55), MAHOGANY);
    w.block(
        r,
        (0.14, 0.4),
        (table.0 + 0.04, table.0 + 0.22),
        (0.55, 0.59),
        (124, 44, 46),
    );
    w.block(
        r,
        (0.18, 0.24),
        (table.1 - 0.12, table.1 - 0.04),
        (0.55, 0.6),
        PORCELAIN,
    );

    // The lamp is drawn on one plane so its foot, pole and shade join.
    let plane = y1 - 0.1;
    let (c0, c1) = w.out(0.0, 0.6);
    let cx = f32::midpoint(c0, c1);
    r.on_front(plane, (cx - 0.12, cx + 0.12), (0.0, 0.05), dark(BRASS));
    r.on_front(plane, (cx - 0.03, cx + 0.03), (0.05, 1.42), BRASS);
    shade(r, plane, cx);
}
