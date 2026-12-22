//! A grandfather clock with a swinging pendulum, which agents wind and check
//! their watches by.

use super::decor::{BRASS, CREAM, INK, WALNUT, disc_front};
use crate::scene::avatar::draw::canvas;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::Piece;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::uses::{Action, Play, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "carpet: grandfather clock",
    size: (0.75, 0.45),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.75, 0.45),
        draw: side,
    }),
    uses: USES,
};

/// Turning the key in the dial.
const WIND: Gesture = Gesture::new(
    "carpet: wind clock",
    |m| {
        let turn = [(0.03, 1.5), (0.0, 1.54), (-0.03, 1.5), (0.0, 1.46)][m.f];
        Shape::one((m.back - 0.03, turn.0, turn.1))
    },
    |a, r, layer| {
        if layer == Layer::Front {
            let hand = a.hand();
            a.block(
                r,
                (hand.0 - 0.02, hand.0 + 0.02),
                (hand.1 - 0.04, hand.1 + 0.04),
                (hand.2 - 0.01, hand.2 + 0.01),
                BRASS,
            );
        }
    },
);

/// Holding up a pocket watch to read it.
const CHECK: Gesture = Gesture::new(
    "carpet: check watch",
    |m| {
        let tilt = [0.0, 0.02, 0.02, 0.0][m.f];
        Shape {
            head: tilt,
            ..Shape::one((0.16, 0.12, [0.92, 1.0, 1.0, 0.94][m.f]))
        }
    },
    |a, r, layer| {
        if layer == Layer::Front {
            let hand = a.hand();
            let (x, y, z) = a.at(hand.0 + 0.03, hand.1, hand.2 + 0.07);
            r.cuboid(
                (x - 0.04, x + 0.04),
                (y - 0.01, y + 0.02),
                (z - 0.04, z + 0.04),
                BRASS,
            );
            r.on_front(
                y + 0.02,
                (x - 0.025, x + 0.025),
                (z - 0.025, z + 0.025),
                CREAM,
            );
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(CHECK),
    },
    ..prop(
        &[0.375],
        &[
            Action::Solo(act(WIND, 0.0, 0.3)),
            Action::Solo(act(CHECK, 0.0, 0.5)),
        ],
    )
};

/// A tall case with a glazed waist, a dial in its hood and a brass finial.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.45;
    r.cuboid((x, x + 0.75), (y, face), (0.0, 0.07), dark(WALNUT));
    r.cuboid((x + 0.04, x + 0.71), (y, face - 0.02), (0.07, 0.42), WALNUT);
    r.on_front(
        face - 0.02,
        (x + 0.14, x + 0.61),
        (0.14, 0.34),
        dark(WALNUT),
    );
    r.cuboid(
        (x + 0.08, x + 0.67),
        (y + 0.02, face - 0.04),
        (0.42, 1.32),
        WALNUT,
    );
    r.on_front(face - 0.04, (x + 0.17, x + 0.58), (0.52, 1.24), BRASS);
    r.on_front(face - 0.04, (x + 0.2, x + 0.55), (0.55, 1.21), INK);
    r.cuboid((x + 0.04, x + 0.71), (y, face), (1.32, 1.4), light(WALNUT));
    r.cuboid(
        (x + 0.06, x + 0.69),
        (y + 0.02, face - 0.02),
        (1.4, 1.86),
        WALNUT,
    );
    r.cuboid(
        (x + 0.12, x + 0.63),
        (y + 0.04, face - 0.04),
        (1.86, 1.93),
        light(WALNUT),
    );
    let (cx, cz) = (x + 0.375, 1.62);
    disc_front(r, face - 0.02, (cx, cz), 0.2, BRASS);
    disc_front(r, face - 0.02, (cx, cz), 0.17, CREAM);
    let plane = face - 0.02;
    for (dx, dz) in [(0.0, 0.14), (0.0, -0.14), (0.105, 0.0), (-0.105, 0.0)] {
        r.on_front(
            plane,
            (cx + dx - 0.01, cx + dx + 0.01),
            (cz + dz - 0.012, cz + dz + 0.012),
            INK,
        );
    }

    // Hands at ten past ten.
    r.quad(
        [
            (cx, plane, cz),
            (cx - 0.02, plane, cz + 0.03),
            (cx - 0.07, plane, cz + 0.08),
            (cx - 0.01, plane, cz + 0.01),
        ],
        INK,
    );
    r.quad(
        [
            (cx, plane, cz),
            (cx + 0.01, plane, cz + 0.03),
            (cx + 0.07, plane, cz + 0.11),
            (cx + 0.02, plane, cz),
        ],
        INK,
    );
    r.cuboid((x + 0.33, x + 0.42), (y + 0.1, y + 0.2), (1.93, 2.0), BRASS);
}

/// The clock side on: its base, narrow waist and deeper hood.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.45), (y0, y1), (0.0, 0.07), dark(WALNUT));
    w.block(
        r,
        (0.02, 0.43),
        (y0 + 0.04, y1 - 0.04),
        (0.07, 0.42),
        WALNUT,
    );
    w.block(
        r,
        (0.04, 0.41),
        (y0 + 0.08, y1 - 0.08),
        (0.42, 1.32),
        WALNUT,
    );
    w.block(
        r,
        (0.0, 0.45),
        (y0 + 0.04, y1 - 0.04),
        (1.32, 1.4),
        light(WALNUT),
    );
    w.block(r, (0.02, 0.43), (y0 + 0.06, y1 - 0.06), (1.4, 1.86), WALNUT);
    w.block(
        r,
        (0.06, 0.39),
        (y0 + 0.12, y1 - 0.12),
        (1.86, 1.93),
        light(WALNUT),
    );
    w.block(r, (0.18, 0.27), (y0 + 0.33, y0 + 0.42), (1.93, 2.0), BRASS);
}

/// The pendulum, which swings left, centre, right and centre, drawn from its
/// pivot.
pub static PENDULUM: Kind = Kind::new("carpet: pendulum", 4, |theme, scale, frame| {
    let swing = [-0.06, 0.0, 0.06, 0.0][usize::from(frame)];
    canvas(theme, scale, (0.2, 0.05, 0.6), |r| {
        r.quad(
            [
                (-0.01, 0.0, 0.0),
                (0.01, 0.0, 0.0),
                (swing + 0.01, 0.0, -0.5),
                (swing - 0.01, 0.0, -0.5),
            ],
            BRASS,
        );
        disc_front(r, 0.0, (swing, -0.52), 0.07, BRASS);
        disc_front(r, 0.0, (swing, -0.52), 0.04, light(BRASS));
    })
});

/// The pendulum in `piece`, a grandfather clock.
pub fn glow(piece: &Piece) -> Glow {
    let (x, y) = piece.at;
    Glow {
        kind: &PENDULUM,
        at: (x + 0.375, y + 0.41, 1.2),
        front: piece.foot.y1,
    }
}
