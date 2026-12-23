//! A drafting table with a tilted board and a blueprint, which agents draw
//! at.

use super::decor::{BRASS, CREAM, INK, OAK, WALNUT};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, Uses, act, prop};

const BLUEPRINT: Rgb = (56, 98, 164);
const LINE: Rgb = (214, 230, 250);

/// The board's height at its back and front edges, in tiles, and how far it
/// runs from the table's back to its front.
const HIGH: f32 = 1.12;
const LOW: f32 = 0.86;
const REACH: (f32, f32) = (0.15, 0.6);

/// How far from the table's face an agent stands to draw.
const DRAW_BACK: f32 = 0.1;

pub static PROP: Prop = Prop {
    name: "carpet: drawing table",
    size: (1.5, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.9),
        draw: side,
    }),
    uses: USES,
};

/// How high the board is `d` tiles in from the table's back.
fn board_z(d: f32) -> f32 {
    HIGH - (d - REACH.0) / (REACH.1 - REACH.0) * (HIGH - LOW)
}

/// Drawing a line across the plan with a pencil, the line growing behind it.
const DRAW: Gesture = Gesture::new(
    "carpet: draw plan",
    |m| {
        let u = [0.04, 0.14, 0.24, 0.34][m.f];
        Shape::one((m.back + 0.3, u, board_z(0.5) + 0.04)).leaning((0.06, 0.02))
    },
    |a, r, layer| {
        let hand = a.hand();
        match layer {
            Layer::Behind => {
                let (x0, y, _) = a.at(hand.0, 0.0, 0.0);
                let (x1, ..) = a.at(hand.0, hand.1, 0.0);
                let d = 0.7 + a.back() - hand.0;
                let z = board_z(d.clamp(REACH.0, REACH.1)) + 0.002;
                r.quad(
                    [
                        (x0, y - 0.008, z),
                        (x1, y - 0.008, z),
                        (x1, y + 0.008, z),
                        (x0, y + 0.008, z),
                    ],
                    LINE,
                );
            }
            Layer::Body => {
                let tip = (hand.0 + 0.01, hand.1, hand.2 - 0.02);
                a.rod(
                    r,
                    tip,
                    (hand.0 - 0.06, hand.1 + 0.07, hand.2 + 0.12),
                    0.01,
                    (220, 170, 60),
                );
            }
            Layer::Front => {}
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(DRAW),
    },
    ..prop(
        &[0.45, 1.05],
        &[
            Action::Solo(act(DRAW, 0.0, DRAW_BACK)),
            Action::Solo(act(crate::scene::gesture::WATCH, 0.0, 0.7)),
        ],
    )
};

/// A tilted board on iron legs, a blueprint, a T-square, a pencil ledge and
/// an adjustable lamp.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.7;
    for (lx, ly, h) in [
        (x + 0.1, y + 0.2, HIGH - 0.06),
        (x + 1.3, y + 0.2, HIGH - 0.06),
        (x + 0.1, y + 0.56, LOW - 0.06),
        (x + 1.3, y + 0.56, LOW - 0.06),
    ] {
        r.cuboid((lx, lx + 0.07), (ly, ly + 0.07), (0.0, h), dark(INK));
    }
    r.cuboid(
        (x + 0.1, x + 1.4),
        (y + 0.2, y + 0.26),
        (0.34, 0.38),
        dark(INK),
    );
    let (z_back, z_front) = (board_z(0.2), board_z(0.62));
    r.quad(
        [
            (x + 0.04, y + 0.2, z_back),
            (x + 1.46, y + 0.2, z_back),
            (x + 1.46, y + 0.62, z_front),
            (x + 0.04, y + 0.62, z_front),
        ],
        OAK,
    );
    r.on_front(
        y + 0.62,
        (x + 0.04, x + 1.46),
        (z_front - 0.05, z_front),
        dark(OAK),
    );

    // The plan, its drawn lines and the T-square.
    let inset = |dx: f32, d: f32| (x + dx, y + d, board_z(d) + 0.002);
    r.quad(
        [
            inset(0.14, 0.26),
            inset(1.36, 0.26),
            inset(1.36, 0.58),
            inset(0.14, 0.58),
        ],
        BLUEPRINT,
    );
    for k in 0..4 {
        let d = 0.31 + k as f32 * 0.07;
        r.quad(
            [
                inset(0.22, d),
                inset(1.0 - k as f32 * 0.1, d),
                inset(1.0 - k as f32 * 0.1, d + 0.012),
                inset(0.22, d + 0.012),
            ],
            LINE,
        );
    }
    for k in 0..3 {
        let dx = 0.3 + k as f32 * 0.22;
        r.quad(
            [
                inset(dx, 0.31),
                inset(dx + 0.012, 0.31),
                inset(dx + 0.012, 0.52),
                inset(dx, 0.52),
            ],
            LINE,
        );
    }
    r.quad(
        [
            inset(1.08, 0.3),
            inset(1.28, 0.3),
            inset(1.28, 0.52),
            inset(1.08, 0.52),
        ],
        LINE,
    );
    r.quad(
        [
            inset(1.1, 0.32),
            inset(1.26, 0.32),
            inset(1.26, 0.5),
            inset(1.1, 0.5),
        ],
        BLUEPRINT,
    );
    let rule = 0.44;
    r.quad(
        [
            inset(0.04, rule),
            inset(1.46, rule),
            inset(1.46, rule + 0.04),
            inset(0.04, rule + 0.04),
        ],
        WALNUT,
    );

    // A ledge of pencils, and the lamp clamped to the right-hand edge.
    r.cuboid(
        (x + 0.14, x + 1.0),
        (face - 0.1, face - 0.04),
        (LOW - 0.1, LOW - 0.04),
        dark(OAK),
    );
    for (i, colour) in [(200, 60, 60), (220, 170, 60), (60, 120, 200)]
        .into_iter()
        .enumerate()
    {
        let px = x + 0.2 + i as f32 * 0.08;
        r.cuboid(
            (px, px + 0.02),
            (face - 0.09, face - 0.05),
            (LOW - 0.04, LOW + 0.02),
            colour,
        );
    }
    r.cuboid(
        (x + 1.42, x + 1.48),
        (y + 0.3, y + 0.36),
        (HIGH, HIGH + 0.04),
        BRASS,
    );
    r.quad(
        [
            (x + 1.43, y + 0.33, HIGH),
            (x + 1.47, y + 0.33, HIGH),
            (x + 1.34, y + 0.33, 1.46),
            (x + 1.3, y + 0.33, 1.46),
        ],
        BRASS,
    );
    r.cuboid(
        (x + 1.12, x + 1.4),
        (y + 0.26, y + 0.4),
        (1.4, 1.5),
        (46, 88, 64),
    );
    r.on_front(
        y + 0.4,
        (x + 1.14, x + 1.38),
        (1.4, 1.43),
        light((46, 88, 64)),
    );
    r.cuboid((x + 1.2, x + 1.3), (y + 0.3, y + 0.36), (1.38, 1.4), CREAM);
}

