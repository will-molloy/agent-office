//! Gilt-framed paintings over a console table, which agents step back to
//! admire and straighten.

use super::decor::{BRASS, CREAM, GILT, INK, MAHOGANY, PORCELAIN, disc_front};
use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Play, Uses, act, prop};

const SKY: Rgb = (150, 192, 214);
const HILL: Rgb = (96, 134, 84);

pub static PROP: Prop = Prop {
    name: "carpet: gallery",
    size: (1.8, 0.3),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// How far from the console's face an agent stands, in tiles.
const STAND: f32 = 0.3;

/// Reaching up over the console to set a frame straight.
const STRAIGHTEN: Gesture = Gesture::bare("carpet: straighten picture", |m| {
    let tilt = [0.0, 0.03, -0.03, 0.0][m.f];
    Shape::one((m.back + 0.24, tilt, 1.26 + tilt)).leaning((0.05, 0.0))
});

/// Standing back with hands clasped behind, the head tilting to take in a
/// picture.
const ADMIRE: Gesture = Gesture::bare("carpet: admire picture", |m| Shape {
    head: [0.0, 0.015, 0.03, 0.015][m.f],
    ..Shape::both([(-0.12, 0.1, 0.56), (-0.12, -0.1, 0.56)])
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(ADMIRE),
        first: Some(STRAIGHTEN),
    },
    ..prop(
        &[0.5, 1.3],
        &[
            Action::Solo(act(ADMIRE, 0.0, STAND)),
            Action::Solo(act(STRAIGHTEN, 0.0, STAND)),
        ],
    )
};

/// A console table with a vase and lamp, under a landscape, an oval portrait
/// and a still life.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.3;
    for lx in [x + 0.06, x + 1.66] {
        r.cuboid(
            (lx, lx + 0.08),
            (face - 0.1, face - 0.02),
            (0.0, DESK_TOP - 0.06),
            dark(MAHOGANY),
        );
        r.cuboid(
            (lx, lx + 0.08),
            (y + 0.04, y + 0.12),
            (0.0, DESK_TOP - 0.06),
            dark(MAHOGANY),
        );
    }
    r.cuboid(
        (x, x + 1.8),
        (y + 0.02, face),
        (DESK_TOP - 0.1, DESK_TOP),
        MAHOGANY,
    );
    r.on_front(
        face,
        (x + 0.06, x + 1.74),
        (DESK_TOP - 0.06, DESK_TOP - 0.03),
        GILT,
    );

    // On the table: a vase of flowers, a pair of books and a candlestick.
    r.cuboid(
        (x + 0.2, x + 0.34),
        (y + 0.1, y + 0.24),
        (DESK_TOP, DESK_TOP + 0.2),
        (60, 100, 170),
    );
    r.cuboid(
        (x + 0.22, x + 0.32),
        (y + 0.12, y + 0.22),
        (DESK_TOP + 0.2, DESK_TOP + 0.26),
        PORCELAIN,
    );
    for (dx, dz, colour) in [
        (-0.04, 0.0, (214, 80, 96)),
        (0.04, 0.06, (240, 190, 70)),
        (0.12, -0.02, (230, 120, 150)),
        (0.0, 0.12, (214, 80, 96)),
    ] {
        let fx = x + 0.25 + dx;
        r.cuboid(
            (fx, fx + 0.06),
            (y + 0.14, y + 0.2),
            (DESK_TOP + 0.26 + dz, DESK_TOP + 0.34 + dz),
            colour,
        );
    }
    r.cuboid(
        (x + 0.8, x + 1.04),
        (y + 0.1, y + 0.24),
        (DESK_TOP, DESK_TOP + 0.06),
        (124, 44, 46),
    );
    r.cuboid(
        (x + 0.82, x + 1.02),
        (y + 0.11, y + 0.23),
        (DESK_TOP + 0.06, DESK_TOP + 0.11),
        (46, 64, 112),
    );
    r.cuboid(
        (x + 1.5, x + 1.54),
        (y + 0.14, y + 0.18),
        (DESK_TOP, DESK_TOP + 0.24),
        BRASS,
    );
    r.cuboid(
        (x + 1.505, x + 1.535),
        (y + 0.145, y + 0.175),
        (DESK_TOP + 0.24, DESK_TOP + 0.36),
        CREAM,
    );

    // The paintings on the wall behind, each in a gilt frame.
    let wall = y + 0.04;
    r.on_front(wall, (x + 0.1, x + 0.86), (1.0, 1.58), GILT);
    r.on_front(wall, (x + 0.15, x + 0.81), (1.05, 1.53), SKY);
    r.on_front(wall, (x + 0.15, x + 0.81), (1.05, 1.28), HILL);
    r.on_front(wall, (x + 0.3, x + 0.55), (1.26, 1.34), dark(HILL));
    r.on_front(wall, (x + 0.62, x + 0.72), (1.38, 1.46), (252, 232, 150));
    r.cuboid(
        (x + 0.3, x + 0.66),
        (y + 0.02, y + 0.07),
        (1.58, 1.61),
        BRASS,
    );
    disc_front(r, wall, (x + 1.2, 1.3), 0.3, GILT);
    disc_front(r, wall + 0.002, (x + 1.2, 1.3), 0.26, (84, 62, 52));
    disc_front(r, wall + 0.004, (x + 1.2, 1.4), 0.07, (232, 196, 160));
    r.on_front(wall + 0.006, (x + 1.1, x + 1.3), (1.1, 1.3), (50, 54, 66));
    r.on_front(wall, (x + 1.42, x + 1.72), (1.14, 1.5), GILT);
    r.on_front(wall, (x + 1.46, x + 1.68), (1.18, 1.46), (210, 190, 140));
    r.on_front(wall, (x + 1.52, x + 1.62), (1.2, 1.3), (176, 60, 56));
    r.on_front(wall, (x + 1.54, x + 1.6), (1.3, 1.36), (90, 130, 70));
    r.on_front(wall, (x + 1.5, x + 1.64), (1.19, 1.21), INK);
}
