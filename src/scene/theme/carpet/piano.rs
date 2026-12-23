//! An upright piano with a score on its stand, which agents play.

use super::decor::{BRASS, CREAM, GILT, INK, PORCELAIN};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const CASE: Rgb = (50, 38, 40);

pub static PROP: Prop = Prop {
    name: "carpet: piano",
    size: (1.7, 0.7),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// Both hands running up and down the keys, the head swaying with them.
const PLAY: Gesture = Gesture::new(
    "carpet: play piano",
    |m| {
        let right = [0.1, 0.2, 0.3, 0.2][m.f];
        let left = [-0.1, -0.22, -0.1, -0.28][m.f];
        let (dip_r, dip_l) = if m.f % 2 == 0 {
            (0.8, 0.84)
        } else {
            (0.84, 0.8)
        };
        Shape {
            head: [0.0, 0.03, 0.0, -0.03][m.f],
            ..Shape::both([(m.back + 0.1, right, dip_r), (m.back + 0.1, left, dip_l)])
                .leaning((0.04, 0.0))
        }
    },
    |_, _, _| {},
);

/// Reaching up to turn the page of the score.
const TURN_PAGE: Gesture = Gesture::bare("carpet: turn page", |m| {
    let at = [(0.2, 0.9), (0.08, 1.04), (-0.12, 1.1), (0.0, 0.9)][m.f];
    Shape::both([(m.back + 0.28, at.0, at.1), (m.back + 0.28, -0.2, 0.82)])
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(PLAY),
        first: None,
    },
    ..prop(
        &[0.85],
        &[
            Action::Solo(act(PLAY, 0.0, REACH_BACK)),
            Action::Solo(act(TURN_PAGE, 0.0, REACH_BACK)),
        ],
    )
};

/// A dark upright with a keyboard, a music stand and brass candle sconces.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.5;
    r.cuboid((x + 0.04, x + 1.66), (y, face), (0.0, 0.1), dark(CASE));
    r.cuboid((x, x + 1.7), (y, face), (0.1, 1.38), CASE);
    r.cuboid(
        (x - 0.0, x + 1.7),
        (y, face + 0.03),
        (1.38, 1.44),
        light(CASE),
    );
    r.on_front(face, (x + 0.12, x + 1.58), (0.14, 0.62), dark(CASE));
    for k in 0..5 {
        let px = x + 0.26 + k as f32 * 0.3;
        r.on_front(face, (px, px + 0.24), (0.2, 0.56), light(CASE));
    }

    // The keyboard shelf, white keys and the black keys between them.
    r.cuboid((x + 0.08, x + 1.62), (face, y + 0.62), (0.7, 0.76), CASE);
    let keys = (y + 0.56, y + 0.62);
    r.cuboid((x + 0.14, x + 1.56), keys, (0.76, 0.78), CREAM);
    for k in 0..28 {
        let kx = x + 0.14 + k as f32 * 0.0507;
        r.on_front(y + 0.62, (kx, kx + 0.004), (0.76, 0.78), (150, 140, 120));
        if !matches!(k % 7, 2 | 6) {
            r.cuboid(
                (kx + 0.036, kx + 0.066),
                (y + 0.56, y + 0.6),
                (0.78, 0.82),
                INK,
            );
        }
    }
    r.on_front(face, (x + 0.08, x + 1.62), (0.8, 0.9), dark(CASE));
    r.on_front(face, (x + 0.7, x + 1.0), (0.82, 0.88), GILT);

    // The music stand with an open score, and the sconces either side.
    let plane = y + 0.42;
    r.quad(
        [
            (x + 0.5, plane, 1.14),
            (x + 1.2, plane, 1.14),
            (x + 1.2, y + 0.5, 0.92),
            (x + 0.5, y + 0.5, 0.92),
        ],
        PORCELAIN,
    );
    for row in 0..4 {
        let z = 0.96 + row as f32 * 0.045;
        let at = y + 0.5 - (z - 0.92) * 0.36;
        r.on_front(at, (x + 0.55, x + 1.15), (z, z + 0.008), (110, 106, 116));
        for note in 0..5 {
            let nx = x + 0.6 + note as f32 * 0.11 + row as f32 * 0.02;
            r.on_front(at, (nx, nx + 0.02), (z + 0.006, z + 0.022), INK);
        }
    }
    for sx in [x + 0.14, x + 1.52] {
        r.cuboid(
            (sx, sx + 0.04),
            (face - 0.02, face + 0.04),
            (1.0, 1.08),
            BRASS,
        );
        r.cuboid(
            (sx + 0.005, sx + 0.035),
            (face, face + 0.03),
            (1.08, 1.22),
            CREAM,
        );
        r.on_front(
            face + 0.03,
            (sx + 0.012, sx + 0.028),
            (1.22, 1.27),
            (252, 214, 96),
        );
    }
    for px in [x + 0.8, x + 0.9] {
        r.cuboid((px, px + 0.05), (y + 0.4, y + 0.56), (0.0, 0.05), BRASS);
    }
}
