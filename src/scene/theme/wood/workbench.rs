//! A workbench with a vise, a pegboard of tools and a birdhouse under
//! construction, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{BARK, BRASS, CREAM, IRON, PINE, RED, mix};
use crate::scene::uses::{Action, Uses, act, prop};

const STEEL: Rgb = (176, 182, 190);
const HOLE: Rgb = (150, 108, 62);
const TOP: f32 = 0.8;

pub static PROP: Prop = Prop {
    name: "wood: workbench",
    size: (1.9, 0.62),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.3, 0.62),
        draw: side,
    }),
    uses: USES,
};

/// A workbench on thick log legs, with a vise at one end, under a pegboard
/// that holds a saw, hammer, wrench, pliers and tape.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    peg_board(r, (x, y));
    let face = y + 0.6;
    r.cuboid(
        (x + 0.1, x + 1.8),
        (y + 0.1, y + 0.6),
        (0.2, 0.26),
        dark(PINE),
    );
    for (lx, ly) in [
        (x + 0.06, y + 0.5),
        (x + 1.74, y + 0.5),
        (x + 0.06, y + 0.1),
        (x + 1.74, y + 0.1),
    ] {
        r.cuboid((lx, lx + 0.1), (ly, ly + 0.1), (0.0, TOP - 0.1), BARK);
    }
    r.cuboid(
        (x, x + 1.9),
        (y + 0.04, face + 0.02),
        (TOP - 0.1, TOP),
        PINE,
    );
    r.on_front(
        face + 0.02,
        (x, x + 1.9),
        (TOP - 0.1, TOP - 0.08),
        light(PINE),
    );
    r.on_front(
        face + 0.02,
        (x + 0.02, x + 1.88),
        (TOP - 0.1, TOP - 0.095),
        dark(PINE),
    );

    // Under the top, a red toolbox and a bucket of nails.
    r.cuboid((x + 0.45, x + 0.95), (y + 0.2, y + 0.5), (0.26, 0.46), RED);
    r.on_front(y + 0.5, (x + 0.65, x + 0.75), (0.37, 0.41), BRASS);
    r.cuboid((x + 1.2, x + 1.45), (y + 0.2, y + 0.45), (0.26, 0.5), STEEL);
    r.cuboid((x + 1.2, x + 1.45), (y + 0.2, y + 0.45), (0.46, 0.5), IRON);

    // On top: a vise gripping a plank, a plane, a board, a birdhouse and a nail jar.
    r.cuboid(
        (x + 0.1, x + 0.42),
        (y + 0.32, y + 0.56),
        (TOP, TOP + 0.16),
        IRON,
    );
    r.cuboid(
        (x + 0.04, x + 0.1),
        (y + 0.4, y + 0.5),
        (TOP + 0.06, TOP + 0.1),
        STEEL,
    );
    r.cuboid(
        (x + 0.18, x + 0.34),
        (y + 0.38, y + 0.5),
        (TOP + 0.16, TOP + 0.44),
        PINE,
    );
    r.cuboid(
        (x + 0.55, x + 0.8),
        (y + 0.34, y + 0.46),
        (TOP, TOP + 0.08),
        (214, 150, 80),
    );
    r.cuboid(
        (x + 0.55, x + 0.62),
        (y + 0.36, y + 0.44),
        (TOP + 0.08, TOP + 0.13),
        BARK,
    );
    r.cuboid(
        (x + 0.85, x + 1.32),
        (y + 0.32, y + 0.5),
        (TOP, TOP + 0.05),
        mix(PINE, CREAM),
    );
    r.cuboid(
        (x + 1.46, x + 1.72),
        (y + 0.3, y + 0.52),
        (TOP, TOP + 0.2),
        RED,
    );
    r.cuboid(
        (x + 1.42, x + 1.76),
        (y + 0.28, y + 0.54),
        (TOP + 0.2, TOP + 0.26),
        dark(BARK),
    );
    r.on_front(
        y + 0.52,
        (x + 1.55, x + 1.63),
        (TOP + 0.06, TOP + 0.14),
        dark(IRON),
    );
    r.cuboid(
        (x + 1.76, x + 1.86),
        (y + 0.4, y + 0.5),
        (TOP, TOP + 0.14),
        (226, 160, 60),
    );
    for (cx, cz) in [(0.95, 0.04), (1.1, 0.04), (1.2, 0.04)] {
        r.on_front(
            y + 0.5,
            (x + cx, x + cx + 0.08),
            (TOP + cz, TOP + cz + 0.02),
            CREAM,
        );
    }
}

