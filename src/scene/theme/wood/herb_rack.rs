//! A herb-drying rack, with bunches hung from a log bar and jars on a shelf,
//! and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{BARK, BRASS, CREAM, PINE, RED};
use crate::scene::uses::{Action, Uses, act, prop};

const SAGE: Rgb = (116, 164, 92);
const LAVENDER: Rgb = (150, 112, 190);
const CHILI: Rgb = (208, 46, 36);
const AMBER: Rgb = (226, 156, 60);
const BUNCHES: [Rgb; 6] = [SAGE, LAVENDER, CHILI, SAGE, AMBER, LAVENDER];

pub static PROP: Prop = Prop {
    name: "wood: herb rack",
    size: (1.3, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.3, 0.4),
        draw: side,
    }),
    uses: USES,
};

/// The bunches hang from `BAR` high and reach down to `HANG`.
const BAR: f32 = 1.5;
const HANG: f32 = 0.98;

/// A bunch of herbs hanging at `x`, tied with string.
fn bunch(r: &mut Raster, face: f32, x: f32, colour: Rgb, depth: (f32, f32)) {
    r.cuboid((x - 0.012, x + 0.012), depth, (BAR - 0.2, BAR), CREAM);
    r.cuboid(
        (x - 0.045, x + 0.045),
        depth,
        (BAR - 0.3, BAR - 0.2),
        dark(colour),
    );
    r.cuboid((x - 0.075, x + 0.075), depth, (HANG, BAR - 0.3), colour);
    r.on_front(
        face,
        (x - 0.02, x + 0.02),
        (HANG + 0.05, BAR - 0.34),
        light(colour),
    );
    r.on_front(face, (x - 0.06, x - 0.04), (HANG, HANG + 0.1), dark(colour));
}

/// Two posts under a log bar of hanging bunches, over a shelf of jars.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let depth = (y + 0.12, y + 0.28);
    for px in [x, x + 1.22] {
        r.cuboid((px, px + 0.08), (y + 0.1, y + 0.3), (0.0, 1.62), BARK);
    }
    r.cuboid((x, x + 1.3), (y + 0.1, y + 0.3), (1.5, 1.58), PINE);
    for (i, colour) in BUNCHES.into_iter().enumerate() {
        bunch(r, depth.1, x + 0.2 + i as f32 * 0.18, colour, depth);
    }

    // The shelf, with jars of dried leaves, a mortar and a basket.
    r.cuboid(
        (x + 0.08, x + 1.22),
        (y + 0.06, y + 0.34),
        (0.58, 0.64),
        PINE,
    );
    r.on_front(y + 0.34, (x + 0.08, x + 1.22), (0.54, 0.58), dark(PINE));
    for (i, colour) in [SAGE, AMBER, LAVENDER].into_iter().enumerate() {
        let jx = x + 0.16 + i as f32 * 0.17;
        r.cuboid((jx, jx + 0.12), (y + 0.14, y + 0.26), (0.64, 0.8), colour);
        r.cuboid(
            (jx - 0.01, jx + 0.13),
            (y + 0.13, y + 0.27),
            (0.8, 0.85),
            BRASS,
        );
    }
    r.cuboid(
        (x + 0.72, x + 0.86),
        (y + 0.14, y + 0.28),
        (0.64, 0.74),
        (150, 150, 156),
    );
    r.cuboid(
        (x + 0.84, x + 0.88),
        (y + 0.2, y + 0.24),
        (0.7, 0.88),
        CREAM,
    );
    r.cuboid(
        (x + 0.95, x + 1.17),
        (y + 0.12, y + 0.3),
        (0.64, 0.8),
        (190, 140, 72),
    );
    r.cuboid(
        (x + 0.98, x + 1.14),
        (y + 0.15, y + 0.27),
        (0.8, 0.82),
        dark(SAGE),
    );

    // A low shelf with a tin of tea.
    r.cuboid(
        (x + 0.08, x + 1.22),
        (y + 0.06, y + 0.34),
        (0.2, 0.26),
        PINE,
    );
    r.cuboid((x + 0.2, x + 0.4), (y + 0.14, y + 0.3), (0.26, 0.44), RED);
    r.on_front(y + 0.3, (x + 0.24, x + 0.36), (0.32, 0.38), CREAM);
}

/// The rack side on: its end post, the bar of bunches and the jar shelf.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let span = y1 - y0;
    for py in [y0 + 0.02, y1 - 0.1] {
        w.block(r, (0.05, 0.3), (py, py + 0.08), (0.0, 1.62), BARK);
    }
    w.block(r, (0.05, 0.3), (y0 + 0.02, y1 - 0.02), (1.5, 1.58), PINE);
    let (a, b) = w.out(0.1, 0.26);
    for (i, colour) in BUNCHES.into_iter().enumerate() {
        let by = y0 + 0.22 + i as f32 * (span - 0.4) / 5.0;
        r.cuboid((a, b), (by - 0.012, by + 0.012), (BAR - 0.2, BAR), CREAM);
        r.cuboid((a, b), (by - 0.05, by + 0.05), (HANG, BAR - 0.2), colour);
    }
    w.block(r, (0.05, 0.38), (y0 + 0.08, y1 - 0.08), (0.58, 0.64), PINE);
    for (i, colour) in [SAGE, AMBER, LAVENDER, SAGE].into_iter().enumerate() {
        let jy = y0 + 0.14 + i as f32 * 0.3;
        w.block(r, (0.12, 0.26), (jy, jy + 0.12), (0.64, 0.8), colour);
        w.block(r, (0.11, 0.27), (jy - 0.01, jy + 0.13), (0.8, 0.85), BRASS);
    }
    w.block(r, (0.05, 0.38), (y0 + 0.08, y1 - 0.08), (0.2, 0.26), PINE);
}

const PICK: gesture::Gesture =
    gesture::Gesture::new("wood herb rack: pick", shape_pick, |a, r, layer| {
        draw_sprig(a, r, layer, false)
    });

const SNIFF: gesture::Gesture =
    gesture::Gesture::new("wood herb rack: sniff", shape_sniff, |a, r, layer| {
        draw_sprig(a, r, layer, true)
    });

/// How far from the bunches the rack's users stand, in tiles.
const BACK: f32 = 0.38;

pub const USES: Uses = prop(
    &[0.3, 0.75, 1.1],
    &[
        Action::Solo(act(PICK, 0.0, BACK)),
        Action::Solo(act(SNIFF, 0.0, BACK)),
    ],
);

fn shape_pick(m: &Moment) -> Shape {
    match m.f {
        0 | 1 => Shape::one((m.back - 0.1, 0.12, [1.18, 1.28][m.f])).leaning((0.02, 0.0)),
        2 => Shape::one((0.16, 0.1, 1.1)),
        _ => Shape::one((0.14, 0.1, 0.9)),
    }
}

fn shape_sniff(m: &Moment) -> Shape {
    match m.f {
        0 => Shape::one((0.16, 0.1, 1.0)),
        1 | 2 => Shape::one((0.12, 0.06, m.neck - 0.06)).leaning((0.04, 0.03)),
        _ => Shape::one((0.16, 0.1, 1.0)),
    }
}

fn draw_sprig(a: &Actor, r: &mut Raster, layer: Layer, sniffing: bool) {
    let (f, hand) = (a.f(), a.hand());
    if layer == Layer::Front && (sniffing || f >= 2) {
        let colour = [SAGE, LAVENDER][usize::from(sniffing)];
        a.card(
            r,
            (hand.0 + 0.03, hand.1),
            (0.08, 0.05),
            (hand.2, hand.2 + 0.12),
            colour,
        );
    }
}
