//! A gramophone cabinet with a brass horn and a spinning record, which
//! agents put records on and sway to.

use super::decor::{BRASS, CREAM, INK, MAHOGANY, OAK, disc_flat, disc_front};
use crate::scene::avatar::draw::canvas;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::Piece;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, Uses, act, prop};

const CLOTH: Rgb = (178, 146, 96);
const RED: Rgb = (190, 56, 52);
const VINYL: Rgb = (26, 24, 30);

/// The cabinet's top, and the record's middle in front of its face, in tiles.
const TOP: f32 = 0.78;
const SPIN_AT: (f32, f32) = (0.4, 0.36);

pub static PROP: Prop = Prop {
    name: "carpet: gramophone",
    size: (1.0, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.55),
        draw: side,
    }),
    uses: USES,
};

/// Lowering a record onto the platter in both hands.
const PLACE: Gesture = Gesture::new(
    "carpet: place record",
    |m| {
        let z = [1.06, 1.0, 0.92, 0.86][m.f];
        Shape::both([(m.back + 0.14, 0.1, z), (m.back + 0.14, -0.1, z)])
    },
    |a, r, layer| {
        if layer == Layer::Body {
            let hand = a.hand();
            let (x, y, _) = a.at(hand.0 + 0.04, 0.0, 0.0);
            let z = hand.2 + 0.02;
            disc_flat(r, (x, y), z, 0.16, VINYL);
            disc_flat(r, (x, y), z + 0.002, 0.05, RED);
        }
    },
);

/// Swaying to the music with a foot tapping.
const SWAY: Gesture = Gesture::bare("carpet: sway", |m| Shape {
    head: [0.0, 0.03, 0.0, -0.03][m.f],
    ..Shape::one((0.14, 0.14, 0.72 + [0.0, 0.03, 0.0, 0.03][m.f]))
        .leaning((0.0, [0.0, 0.04, 0.0, 0.04][m.f]))
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(SWAY),
        first: Some(PLACE),
    },
    ..prop(
        &[0.5],
        &[
            Action::Solo(act(SWAY, 0.0, 0.3)),
            Action::Solo(act(PLACE, 0.0, 0.3)),
        ],
    )
};

/// A cabinet with a cloth speaker front, a turntable and a flared brass horn.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.55;

    // The horn, behind the turntable.
    let (hx, plane) = (x + 0.5, y + 0.18);
    r.quad(
        [
            (hx - 0.05, plane, TOP),
            (hx + 0.05, plane, TOP),
            (hx + 0.22, plane, 1.15),
            (hx - 0.22, plane, 1.15),
        ],
        dark(BRASS),
    );
    disc_front(r, plane + 0.01, (hx, 1.3), 0.3, BRASS);
    disc_front(r, plane + 0.012, (hx, 1.3), 0.25, dark(dark(BRASS)));
    disc_front(r, plane + 0.014, (hx + 0.02, 1.28), 0.14, INK);
    r.quad(
        [
            (hx - 0.17, plane + 0.016, 1.42),
            (hx - 0.08, plane + 0.016, 1.5),
            (hx - 0.05, plane + 0.016, 1.47),
            (hx - 0.14, plane + 0.016, 1.39),
        ],
        light(BRASS),
    );

    // The cabinet, its cloth front and its feet.
    r.cuboid(
        (x + 0.05, x + 0.95),
        (y + 0.05, face),
        (0.05, TOP),
        MAHOGANY,
    );
    r.on_front(face, (x + 0.15, x + 0.85), (0.14, 0.62), CLOTH);
    for i in 0..6 {
        let gx = x + 0.15 + i as f32 * 0.12;
        r.on_front(face, (gx, gx + 0.012), (0.14, 0.62), dark(CLOTH));
    }
    for i in 0..3 {
        let gz = 0.26 + i as f32 * 0.14;
        r.on_front(face, (x + 0.15, x + 0.85), (gz, gz + 0.012), dark(CLOTH));
    }
    r.on_front(face, (x + 0.1, x + 0.9), (0.62, 0.68), light(MAHOGANY));
    for fx in [x + 0.08, x + 0.88] {
        r.cuboid(
            (fx, fx + 0.06),
            (face - 0.08, face - 0.02),
            (0.0, 0.05),
            BRASS,
        );
    }
    r.cuboid(
        (x + 0.02, x + 0.98),
        (y + 0.02, face + 0.02),
        (TOP, TOP + 0.04),
        OAK,
    );

    // The turntable, the record on it and the tonearm.
    let z = TOP + 0.045;
    let (cx, cy) = (x + SPIN_AT.0, y + SPIN_AT.1);
    disc_flat(r, (cx, cy), z, 0.3, dark(MAHOGANY));
    disc_flat(r, (cx, cy), z + 0.002, 0.26, VINYL);
    disc_flat(r, (cx, cy), z + 0.003, 0.2, (40, 38, 46));
    disc_flat(r, (cx, cy), z + 0.004, 0.07, RED);
    r.cuboid(
        (x + 0.76, x + 0.84),
        (y + 0.16, y + 0.24),
        (z, z + 0.08),
        BRASS,
    );
    let (px, py) = (x + 0.8, y + 0.2);
    r.quad(
        [
            (px - 0.012, py, z + 0.09),
            (px + 0.012, py, z + 0.09),
            (cx + 0.14, cy + 0.02, z + 0.012),
            (cx + 0.12, cy + 0.0, z + 0.012),
        ],
        light(BRASS),
    );
    r.cuboid(
        (x + 0.84, x + 0.9),
        (y + 0.36, y + 0.4),
        (z, z + 0.04),
        CREAM,
    );
}

