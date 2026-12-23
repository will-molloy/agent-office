//! A steel bunk bed with a blanket and pillow on each mattress, and making it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Uses, act, prop};

const MATTRESS: Rgb = (128, 134, 140);
const BLANKET: [Rgb; 2] = [(86, 104, 78), (72, 88, 116)];
const STRIPE: Rgb = (206, 200, 184);
const PILLOW: Rgb = (232, 230, 220);

/// The bands across a blanket, from the pillow's end: the sheet folded over
/// it, then two stripes at the foot.
const BANDS: [(f32, f32, Rgb); 3] = [
    (0.5, 0.68, PILLOW),
    (1.46, 1.56, STRIPE),
    (1.66, 1.76, STRIPE),
];

/// How high each mattress's top is.
const LOW: f32 = 0.42;
const HIGH: f32 = 1.04;

pub static PROP: Prop = Prop {
    name: "prison: bunk bed",
    size: (2.0, 0.8),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (2.0, 0.8),
        draw: side,
    }),
    uses: USES,
};

/// One bunk's mattress, blanket and pillow in its frame, with `x`, `y` its
/// back-left corner and `top` its height. `pillow` is how far along the
/// pillow sits from the left.
fn bunk(r: &mut Raster, (x, y): (f32, f32), top: f32, blanket: Rgb, pillow: f32) {
    let p = r.palette;
    r.cuboid((x, x + 2.0), (y, y + 0.8), (top - 0.2, top - 0.1), p.metal);
    r.cuboid(
        (x + 0.04, x + 1.96),
        (y + 0.02, y + 0.78),
        (top - 0.1, top),
        MATTRESS,
    );
    r.on_front(
        y + 0.78,
        (x + 0.04, x + 1.96),
        (top - 0.1, top - 0.02),
        dark(MATTRESS),
    );
    r.cuboid(
        (x + 0.5, x + 1.96),
        (y + 0.02, y + 0.78),
        (top, top + 0.05),
        blanket,
    );
    r.on_front(
        y + 0.78,
        (x + 0.5, x + 1.96),
        (top, top + 0.05),
        light(blanket),
    );
    r.cuboid(
        (x + 0.52, x + 1.96),
        (y + 0.6, y + 0.78),
        (top + 0.01, top + 0.06),
        dark(blanket),
    );
    for (from, to, c) in BANDS {
        r.cuboid(
            (x + from, x + to),
            (y + 0.02, y + 0.78),
            (top + 0.05, top + 0.065),
            c,
        );
        r.on_front(y + 0.78, (x + from, x + to), (top, top + 0.065), dark(c));
    }
    let (px0, px1) = (x + 0.08 + pillow, x + 0.46 + pillow);
    r.cuboid((px0, px1), (y + 0.16, y + 0.6), (top, top + 0.1), PILLOW);
    r.on_front(y + 0.6, (px0, px1), (top, top + 0.05), dark(PILLOW));
}

/// Four posts, a ladder and two bunks, the top one reached by the ladder.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for (px, py) in [(x, y), (x + 1.94, y), (x, y + 0.74), (x + 1.94, y + 0.74)] {
        r.cuboid((px, px + 0.06), (py, py + 0.06), (0.0, 1.52), p.metal);
    }
    bunk(r, (x, y), LOW, BLANKET[0], 0.0);
    bunk(r, (x, y), HIGH, BLANKET[1], 0.0);

    // The rail along the top bunk and the ladder rungs on the right end.
    r.cuboid(
        (x, x + 2.0),
        (y + 0.74, y + 0.8),
        (HIGH + 0.1, HIGH + 0.15),
        light(p.metal),
    );
    for rung in 0..4 {
        let z = 0.2 + rung as f32 * 0.22;
        r.cuboid(
            (x + 1.94, x + 2.0),
            (y + 0.7, y + 0.8),
            (z, z + 0.04),
            light(p.metal),
        );
    }
}

/// The bunks seen along their length, the pillows at the near end.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let y0 = w.foot.y0;
    for (py, out) in [(y0, 0.0), (y0 + 1.94, 0.0), (y0, 0.74), (y0 + 1.94, 0.74)] {
        w.block(r, (out, out + 0.06), (py, py + 0.06), (0.0, 1.52), p.metal);
    }
    for (top, blanket) in [(LOW, BLANKET[0]), (HIGH, BLANKET[1])] {
        w.block(
            r,
            (0.0, 0.8),
            (y0, y0 + 2.0),
            (top - 0.2, top - 0.1),
            p.metal,
        );
        w.block(
            r,
            (0.02, 0.78),
            (y0 + 0.04, y0 + 1.96),
            (top - 0.1, top),
            MATTRESS,
        );
        w.block(
            r,
            (0.02, 0.78),
            (y0 + 0.5, y0 + 1.96),
            (top, top + 0.05),
            blanket,
        );
        for (from, to, c) in BANDS {
            w.block(
                r,
                (0.02, 0.78),
                (y0 + from, y0 + to),
                (top + 0.05, top + 0.065),
                c,
            );
        }
        w.block(
            r,
            (0.16, 0.6),
            (y0 + 0.08, y0 + 0.46),
            (top, top + 0.1),
            PILLOW,
        );
    }
    let (e0, e1) = w.out(0.0, 0.8);
    r.on_front(y0 + 2.0, (e0, e1), (LOW - 0.2, LOW), dark(p.metal));
    r.on_front(y0 + 2.0, (e0, e1), (HIGH - 0.2, HIGH), dark(p.metal));
}

const SMOOTH: gesture::Gesture =
    gesture::Gesture::new("prison: make bed", smooth_shape, smooth_draw);

const TUCK: gesture::Gesture = gesture::Gesture::bare("prison: tuck blanket", tuck_shape);

const USES: Uses = prop(
    &[0.9],
    &[
        Action::Solo(act(SMOOTH, 0.0, 0.3)),
        Action::Solo(act(TUCK, 0.0, 0.3)),
    ],
);

/// A hand smoothing the blanket outwards across the lower bunk.
fn smooth_shape(m: &Moment) -> Shape {
    let stroke = [0.0, 0.1, 0.2, 0.1][m.f];
    Shape::one((m.back + 0.1 + stroke, 0.0, LOW + 0.12)).leaning((0.05, 0.1))
}

/// A crease left in the blanket where the hand has passed.
fn smooth_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (f, u, _) = a.hand();
    let back = a.back();
    let c = dark(BLANKET[0]);
    a.block(
        r,
        (back + 0.1, f),
        (u - 0.015, u + 0.015),
        (LOW + 0.05, LOW + 0.06),
        c,
    );
}

/// Both hands pulling the blanket's edge down and straight.
fn tuck_shape(m: &Moment) -> Shape {
    let pull = [0.0, 0.06, 0.12, 0.04][m.f];
    Shape::both([
        (m.back + 0.08 + pull, 0.22, LOW + 0.1),
        (m.back + 0.08 + pull, -0.22, LOW + 0.1),
    ])
    .leaning((0.05, 0.1))
}
