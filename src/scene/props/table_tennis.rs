//! A table tennis table, and how its players hold themselves and their paddles.

pub mod ball;

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::layout::{Facing, Tiles};
use crate::scene::raster::{METAL, PAPER, Raster, Rgb, WOOD, light};
use crate::scene::uses::{Action, Play, Uses, after, here};

/// The table side on, standing on `foot`.
pub fn table(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    let centre = (x0 + x1) / 2.0;
    for lx in [x0 + 0.2, x1 - 0.28] {
        let leg = (0.0, DESK_TOP - 0.08);
        r.cuboid((lx, lx + 0.08), (y1 - 0.15, y1 - 0.07), leg, METAL);
    }
    r.cuboid(
        (x0, x1),
        (y0, y1),
        (DESK_TOP - 0.08, DESK_TOP),
        (40, 120, 80),
    );
    let middle = (y0 + y1) / 2.0;
    r.flat((x0, x1), (middle - 0.03, middle + 0.03), DESK_TOP, PAPER);
    let net = ((centre - 0.05, centre + 0.05), (y0 - 0.05, y1 + 0.05));
    r.cuboid(net.0, net.1, (DESK_TOP, DESK_TOP + 0.16), light(METAL));
}

pub const BALL: Rgb = (250, 250, 244);
const PADDLE: Rgb = (210, 60, 60);

/// A player's paddle hand: hitting, following through, ready, and low.
const HIT: Fuz = (0.12, 0.14, 0.84);
const FOLLOW: Fuz = (0.1, 0.06, 0.78);
const READY: Fuz = (0.06, 0.16, 0.76);
const LOW: Fuz = (0.04, 0.14, 0.68);

/// Where a server's free hand tosses the ball from.
const TOSS: Fuz = (0.1, -0.1, 0.88);

/// A gesture at the table tennis table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Rally,
    Serve,
    Return,
}

const fn tt(g: Gesture) -> gesture::Gesture {
    gesture::Gesture::TableTennis(g)
}

pub const USES: Uses = Uses {
    stops: &[],
    actions: &[
        Action::Paired(here(tt(Gesture::Rally)), after(2, here(tt(Gesture::Rally)))),
        Action::Paired(here(tt(Gesture::Serve)), here(tt(Gesture::Return))),
    ],
    pair_every: 1,
    play: Play::Always,
};

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::Rally => Shape::one([HIT, FOLLOW, READY, LOW][f]),
        Gesture::Serve => Shape {
            hands: [Some([LOW, HIT, READY, READY][f]), (f == 0).then_some(TOSS)],
            ..Shape::default()
        },
        Gesture::Return => Shape::one([READY, READY, LOW, HIT][f]),
    }
}

/// Draws the paddle, and the ball at it or tossed to serve, that belong in
/// `layer`. Between hits the table draws the ball over the net.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand) = (a.f(), a.hand());
    match layer {
        Layer::Body => paddle(r, a, hand),
        Layer::Front => {
            let at_paddle = (hand.0 + 0.08, hand.1, hand.2 + 0.2);
            match (g, f) {
                (Gesture::Rally, 0) | (Gesture::Serve, 1) | (Gesture::Return, 3) => {
                    ball(r, a, at_paddle)
                }
                (Gesture::Serve, 0) => ball(r, a, (0.1, -0.1, 1.04)),
                _ => {}
            }
        }
        Layer::Behind => {}
    }
}

/// A paddle in `hand`, its face to the viewer.
fn paddle(r: &mut Raster, a: &Actor, hand: Fuz) {
    let (pf, pu, pz) = (hand.0 + 0.03, hand.1, hand.2);
    a.card(r, (pf, pu), (0.04, 0.03), (pz - 0.04, pz + 0.04), WOOD);
    let face = (pz + 0.02, pz + 0.18);
    a.card(r, (pf + 0.03, pu), (0.12, 0.04), face, PADDLE);
}

/// A ball at `(f, u, z)`.
fn ball(r: &mut Raster, a: &Actor, (bf, bu, bz): Fuz) {
    a.card(r, (bf, bu), (0.08, 0.08), (bz - 0.04, bz + 0.04), BALL);
}

/// The paddle a player holds ready while it waits for a partner, for one
/// facing `facing` with its upper body at `(x, y)` and its neck at `neck`.
pub fn ready(r: &mut Raster, facing: Facing, (x, y, neck): (f32, f32, f32)) {
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
    let (px, py) = (x + 0.24 * toward, y + 0.12);
    let zs = (neck - 0.32, neck - 0.12);
    r.cuboid((px - 0.07, px + 0.07), (py, py + 0.04), zs, PADDLE);
}