/// The cabinet side on, with the horn behind it.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let mid = (y0 + y1) / 2.0;
    w.block(
        r,
        (0.05, 0.5),
        (y0 + 0.05, y1 - 0.05),
        (0.05, TOP),
        MAHOGANY,
    );
    w.block(
        r,
        (0.02, 0.53),
        (y0 + 0.02, y1 - 0.02),
        (TOP, TOP + 0.04),
        OAK,
    );
    let (c0, c1) = w.out(0.1, 0.45);
    let cx = f32::midpoint(c0, c1);
    disc_flat(r, (cx, mid), TOP + 0.045, 0.2, VINYL);
    disc_flat(r, (cx, mid), TOP + 0.05, 0.06, RED);
    disc_front(r, mid + 0.05, (cx, 1.2), 0.28, BRASS);
    disc_front(r, mid + 0.052, (cx, 1.2), 0.23, dark(dark(BRASS)));
    let (s0, s1) = w.out(0.2, 0.3);
    r.cuboid(
        (s0, s1),
        (mid - 0.04, mid + 0.04),
        (TOP + 0.04, 0.95),
        BRASS,
    );
}

/// A bright line sweeping round the record, a quarter turn a frame.
pub static RECORD: Kind = Kind::new("carpet: record", 4, |theme, scale, frame| {
    canvas(theme, scale, (0.3, 0.3, 0.3), |r| {
        let angle = f32::from(frame) * std::f32::consts::FRAC_PI_2 + 0.5;
        let (dx, dy) = (angle.cos(), angle.sin());
        let at = |d: f32, w: f32| (dx * d - dy * w, dy * d + dx * w, 0.0);
        r.quad(
            [
                at(0.09, -0.012),
                at(0.19, -0.012),
                at(0.19, 0.012),
                at(0.09, 0.012),
            ],
            (88, 86, 98),
        );
        let (px, py) = (-dy * 0.0 + dx * 0.15, dy * 0.15);
        r.flat(
            (px - 0.012, px + 0.012),
            (py - 0.012, py + 0.012),
            0.0,
            CREAM,
        );
    })
});

/// The record turning in `piece`, a gramophone.
pub fn glow(piece: &Piece) -> Glow {
    let (x, y) = piece.at;
    Glow {
        kind: &RECORD,
        at: (x + SPIN_AT.0, y + SPIN_AT.1, TOP + 0.05),
        front: piece.foot.y1,
    }
}
