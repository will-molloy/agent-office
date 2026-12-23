//! A bookshelf, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

/// A bookshelf of three shelves of books.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 1.6), (y, y + 0.4), (0.0, 1.6), p.wood);
    for shelf in 0..3 {
        let z = 0.12 + shelf as f32 * 0.5;
        for (i, book) in p.books.into_iter().enumerate() {
            let bx = x + 0.12 + i as f32 * 0.28;
            let top = z + 0.36 - (i % 2) as f32 * 0.06;
            r.on_front(y + 0.4, (bx, bx + 0.2), (z, top), book);
        }
    }
}

const BOOK: Rgb = (230, 190, 70);

/// Where the book a reader takes stands on the shelf, across from it, in tiles.
const BOOK_U: f32 = 0.38;

/// A gesture at the bookshelf.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    PullBook,
    ReadBook,
}

pub static PROP: Prop = Prop {
    name: "bookshelf",
    size: (1.6, 0.4),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

const PULL_BOOK: gesture::Gesture = gesture::Gesture::new(
    "bookshelf: pull book",
    |m| shape(Gesture::PullBook, m),
    |a, r, layer| draw(Gesture::PullBook, a, r, layer),
);

const READ_BOOK: gesture::Gesture = gesture::Gesture::new(
    "bookshelf: read book",
    |m| shape(Gesture::ReadBook, m),
    |a, r, layer| draw(Gesture::ReadBook, a, r, layer),
);

pub const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: Some(READ_BOOK),
        first: None,
    },
    ..prop(&[0.4], &[Action::Solo(act(PULL_BOOK, 0.0, REACH_BACK))])
};

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::PullBook => Shape::one(match f {
            0 => (m.back - 0.02, BOOK_U, 0.82),
            1 => (m.back - 0.1, BOOK_U, 0.82),
            _ => (0.12, 0.3, 0.86),
        }),
        Gesture::ReadBook => {
            // The right hand turns a page over to the left.
            let turning = [
                (0.18, 0.17, 0.8),
                (0.2, 0.06, 0.84),
                (0.2, -0.04, 0.84),
                (0.18, 0.17, 0.8),
            ];
            Shape {
                head: [0.0, 0.03, -0.03, 0.0][f],
                ..Shape::both([turning[f], (0.18, -0.17, 0.8)])
            }
        }
    }
}

/// Draws the book `g` takes or reads, and the gap it leaves on the shelf,
/// that belong in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand, back) = (a.f(), a.hand(), a.back());
    let p = r.palette;
    match (g, layer) {
        (Gesture::PullBook, Layer::Behind) if f > 0 => book_gap(a, r, back),
        (Gesture::PullBook, Layer::Body) if f > 0 => {
            let (bf, bu, bz) = hand;
            let us = (bu - 0.03, bu + 0.03);
            a.block(r, (bf, bf + 0.2), us, (bz - 0.14, bz + 0.14), BOOK);
        }
        (Gesture::ReadBook, Layer::Behind) => {
            book_gap(a, r, back);

            // An open book held in front, a page turning over. It goes
            // before the body, which hides it from the viewer behind.
            a.block(r, (0.19, 0.21), (-0.18, 0.18), (0.7, 0.92), BOOK);
            a.block(r, (0.21, 0.22), (-0.16, -0.01), (0.72, 0.9), p.paper);
            a.block(r, (0.21, 0.22), (0.01, 0.16), (0.72, 0.9), p.paper);
            let turning = [None, Some((0.0, 0.03)), Some((-0.13, -0.02)), None][f];
            if let Some((u0, u1)) = turning {
                let page = (0.73, 0.93);
                a.block(r, (0.22, 0.24), (u0, u1 + 0.02), page, light(p.paper));
            }
        }
        _ => {}
    }
}

/// The gap a taken book leaves on the shelf `f` tiles in front of its reader.
fn book_gap(a: &Actor, r: &mut Raster, f: f32) {
    let us = (BOOK_U - 0.1, BOOK_U + 0.1);
    a.block(
        r,
        (f - 0.005, f + 0.005),
        us,
        (0.62, 0.98),
        dark(r.palette.wood),
    );
}
