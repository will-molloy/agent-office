//! A fireplace with a tiled surround and a mantel, a fire that flickers and
//! two ways to stand by it.

use super::decor::{BRASS, BRICK, CREAM, GILT, INK, MAHOGANY, PORCELAIN, WALNUT, disc_front};
use crate::scene::avatar::draw::canvas;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::Piece;
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, Uses, act, prop};

const STONE: Rgb = (156, 150, 142);
const TILE_A: Rgb = (64, 134, 140);
const TILE_B: Rgb = (232, 222, 196);
const POKER: Rgb = (60, 58, 64);

pub static PROP: Prop = Prop {
    name: "carpet: fireplace",
    size: (2.0, 0.55),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// Where an agent stands from the hearth's edge, in tiles.
const STAND: f32 = 0.3;

/// Rubbing hands over the fire.
const WARM: Gesture = Gesture::bare("carpet: warm hands", |m| {
    let rub = [0.0, 0.05, 0.0, -0.05][m.f];
    Shape::both([
        (m.back + 0.1, 0.1 + rub, 0.82),
        (m.back + 0.1, -0.1 - rub, 0.82),
    ])
});

/// Prodding the logs with a poker.
const POKE: Gesture = Gesture::new(
    "carpet: poke fire",
    |m| Shape::one((m.back + 0.06, 0.1, [0.8, 0.74, 0.7, 0.76][m.f])).leaning((0.04, 0.0)),
    |a, r, layer| {
        if layer == Layer::Body {
            let hand = a.hand();
            let tip = (
                hand.0 + 0.2,
                hand.1 - 0.02,
                0.2 + [0.0, 0.05, 0.1, 0.03][a.f()],
            );
            a.rod(r, (hand.0, hand.1, hand.2 + 0.02), tip, 0.017, POKER);
        }
    },
);

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(WARM),
        first: None,
    },
    ..prop(
        &[0.7, 1.3],
        &[
            Action::Solo(act(WARM, 0.0, STAND)),
            Action::Solo(act(POKE, 0.0, STAND)),
        ],
    )
};

/// A hearth with a tiled surround, a mantel with its ornaments and a
/// painting over it, from its back-left corner.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    // The chimney breast, with the firebox cut into it, and the hearth.
    r.cuboid((x + 0.2, x + 1.8), (y, y + 0.3), (0.0, 1.2), BRICK);
    r.cuboid(
        (x + 0.12, x + 1.88),
        (y + 0.28, y + 0.55),
        (0.0, 0.05),
        STONE,
    );
    for row in 0..11 {
        let z = 0.1 + row as f32 * 0.1;
        r.on_front(y + 0.3, (x + 0.2, x + 1.8), (z, z + 0.012), dark(BRICK));
    }

    // Tiles either side of the opening.
    for side in [0.0, 1.0] {
        let tx = x + 0.45 + side * 0.95;
        for i in 0..7 {
            let z = 0.06 + i as f32 * 0.14;
            let colour = if i % 2 == 0 { TILE_A } else { TILE_B };
            r.on_front(y + 0.32, (tx, tx + 0.1), (z, z + 0.13), colour);
            r.on_front(
                y + 0.32,
                (tx + 0.1, tx + 0.2),
                (z, z + 0.13),
                if i % 2 == 0 { TILE_B } else { TILE_A },
            );
        }
    }

    // The firebox, its back wall of firebricks, and the grate.
    r.cuboid((x + 0.7, x + 1.3), (y + 0.3, y + 0.34), (0.05, 0.82), INK);
    r.on_front(y + 0.34, (x + 0.74, x + 1.26), (0.1, 0.78), (82, 40, 34));
    r.on_front(y + 0.34, (x + 0.74, x + 1.26), (0.1, 0.16), (46, 24, 22));
    for (lx, lz) in [(0.78, 0.0), (1.0, 0.04)] {
        r.cuboid(
            (x + lx, x + lx + 0.34),
            (y + 0.4, y + 0.48),
            (0.12 + lz, 0.22 + lz),
            (70, 44, 30),
        );
        r.on_front(
            y + 0.48,
            (x + lx + 0.02, x + lx + 0.14),
            (0.14 + lz, 0.18 + lz),
            (226, 110, 40),
        );
    }
    r.cuboid((x + 0.72, x + 0.78), (y + 0.4, y + 0.5), (0.05, 0.3), INK);
    r.cuboid((x + 1.22, x + 1.28), (y + 0.4, y + 0.5), (0.05, 0.3), INK);

    // The wooden surround, the mantel shelf and the brass fender.
    for px in [x + 0.1, x + 1.5] {
        r.cuboid((px, px + 0.4), (y, y + 0.4), (0.0, 1.12), MAHOGANY);
        r.on_front(
            y + 0.4,
            (px + 0.06, px + 0.34),
            (0.12, 1.02),
            dark(MAHOGANY),
        );
    }
    r.cuboid((x + 0.1, x + 1.9), (y, y + 0.4), (0.9, 1.12), MAHOGANY);
    r.on_front(y + 0.4, (x + 0.5, x + 1.5), (0.84, 0.9), BRASS);
    r.cuboid((x, x + 2.0), (y, y + 0.5), (1.12, 1.2), light(MAHOGANY));
    r.cuboid(
        (x + 0.45, x + 1.55),
        (y + 0.5, y + 0.55),
        (0.05, 0.13),
        BRASS,
    );

    // The overmantel: a gilt-framed landscape in panelling.
    r.cuboid((x + 0.2, x + 1.8), (y, y + 0.2), (1.2, 1.95), WALNUT);
    r.on_front(y + 0.2, (x + 0.34, x + 1.66), (1.3, 1.86), GILT);
    r.on_front(y + 0.2, (x + 0.4, x + 1.6), (1.36, 1.8), (148, 190, 214));
    r.on_front(y + 0.2, (x + 0.4, x + 1.6), (1.36, 1.5), (96, 134, 84));
    r.on_front(y + 0.2, (x + 0.7, x + 1.2), (1.5, 1.6), (84, 120, 76));
    r.on_front(y + 0.2, (x + 1.34, x + 1.46), (1.62, 1.72), (252, 232, 150));

    // On the mantel, a clock, a vase and a pair of candles.
    r.cuboid((x + 0.35, x + 0.58), (y + 0.15, y + 0.3), (1.2, 1.4), BRASS);
    disc_front(r, y + 0.3, (x + 0.465, 1.3), 0.07, CREAM);
    r.cuboid(
        (x + 0.94, x + 1.06),
        (y + 0.15, y + 0.27),
        (1.2, 1.36),
        PORCELAIN,
    );
    r.cuboid(
        (x + 0.97, x + 1.03),
        (y + 0.18, y + 0.24),
        (1.36, 1.44),
        (60, 100, 170),
    );
    for cx in [x + 1.5, x + 1.66] {
        r.cuboid((cx, cx + 0.04), (y + 0.2, y + 0.24), (1.2, 1.34), BRASS);
        r.cuboid(
            (cx + 0.005, cx + 0.035),
            (y + 0.2, y + 0.24),
            (1.34, 1.46),
            CREAM,
        );
        r.on_front(
            y + 0.24,
            (cx + 0.01, cx + 0.03),
            (1.46, 1.5),
            (252, 210, 90),
        );
    }
}

