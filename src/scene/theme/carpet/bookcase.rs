//! A tall library bookcase with a brass rail and a ladder, which agents
//! take books down from and read.

use super::decor::{BRASS, INK, MAHOGANY, SPINES, books};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::Layer;
use crate::scene::gesture::shape::Shape;
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

const RUNG: Rgb = (196, 154, 104);
const SHELVES: [f32; 5] = [0.16, 0.56, 0.96, 1.36, 1.76];
const HEIGHT: f32 = 1.95;

/// Where the book an agent takes stands on the shelf, across from it, and how
/// high up, in tiles.
const BOOK_U: f32 = 0.0;
const BOOK_Z: (f32, f32) = (1.4, 1.74);

pub static PROP: Prop = Prop {
    name: "carpet: library bookcase",
    size: (1.9, 0.45),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

/// Reaching up for a book on a high shelf and drawing it out.
const TAKE_BOOK: Gesture = Gesture::new(
    "carpet: take book",
    |m| {
        Shape::one(match m.f {
            0 => (m.back, BOOK_U, 1.3),
            1 => (m.back - 0.02, BOOK_U, 1.5),
            2 => (m.back + 0.1, BOOK_U, 1.28),
            _ => (0.14, 0.12, 0.9),
        })
    },
    |a, r, layer| {
        let (f, hand, back) = (a.f(), a.hand(), a.back());
        match layer {
            Layer::Behind if f > 0 => {
                a.block(
                    r,
                    (back + 0.015, back + 0.025),
                    (BOOK_U - 0.05, BOOK_U + 0.05),
                    BOOK_Z,
                    dark(MAHOGANY),
                );
            }
            Layer::Body if f > 1 => {
                let us = (hand.1 - 0.03, hand.1 + 0.03);
                a.block(
                    r,
                    (hand.0, hand.0 + 0.2),
                    us,
                    (hand.2 - 0.14, hand.2 + 0.14),
                    SPINES[3],
                );
            }
            _ => {}
        }
    },
);

/// Reading a book held open, turning a page.
pub const READ: Gesture = Gesture::bare("carpet: read book", |m| {
    let turning = [
        (0.18, 0.17, 0.8),
        (0.2, 0.06, 0.84),
        (0.2, -0.04, 0.84),
        (0.18, 0.17, 0.8),
    ];
    Shape {
        head: [0.0, 0.03, -0.03, 0.0][m.f],
        ..Shape::both([turning[m.f], (0.18, -0.17, 0.8)])
    }
});

const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(READ),
        first: None,
    },
    ..prop(
        &[0.5, 1.0],
        &[Action::Solo(act(TAKE_BOOK, 0.0, REACH_BACK))],
    )
};

/// Five shelves of books between mahogany sides, a brass rail and a ladder.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.45;
    r.cuboid((x, x + 1.9), (y, face), (0.0, 0.14), dark(MAHOGANY));
    r.cuboid(
        (x, x + 1.9),
        (y, y + 0.06),
        (0.14, HEIGHT - 0.07),
        dark(dark(MAHOGANY)),
    );
    for sx in [x, x + 1.8] {
        r.cuboid((sx, sx + 0.1), (y, face), (0.14, HEIGHT - 0.07), MAHOGANY);
    }
    r.cuboid(
        (x, x + 1.9),
        (y, face),
        (HEIGHT - 0.07, HEIGHT),
        light(MAHOGANY),
    );
    let plane = face - 0.02;
    for &shelf in &SHELVES {
        r.cuboid(
            (x + 0.05, x + 1.85),
            (y + 0.04, face),
            (shelf - 0.03, shelf + 0.01),
            light(MAHOGANY),
        );
    }
    for (i, pair) in SHELVES.windows(2).enumerate() {
        books(
            r,
            plane,
            (x + 0.12, x + 1.78),
            (pair[0] + 0.03, pair[1] - 0.05),
            i * 2,
        );
    }

    // A few things between the books: a bust and a pair of brass bookends.
    r.cuboid(
        (x + 1.04, x + 1.18),
        (y + 0.2, y + 0.34),
        (SHELVES[1] + 0.03, SHELVES[1] + 0.12),
        (200, 196, 188),
    );
    r.cuboid(
        (x + 1.07, x + 1.15),
        (y + 0.23, y + 0.31),
        (SHELVES[1] + 0.12, SHELVES[1] + 0.3),
        (214, 208, 198),
    );
    r.on_front(
        face - 0.01,
        (x + 0.3, x + 0.34),
        (SHELVES[2] + 0.03, SHELVES[2] + 0.2),
        BRASS,
    );
    r.on_front(
        face - 0.01,
        (x + 0.78, x + 0.8),
        (SHELVES[3] + 0.03, SHELVES[3] + 0.3),
        INK,
    );

    // A brass rail the ladder hangs from, and the ladder.
    r.cuboid(
        (x + 0.02, x + 1.88),
        (face, face + 0.025),
        (1.72, 1.75),
        BRASS,
    );
    let rail_foot = face + 0.1;
    for lx in [x + 1.5, x + 1.74] {
        r.quad(
            [
                (lx, face + 0.03, 1.72),
                (lx + 0.035, face + 0.03, 1.72),
                (lx + 0.035, rail_foot, 0.0),
                (lx, rail_foot, 0.0),
            ],
            RUNG,
        );
    }
    for k in 0..8 {
        let z = 0.18 + k as f32 * 0.2;
        let at = face + 0.03 + (1.72 - z) / 1.72 * 0.07;
        r.quad(
            [
                (x + 1.5, at, z + 0.02),
                (x + 1.775, at, z + 0.02),
                (x + 1.775, at, z - 0.02),
                (x + 1.5, at, z - 0.02),
            ],
            light(RUNG),
        );
    }
}
