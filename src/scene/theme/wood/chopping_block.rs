//! A chopping block with split logs and wood chips, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::Tiles;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb};
use crate::scene::theme::wood::art::{BARK, BRASS, CREAM, IRON, PINE, stump};
use crate::scene::uses::{Action, Uses, act, prop};

const STEEL: Rgb = (176, 182, 190);

pub static PROP: Prop = Prop {
    name: "wood: chopping block",
    size: (1.1, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.9),
        draw: side,
    }),
    uses: USES,
};

/// The block's height and radius, in tiles.
const HEIGHT: f32 = 0.5;
const RADIUS: f32 = 0.26;

/// A thick stump with a log standing on it, split halves beside it and chips
/// on the floor. Its back-left corner is at `(x, y)`.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    scene(r, (x + 0.5, y + 0.34), (x + 0.92, y + 0.5));
}

fn scene(r: &mut Raster, (cx, cy): (f32, f32), (px, py): (f32, f32)) {
    chips(r, (cx, cy));
    stump(r, (cx, cy), RADIUS, HEIGHT);
    r.cuboid(
        (cx - 0.09, cx + 0.09),
        (cy - 0.07, cy + 0.07),
        (HEIGHT, HEIGHT + 0.28),
        BARK,
    );
    r.flat(
        (cx - 0.09, cx + 0.09),
        (cy - 0.07, cy + 0.07),
        HEIGHT + 0.28,
        PINE,
    );
    r.on_front(
        cy + 0.07,
        (cx - 0.008, cx + 0.008),
        (HEIGHT, HEIGHT + 0.28),
        (90, 56, 32),
    );

    // Split halves lying on the floor, and a smaller block.
    for (hx, hy) in [(px - 0.78, py - 0.04), (px - 0.62, py + 0.05)] {
        r.cuboid((hx, hx + 0.14), (hy, hy + 0.18), (0.0, 0.1), BARK);
        r.flat((hx + 0.01, hx + 0.13), (hy + 0.02, hy + 0.16), 0.1, PINE);
    }
    stump(r, (px, py), 0.12, 0.2);
}

/// Chips and shavings round the block's foot.
fn chips(r: &mut Raster, (cx, cy): (f32, f32)) {
    for (dx, dy) in [
        (-0.34, 0.2),
        (-0.28, 0.3),
        (0.34, 0.18),
        (0.4, 0.28),
        (-0.12, 0.36),
        (0.12, 0.34),
        (0.0, 0.42),
    ] {
        r.flat(
            (cx + dx, cx + dx + 0.07),
            (cy + dy, cy + dy + 0.04),
            0.0,
            CREAM,
        );
    }
}

/// The block side on, in the middle of its floor.
pub fn side(r: &mut Raster, w: Against) {
    let Tiles { x0, x1, y0, y1 } = w.foot;
    scene(
        r,
        ((x0 + x1) / 2.0, (y0 + y1) / 2.0 - 0.05),
        ((x0 + x1) / 2.0 + 0.1, y1 - 0.15),
    );
}

const CHOP: gesture::Gesture =
    gesture::Gesture::new("wood chopping block: chop", shape_chop, draw_axe);

/// How far from the block's face its chopper stands, in tiles.
const BACK: f32 = 0.62;

pub const USES: Uses = prop(
    &[0.5],
    &[
        Action::Solo(act(CHOP, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, BACK)),
    ],
);

/// Where the chopper's hands are on each frame, and where the axe head is
/// from them: raised over the shoulder, swinging down, striking the log,
/// and drawn back.
const SWING: [((f32, f32), (f32, f32)); 4] = [
    ((0.1, 1.5), (-0.12, 0.3)),
    ((0.28, 1.2), (0.26, 0.14)),
    ((0.4, 0.74), (0.3, -0.12)),
    ((0.24, 1.0), (0.2, 0.24)),
];

fn shape_chop(m: &Moment) -> Shape {
    let ((f, z), _) = SWING[m.f];
    let lean = [(0.0, 0.0), (0.06, 0.04), (0.12, 0.1), (0.04, 0.02)][m.f];
    Shape::both([(f, 0.06, z), (f, -0.06, z - 0.12)]).leaning(lean)
}

fn draw_axe(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let hand = a.hand();
    let (_, (df, dz)) = SWING[a.f()];
    let head = (hand.0 + df, hand.1, hand.2 + dz);
    a.rod(
        r,
        (
            hand.0 - 0.1 * df.signum(),
            hand.1,
            hand.2 - 0.1 * dz.signum(),
        ),
        head,
        0.016,
        PINE,
    );
    a.card(
        r,
        (head.0, head.1),
        (0.04, 0.14),
        (head.2 - 0.07, head.2 + 0.07),
        STEEL,
    );
    a.card(
        r,
        (head.0, head.1),
        (0.05, 0.05),
        (head.2 - 0.07, head.2 + 0.07),
        IRON,
    );
    if a.f() == 2 {
        a.card(
            r,
            (head.0 + 0.12, hand.1 + 0.1),
            (0.05, 0.05),
            (0.52, 0.58),
            CREAM,
        );
        a.card(
            r,
            (head.0 + 0.14, hand.1 - 0.12),
            (0.04, 0.04),
            (0.6, 0.64),
            BRASS,
        );
    }
}
