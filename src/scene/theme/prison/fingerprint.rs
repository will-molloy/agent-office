//! A booking counter with an ink pad and print cards, and rolling a finger.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

const INK: Rgb = (22, 24, 30);
const CARD: Rgb = (232, 228, 210);
const CHART: Rgb = (232, 232, 222);
const BANNER: Rgb = (176, 48, 44);
const PAD: Rgb = (60, 66, 110);

pub static PROP: Prop = Prop {
    name: "prison: fingerprint station",
    size: (1.3, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.55),
        draw: side,
    }),
    uses: USES,
};

/// A disc facing the viewer, `rz` tall and as wide on screen, on the plane `y`.
fn disc(r: &mut Raster, (cx, y, cz): (f32, f32, f32), rz: f32, c: Rgb) {
    let rx = rz * 0.75;
    let points: Vec<(f32, f32)> = (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            r.projection
                .project((cx + rx * a.cos(), y, cz + rz * a.sin()))
        })
        .collect();
    r.polygon(&points, c);
}

/// A steel counter with an ink pad, a roller and a card, and a wall poster of
/// a whorl with a grid of ten prints.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 1.3), (y, y + 0.55), (0.0, DESK_TOP), p.metal);
    r.on_front(
        y + 0.55,
        (x + 0.06, x + 1.24),
        (0.06, DESK_TOP - 0.1),
        light(p.metal),
    );
    r.on_front(y + 0.55, (x + 0.55, x + 0.75), (0.5, 0.54), p.dark);

    // The ink pad in a steel tray, with a roller across it.
    let top = DESK_TOP;
    r.cuboid(
        (x + 0.1, x + 0.62),
        (y + 0.12, y + 0.46),
        (top, top + 0.05),
        light(p.metal),
    );
    r.cuboid(
        (x + 0.14, x + 0.58),
        (y + 0.16, y + 0.42),
        (top + 0.05, top + 0.07),
        INK,
    );
    r.cuboid(
        (x + 0.2, x + 0.52),
        (y + 0.26, y + 0.32),
        (top + 0.07, top + 0.12),
        PAD,
    );
    r.cuboid(
        (x + 0.5, x + 0.58),
        (y + 0.27, y + 0.31),
        (top + 0.1, top + 0.2),
        p.dark,
    );
    r.cuboid(
        (x + 0.72, x + 1.16),
        (y + 0.14, y + 0.48),
        (top, top + 0.04),
        CARD,
    );
    for col in 0..4 {
        let cx = x + 0.76 + col as f32 * 0.1;
        r.cuboid(
            (cx, cx + 0.07),
            (y + 0.34, y + 0.44),
            (top + 0.04, top + 0.045),
            dark(CARD),
        );
        r.cuboid(
            (cx + 0.015, cx + 0.055),
            (y + 0.37, y + 0.42),
            (top + 0.045, top + 0.05),
            INK,
        );
    }

    // The poster on the wall.
    let face = y + 0.05;
    r.cuboid((x + 0.04, x + 1.26), (y, y + 0.05), (0.98, 1.6), p.frame);
    r.on_front(face, (x + 0.08, x + 1.22), (1.02, 1.56), CHART);
    r.on_front(face, (x + 0.08, x + 1.22), (1.48, 1.56), BANNER);
    for (i, w) in [0.1, 0.05, 0.12, 0.08, 0.05, 0.1].into_iter().enumerate() {
        let bx = x + 0.16 + i as f32 * 0.18;
        r.on_front(face, (bx, bx + w), (1.5, 1.54), CHART);
    }
    let whorl = (x + 0.36, face, 1.22);
    for (k, c) in [INK, CHART, INK, CHART, INK].into_iter().enumerate() {
        disc(r, whorl, 0.22 - k as f32 * 0.04, c);
    }
    for row in 0..2 {
        for col in 0..5 {
            let (cx, cz) = (x + 0.68 + col as f32 * 0.1, 1.07 + row as f32 * 0.2);
            r.on_front(face, (cx, cx + 0.08), (cz, cz + 0.16), dark(CHART));
            r.on_front(face, (cx + 0.015, cx + 0.065), (cz + 0.03, cz + 0.13), INK);
        }
    }
}

fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y0 + 0.9);
    w.block(r, (0.0, 0.55), (y0, y1), (0.0, DESK_TOP), p.metal);
    let (e0, e1) = w.out(0.0, 0.55);
    r.on_front(
        y1,
        (e0 + 0.03, e1 - 0.03),
        (0.06, DESK_TOP - 0.1),
        light(p.metal),
    );
    w.block(
        r,
        (0.14, 0.4),
        (y0 + 0.1, y0 + 0.4),
        (DESK_TOP, DESK_TOP + 0.03),
        INK,
    );
    w.block(
        r,
        (0.1, 0.42),
        (y0 + 0.5, y0 + 0.8),
        (DESK_TOP, DESK_TOP + 0.04),
        CARD,
    );
    w.block(r, (0.0, 0.04), (y0 + 0.1, y1 - 0.1), (1.1, 1.6), p.frame);
}

const ROLL: gesture::Gesture =
    gesture::Gesture::new("prison: roll fingerprint", roll_shape, roll_draw);

const USES: Uses = prop(&[0.4, 0.95], &[Action::Solo(act(ROLL, 0.0, REACH_BACK))]);

/// The finger goes to the ink pad, then rolls across the card.
fn roll_shape(m: &Moment) -> Shape {
    let at = m.back - 0.06;
    let (u, z) = [
        (-0.2, DESK_TOP + 0.14),
        (-0.2, DESK_TOP + 0.06),
        (0.1, DESK_TOP + 0.12),
        (0.2, DESK_TOP + 0.05),
    ][m.f];
    Shape::one((at, u, z)).leaning((0.04, 0.03))
}

/// The inked print appearing on the card on the last frame.
fn roll_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind || a.f() < 3 {
        return;
    }
    let back = a.back();
    a.block(
        r,
        (back - 0.1, back + 0.02),
        (0.14, 0.28),
        (DESK_TOP + 0.04, DESK_TOP + 0.045),
        INK,
    );
}
