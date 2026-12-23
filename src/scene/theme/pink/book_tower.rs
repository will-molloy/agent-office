//! A tall shelf of pastel books, which agents browse.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::{Raster, dark};
use crate::scene::theme::pink::art::{self, BOOKS, CREAM, HEART_SMALL, HOT, MINT};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const BROWSE: Gesture = Gesture::bare("pink: browse book tower", |m: &Moment| {
    let u = [-0.3, -0.1, 0.1, 0.3][m.f];
    Shape::one((m.back + 0.04, u, 1.1 + 0.1 * (m.f % 2) as f32))
});

pub static PROP: Prop = Prop {
    name: "pink: book tower",
    size: (1.2, 0.4),
    origin: Origin::Corner,
    front,
    side: None,
    uses: prop(&[0.6], &[Action::Solo(act(BROWSE, 0.0, REACH_BACK))]),
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.4;
    r.cuboid((x, x + 1.2), (y, face), (0.0, SHARED_Z), MINT);
    for row in 0..4 {
        let z = 0.12 + row as f32 * 0.36;
        r.on_front(face, (x + 0.06, x + 1.14), (z, z + 0.3), dark(MINT));
        let mut bx = x + 0.08;
        let mut k = row * 2;
        while bx < x + 1.08 {
            let w = 0.06 + 0.02 * ((k * 7) % 3) as f32;
            let h = 0.2 + 0.03 * ((k * 5) % 4) as f32;
            r.on_front(face, (bx, bx + w), (z, z + h), BOOKS[k % BOOKS.len()]);
            bx += w + 0.01;
            k += 1;
        }
        r.on_front(face, (x + 0.04, x + 1.16), (z - 0.03, z), CREAM);
    }
    art::heart(r, face, (x + 0.6, 1.58), HEART_SMALL, HOT);
}