/// A smaller table standing across the wall, its board tilting down towards
/// the room.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let (x0, x1) = w.out(0.05, 0.85);
    let (back, front) = (y0 + 0.14, y1 - 0.16);
    for (ly, h) in [(back, HIGH - 0.06), (front, LOW - 0.06)] {
        for lx in [x0 + 0.02, x1 - 0.08] {
            r.cuboid((lx, lx + 0.06), (ly, ly + 0.06), (0.0, h), dark(INK));
        }
    }
    r.cuboid(
        (x0 + 0.02, x1 - 0.02),
        (back, back + 0.06),
        (0.36, 0.4),
        dark(INK),
    );
    let (top, low) = (HIGH, LOW);
    r.quad(
        [
            (x0, y0 + 0.1, top),
            (x1, y0 + 0.1, top),
            (x1, y1 - 0.08, low),
            (x0, y1 - 0.08, low),
        ],
        OAK,
    );
    r.on_front(y1 - 0.08, (x0, x1), (low - 0.05, low), dark(OAK));
    let inset = |x: f32, t: f32| {
        (
            x,
            y0 + 0.1 + t * (y1 - y0 - 0.18),
            top - t * (top - low) + 0.002,
        )
    };
    r.quad(
        [
            inset(x0 + 0.06, 0.15),
            inset(x1 - 0.06, 0.15),
            inset(x1 - 0.06, 0.85),
            inset(x0 + 0.06, 0.85),
        ],
        BLUEPRINT,
    );
    for k in 0..4 {
        let t = 0.25 + k as f32 * 0.14;
        r.quad(
            [
                inset(x0 + 0.1, t),
                inset(x1 - 0.12 - k as f32 * 0.05, t),
                inset(x1 - 0.12 - k as f32 * 0.05, t + 0.02),
                inset(x0 + 0.1, t + 0.02),
            ],
            LINE,
        );
    }
    let lamp = x0 + 0.08;
    r.cuboid(
        (lamp - 0.03, lamp + 0.03),
        (back, back + 0.06),
        (HIGH, 1.46),
        BRASS,
    );
    r.cuboid(
        (lamp - 0.1, lamp + 0.1),
        (back - 0.04, back + 0.1),
        (1.4, 1.5),
        (46, 88, 64),
    );
}