/// A pegboard on the wall with each tool hung on its own pegs.
fn peg_board(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.07;
    r.cuboid((x + 0.04, x + 1.86), (y, face), (0.98, 1.62), PINE);
    let mut hx = x + 0.1;
    while hx < x + 1.84 {
        let mut hz = 1.04;
        while hz < 1.6 {
            r.on_front(face + 0.001, (hx, hx + 0.022), (hz, hz + 0.022), HOLE);
            hz += 0.1;
        }
        hx += 0.1;
    }
    let f = face + 0.002;

    // A handsaw, with its toothed blade tapering to the left.
    let pts = [(0.14, 1.34), (0.74, 1.5), (0.74, 1.38), (0.14, 1.32)];
    let poly: Vec<(f32, f32)> = pts
        .iter()
        .map(|&(px, pz)| r.projection.project((x + px, f, pz)))
        .collect();
    r.polygon(&poly, STEEL);
    r.on_front(f, (x + 0.74, x + 0.9), (1.36, 1.5), BARK);
    // A hammer.
    r.on_front(f, (x + 1.0, x + 1.05), (1.14, 1.5), BARK);
    r.on_front(f, (x + 0.94, x + 1.16), (1.44, 1.54), IRON);
    // A wrench and pliers.
    r.on_front(f, (x + 1.3, x + 1.36), (1.1, 1.5), STEEL);
    r.on_front(f, (x + 1.26, x + 1.4), (1.46, 1.54), STEEL);
    r.on_front(f, (x + 1.5, x + 1.54), (1.1, 1.36), RED);
    r.on_front(f, (x + 1.58, x + 1.62), (1.1, 1.36), RED);
    r.on_front(f, (x + 1.5, x + 1.62), (1.36, 1.5), STEEL);
    // A tape measure.
    r.on_front(f, (x + 1.68, x + 1.8), (1.2, 1.32), BRASS);
    r.on_front(f, (x + 1.72, x + 1.76), (1.24, 1.28), dark(BRASS));
    // A pencil on two pegs, and the pegs themselves.
    r.on_front(f, (x + 0.2, x + 0.6), (1.12, 1.15), (230, 190, 60));
}

/// The bench end on, with the vise at its near end.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.06), (y0, y1), (0.98, 1.62), PINE);
    for (u, y) in [
        (0.06, y0 + 0.04),
        (0.06, y1 - 0.14),
        (0.44, y0 + 0.04),
        (0.44, y1 - 0.14),
    ] {
        w.block(r, (u, u + 0.1), (y, y + 0.1), (0.0, TOP - 0.1), BARK);
    }
    w.block(r, (0.06, 0.54), (y0 + 0.04, y1 - 0.04), (0.2, 0.26), PINE);
    w.block(r, (0.02, 0.58), (y0, y1), (TOP - 0.1, TOP), PINE);
    w.block(
        r,
        (0.14, 0.4),
        (y1 - 0.34, y1 - 0.12),
        (TOP, TOP + 0.16),
        IRON,
    );
    w.block(
        r,
        (0.2, 0.34),
        (y1 - 0.3, y1 - 0.16),
        (TOP + 0.16, TOP + 0.44),
        PINE,
    );
    w.block(r, (0.1, 0.34), (y0 + 0.2, y0 + 0.58), (TOP, TOP + 0.2), RED);
    w.block(
        r,
        (0.08, 0.38),
        (y0 + 0.16, y0 + 0.62),
        (TOP + 0.2, TOP + 0.26),
        dark(BARK),
    );
    w.block(
        r,
        (0.2, 0.36),
        (y0 + 0.8, y0 + 0.98),
        (TOP, TOP + 0.08),
        (214, 150, 80),
    );
    w.block(
        r,
        (0.46, 0.54),
        (y0 + 0.3, y0 + 0.4),
        (TOP, TOP + 0.14),
        (226, 160, 60),
    );
}

const SAW: gesture::Gesture = gesture::Gesture::new("wood workbench: saw", shape_saw, draw_saw);

const HAMMER: gesture::Gesture =
    gesture::Gesture::new("wood workbench: hammer", shape_hammer, draw_hammer);

/// How far the bench's users stand from its face, in tiles.
const BACK: f32 = 0.38;

pub const USES: Uses = prop(
    &[0.35, 1.0, 1.5],
    &[
        Action::Solo(act(SAW, 0.0, BACK)),
        Action::Solo(act(HAMMER, 0.0, BACK)),
    ],
);

const SAWING: [f32; 4] = [0.18, 0.3, 0.42, 0.3];

fn shape_saw(m: &Moment) -> Shape {
    Shape::one((SAWING[m.f] + 0.04, 0.1, 0.98)).leaning((0.04 * m.f as f32 / 3.0, 0.03))
}

fn draw_saw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let hand = a.hand();
        a.rod(r, hand, (hand.0 + 0.3, hand.1, TOP + 0.06), 0.012, STEEL);
        a.card(
            r,
            (hand.0, hand.1),
            (0.05, 0.05),
            (hand.2 - 0.04, hand.2 + 0.08),
            BARK,
        );
    }
}

const HAMMERING: [f32; 4] = [1.2, 1.0, 0.9, 1.1];

fn shape_hammer(m: &Moment) -> Shape {
    Shape::one((0.28, 0.1, HAMMERING[m.f])).leaning((0.03, 0.0))
}

fn draw_hammer(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let hand = a.hand();
        let head = (hand.0 + 0.04, hand.1, hand.2 + 0.12);
        a.rod(r, hand, head, 0.014, BARK);
        a.card(
            r,
            (head.0, head.1),
            (0.05, 0.12),
            (head.2 - 0.03, head.2 + 0.03),
            IRON,
        );
    }
}
