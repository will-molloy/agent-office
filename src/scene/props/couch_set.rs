//! An Idle room couch set: two couches and a coffee table, and what agents do on them.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::idle::{COUCH_D, COUCH_L};
use crate::scene::props::Side;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, STILL, Uses, after, here};

const COUCH: Rgb = (70, 150, 170);

/// A two-seat couch with its back-left corner at `(x, y)`, its back on `side`
/// of its couch set, away from where its sitters face.
pub fn couch(r: &mut Raster, (x, y): (f32, f32), side: Side) {
    let (back, seat) = match side {
        Side::Left => ((x, x + 0.3), (x + 0.3, x + COUCH_D)),
        Side::Right => ((x + COUCH_D - 0.3, x + COUCH_D), (x, x + COUCH_D - 0.3)),
    };
    r.cuboid(back, (y, y + COUCH_L), (0.0, 0.95), COUCH);
    r.cuboid(seat, (y, y + 0.25), (0.0, 0.62), COUCH);
    r.cuboid(
        seat,
        (y + 0.25, y + COUCH_L - 0.25),
        (0.0, 0.42),
        light(COUCH),
    );
}

/// A couch's arm nearest the viewer, with its back-left corner at `(x, y)`.
pub fn arm(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + COUCH_D), (y, y + 0.25), (0.0, 0.62), COUCH);
}

/// A coffee table with a paper cup on it, its back-left corner at `(x, y)`.
pub fn coffee_table(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for (lx, ly) in [(x + 0.05, y + 0.95), (x + 0.47, y + 0.95)] {
        r.cuboid(
            (lx, lx + 0.08),
            (ly, ly + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(p.wood),
        );
    }
    r.cuboid(
        (x, x + 0.6),
        (y, y + 1.1),
        (DESK_TOP - 0.08, DESK_TOP),
        p.wood,
    );
    let cup = (DESK_TOP, DESK_TOP + 0.12);
    r.cuboid((x + 0.2, x + 0.32), (y + 0.25, y + 0.37), cup, p.paper);
}

const PHONE_SCREEN: Rgb = (110, 190, 240);

/// A gesture on a couch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Phone,
}

const PHONE: gesture::Gesture = gesture::Gesture::new(
    "couch: phone",
    |m| shape(Gesture::Phone, m),
    |a, r, layer| draw(Gesture::Phone, a, r, layer),
);

pub const USES: Uses = Uses {
    stops: &[],
    actions: &[
        Action::Solo(here(PHONE)),
        Action::Solo(here(gesture::SIP)),
        Action::Paired(here(gesture::CHAT), after(2, here(gesture::CHAT))),
    ],
    pair_every: 4,
    play: STILL,
};

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::Phone => Shape::one((0.16, 0.1, m.neck - 0.1)),
    }
}

/// Draws the phone `g` holds, in front of the head.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand) = (a.f(), a.hand());
    match (g, layer) {
        (Gesture::Phone, Layer::Front) => {
            let (pf, pu, pz) = (hand.0 + 0.03, hand.1 + 0.02, hand.2 + 0.02);
            a.card(r, (pf, pu), (0.08, 0.03), (pz, pz + 0.14), r.palette.dark);
            let glow = if f == 1 {
                light(PHONE_SCREEN)
            } else {
                PHONE_SCREEN
            };
            let (x, y, _) = a.at(pf, pu, 0.0);
            let zs = (pz + 0.02, pz + 0.12);
            r.on_front(y + 0.016, (x - 0.025, x + 0.025), zs, glow);
        }
        (Gesture::Phone, Layer::Behind | Layer::Body) => {}
    }
}