/// The fire's flames, drawn over the logs, which flicker through six frames.
pub static FIRE: Kind = Kind::new("carpet: fire", 6, |theme, scale, frame| {
    let sway = [0.0, 0.04, -0.03, 0.05, -0.05, 0.02][usize::from(frame)];
    let rise = [0.0, 0.05, 0.1, 0.02, 0.08, 0.04][usize::from(frame)];
    canvas(theme, scale, (0.4, 0.8, 0.0), |r| {
        let flames: [(f32, f32, f32, Rgb); 3] = [
            (0.0, 0.5, 0.3, (232, 104, 30)),
            (0.0, 0.4, 0.2, (250, 168, 44)),
            (0.0, 0.26, 0.11, (255, 228, 120)),
        ];
        for (i, (cx, height, half, colour)) in flames.into_iter().enumerate() {
            let tip = cx + sway * (1.0 + i as f32 * 0.5);
            let top = height + rise * (1.0 - i as f32 * 0.25);
            r.quad(
                [
                    (cx - half, 0.0, 0.0),
                    (cx - half * 0.5, 0.0, top * 0.55),
                    (tip, 0.0, top),
                    (cx + half * 0.5, 0.0, top * 0.5),
                ],
                colour,
            );
            r.quad(
                [
                    (cx + half, 0.0, 0.0),
                    (cx + half * 0.6, 0.0, top * 0.5),
                    (tip * 0.8, 0.0, top * 0.85),
                    (cx, 0.0, 0.0),
                ],
                colour,
            );
        }
        let side = [0.18, -0.2][usize::from(frame % 2)];
        let tip = (side, 0.0, 0.3 + rise);
        r.quad(
            [
                (side - 0.06, 0.0, 0.0),
                (side, 0.0, 0.1),
                tip,
                (side + 0.06, 0.0, 0.0),
            ],
            (240, 130, 40),
        );
    })
});

/// The fire in `piece`, a fireplace.
pub fn glow(piece: &Piece) -> Glow {
    let (x, y) = piece.at;
    Glow {
        kind: &FIRE,
        at: (x + 1.0, y + 0.48, 0.18),
        front: piece.foot.y1,
    }
}
