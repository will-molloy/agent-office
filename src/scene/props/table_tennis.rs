//! A table tennis table, and how its players hold themselves and their paddles.

pub mod ball;
pub mod game;
pub mod handover;
pub mod rules;

pub use rules::GAME;

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::layout::{Facing, Tiles};
use crate::scene::raster::{Raster, Rgb, light};
use crate::scene::uses::{Action, Play, Uses, here};

/// The table side on, standing on `foot`.
pub fn table(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    let p = r.palette;
    let centre = (x0 + x1) / 2.0;
    for lx in [x0 + 0.2, x1 - 0.28] {
        let leg = (0.0, DESK_TOP - 0.08);
        r.cuboid((lx, lx + 0.08), (y1 - 0.15, y1 - 0.07), leg, p.metal);
    }
    r.cuboid(
        (x0, x1),
        (y0, y1),
        (DESK_TOP - 0.08, DESK_TOP),
        (40, 120, 80),
    );
    let middle = (y0 + y1) / 2.0;
    r.flat((x0, x1), (middle - 0.03, middle + 0.03), DESK_TOP, p.paper);
    let net = ((centre - 0.05, centre + 0.05), (y0 - 0.05, y1 + 0.05));
    r.cuboid(net.0, net.1, (DESK_TOP, DESK_TOP + 0.16), light(p.metal));
}

pub const BALL: Rgb = (250, 250, 244);
const PADDLE: Rgb = (210, 60, 60);

/// A player's paddle hand: hitting, following through, ready, and low.
const HIT: Fuz = (0.12, 0.14, 0.84);
const FOLLOW: Fuz = (0.1, 0.06, 0.78);
const READY: Fuz = (0.06, 0.16, 0.76);
const LOW: Fuz = (0.04, 0.14, 0.68);

/// Where a server's free hand is on each frame of the serve, held out in
/// front, and where the ball is as it rests on the palm and hops off it.
const TOSS: [Fuz; 4] = [
    (0.24, -0.1, 0.84),
    (0.24, -0.1, 0.84),
    (0.24, -0.1, 0.82),
    (0.2, -0.1, 0.8),
];
const TOSSED: [Fuz; 3] = [(0.24, -0.1, 0.9), (0.24, -0.1, 1.0), (0.24, -0.1, 1.06)];

/// How far a player kneels to pick up the ball, in tiles, and where its
/// paddle hand is on each frame of the fetch. The ball lies beside the player
/// on the viewer's side, and the paddle scoops it up from the second frame.
const FETCH_CROUCH: f32 = 0.25;
const FETCH: [Fuz; 4] = [
    (0.06, 0.24, 0.2),
    (0.04, 0.26, 0.06),
    (0.06, 0.2, 0.3),
    (0.06, 0.16, 0.5),
];
const DROPPED: Fuz = (0.04, 0.3, 0.04);

/// Where the ball is as it flies past a player who misses it.
const PAST: Fuz = (-0.12, 0.3, 0.3);

/// What a table tennis player does on one beat of a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Holds, tosses and strikes the ball, over a loop's four frames.
    Serve,

    /// Frame 0 strikes the ball, and frame 1 follows through.
    Hit,

    /// Stands with the paddle ready, waiting for the ball.
    Ready,

    /// Swings late as the ball flies past.
    Miss,

    /// Kneels to pick up the ball, over four frames.
    Fetch,
}

const SERVE: gesture::Gesture = gesture::Gesture::new(
    "table tennis: serve",
    |m| shape(Gesture::Serve, m),
    |a, r, layer| draw(Gesture::Serve, a, r, layer),
);

const HIT_BALL: gesture::Gesture = gesture::Gesture::new(
    "table tennis: hit",
    |m| shape(Gesture::Hit, m),
    |a, r, layer| draw(Gesture::Hit, a, r, layer),
);

const READY_TO_HIT: gesture::Gesture = gesture::Gesture::new(
    "table tennis: ready",
    |m| shape(Gesture::Ready, m),
    |a, r, layer| draw(Gesture::Ready, a, r, layer),
);

const MISS_BALL: gesture::Gesture = gesture::Gesture::new(
    "table tennis: miss",
    |m| shape(Gesture::Miss, m),
    |a, r, layer| draw(Gesture::Miss, a, r, layer),
);

const FETCH_BALL: gesture::Gesture = gesture::Gesture::new(
    "table tennis: fetch",
    |m| shape(Gesture::Fetch, m),
    |a, r, layer| draw(Gesture::Fetch, a, r, layer),
);

impl Gesture {
    /// The gesture as agents play it.
    pub const fn played(self) -> gesture::Gesture {
        match self {
            Gesture::Serve => SERVE,
            Gesture::Hit => HIT_BALL,
            Gesture::Ready => READY_TO_HIT,
            Gesture::Miss => MISS_BALL,
            Gesture::Fetch => FETCH_BALL,
        }
    }
}

/// A game's actions say only that its two players stand at their places and
/// play together. The game picks each beat's gesture.
pub const USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(here(READY_TO_HIT), here(READY_TO_HIT))],
    pair_every: 1,
    play: Play::Always,
};

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::Hit => Shape::one([HIT, FOLLOW][f % 2]),
        Gesture::Ready => Shape::one(READY),
        Gesture::Miss => Shape::one(HIT),
        Gesture::Serve => Shape {
            hands: [Some([READY, READY, LOW, HIT][f]), Some(TOSS[f])],
            ..Shape::default()
        },
        Gesture::Fetch => Shape {
            crouch: FETCH_CROUCH,
            hands: [Some(FETCH[f]), None],
            ..Shape::default()
        },
    }
}

/// Draws the paddle, and the ball when the player holds it, that belong in
/// `layer`. While the ball flies between players the table draws it.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand) = (a.f(), a.hand());
    match layer {
        Layer::Body => paddle(r, a, hand),
        Layer::Front => {
            let at_paddle = (hand.0 + 0.08, hand.1, hand.2 + 0.2);
            match g {
                Gesture::Hit if f % 2 == 0 => ball(r, a, at_paddle),
                Gesture::Serve if f == 3 => ball(r, a, at_paddle),
                Gesture::Serve => ball(r, a, TOSSED[f]),
                Gesture::Miss => ball(r, a, PAST),
                Gesture::Fetch if f == 0 => ball(r, a, DROPPED),
                Gesture::Fetch => ball(r, a, at_paddle),
                Gesture::Hit | Gesture::Ready => {}
            }
        }
        Layer::Behind => {}
    }
}

/// A paddle in `hand`, its face to the viewer.
fn paddle(r: &mut Raster, a: &Actor, hand: Fuz) {
    let (pf, pu, pz) = (hand.0 + 0.03, hand.1, hand.2);
    let wood = r.palette.wood;
    a.card(r, (pf, pu), (0.04, 0.03), (pz - 0.04, pz + 0.04), wood);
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
