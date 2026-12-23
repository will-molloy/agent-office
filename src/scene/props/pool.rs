//! A pool table, and how its players hold themselves and their cues.

pub mod balls;
pub mod game;
pub mod handover;
pub mod positions;
pub mod rest;
pub mod rules;

pub use rules::GAME;

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::layout::{Facing, Tiles};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Play, Uses, here};

const FELT: Rgb = (50, 150, 90);

/// The table side on, standing on `foot`.
pub fn table(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    let p = r.palette;
    let base = (0.0, DESK_TOP - 0.17);
    r.cuboid((x0 + 0.2, x1 - 0.2), (y1 - 0.3, y1 - 0.2), base, p.wood);
    r.cuboid(
        (x0, x1),
        (y0, y1),
        (DESK_TOP - 0.17, DESK_TOP),
        dark(p.wood),
    );
    r.flat(
        (x0 + 0.12, x1 - 0.12),
        (y0 + 0.12, y1 - 0.12),
        DESK_TOP,
        FELT,
    );
}

pub const CHALK: Rgb = (70, 110, 220);
const CUE: Rgb = (222, 164, 98);

/// Where a player chalking its cue holds the chalk on each frame, and the cue.
const CHALKING: [Fuz; 4] = [
    (0.08, -0.16, 1.42),
    (0.08, -0.17, 1.46),
    (0.08, -0.16, 1.42),
    (0.08, -0.17, 1.46),
];
const CHALKED: Fuz = (0.06, -0.24, 0.85);

/// What a pool player does in one loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Draws the cue back and strikes the cue ball.
    Shoot,

    /// Stands, then bends over the table to line up its next shot.
    LineUp,

    /// Holds the cue lined up over the table.
    Aim,

    /// Stands with its cue upright.
    Wait,

    /// Stands chalking its cue, between practice shots.
    Chalk,
}

const SHOOT: gesture::Gesture = gesture::Gesture::new(
    "pool: shoot",
    |m| shape(Gesture::Shoot, m),
    |a, r, layer| draw(Gesture::Shoot, a, r, layer),
);

const LINE_UP: gesture::Gesture = gesture::Gesture::new(
    "pool: line up",
    |m| shape(Gesture::LineUp, m),
    |a, r, layer| draw(Gesture::LineUp, a, r, layer),
);

const AIM: gesture::Gesture = gesture::Gesture::new(
    "pool: aim",
    |m| shape(Gesture::Aim, m),
    |a, r, layer| draw(Gesture::Aim, a, r, layer),
);

const WAIT: gesture::Gesture = gesture::Gesture::new(
    "pool: wait",
    |m| shape(Gesture::Wait, m),
    |a, r, layer| draw(Gesture::Wait, a, r, layer),
);

const CHALK_CUE: gesture::Gesture = gesture::Gesture::new(
    "pool: chalk",
    |m| shape(Gesture::Chalk, m),
    |a, r, layer| draw(Gesture::Chalk, a, r, layer),
);

impl Gesture {
    /// The gesture as agents play it.
    pub const fn played(self) -> gesture::Gesture {
        match self {
            Gesture::Shoot => SHOOT,
            Gesture::LineUp => LINE_UP,
            Gesture::Aim => AIM,
            Gesture::Wait => WAIT,
            Gesture::Chalk => CHALK_CUE,
        }
    }
}

/// A game's actions say only where its players stand and whether one
/// practises or two play. The game picks each loop's gesture.
pub const USES: Uses = Uses {
    stops: &[],
    actions: &[
        Action::Solo(here(CHALK_CUE)),
        Action::Paired(here(WAIT), here(WAIT)),
    ],
    pair_every: 1,
    play: Play::Always,
};

/// How a player holds its cue on one frame of a stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stroke {
    Aim,
    Draw,
    Strike,

    /// Upright beside the player, waiting.
    Stand,
}

/// The four frames of a player's turn.
fn strokes(g: Gesture) -> [Stroke; 4] {
    use Stroke::*;
    match g {
        Gesture::Shoot => [Aim, Draw, Strike, Strike],
        Gesture::LineUp => [Stand, Aim, Aim, Aim],
        Gesture::Aim => [Aim; 4],
        Gesture::Wait | Gesture::Chalk => [Stand; 4],
    }
}

/// Where a cue's butt and tip are on `stroke`, held across the body towards
/// the table's middle, for a player facing `facing`.
fn cue_line(stroke: Stroke, facing: Facing) -> (Fuz, Fuz) {
    let slide = match stroke {
        Stroke::Draw => -0.1,
        Stroke::Strike => 0.14,
        Stroke::Aim | Stroke::Stand => 0.0,
    };
    let u = if facing == Facing::Down { -1.0 } else { 1.0 };
    let z = DESK_TOP;
    (
        (-0.28 + slide, 0.34 * u, z - 0.02),
        (0.62 + slide, -0.04 * u, z + 0.08),
    )
}

/// The point `t` of the way from a cue's butt to its tip.
fn along((butt, tip): (Fuz, Fuz), t: f32) -> Fuz {
    (
        butt.0 + (tip.0 - butt.0) * t,
        butt.1 + (tip.1 - butt.1) * t,
        butt.2 + (tip.2 - butt.2) * t,
    )
}

/// How a player doing `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::Chalk => Shape::both([CHALKING[m.f], CHALKED]),
        g => match strokes(g)[m.f] {
            Stroke::Stand => Shape::one((0.06, 0.26, 0.85)),
            stroke => {
                let line = cue_line(stroke, m.facing);
                Shape::both([along(line, 0.2), along(line, 0.62)]).leaning((0.1, 0.12))
            }
        },
    }
}

/// Draws the cue `a` holds doing `g`, and the chalk, in the body's layer.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let hand = a.hand();
    let wood = r.palette.wood;
    match g {
        Gesture::Chalk => {
            a.line(r, (0.06, -0.26, 0.02), (0.06, -0.26, 1.5), CUE);
            let zs = (hand.2 + 0.02, hand.2 + 0.07);
            a.card(r, (hand.0 + 0.02, -0.22), (0.05, 0.05), zs, CHALK);
        }
        g => match strokes(g)[a.f()] {
            Stroke::Stand => {
                a.line(r, (0.06, 0.3, 0.02), (0.06, 0.3, 1.5), CUE);
                a.card(r, (0.06, 0.3), (0.04, 0.04), (1.48, 1.53), CHALK);
            }
            stroke => {
                let (butt, tip) = cue_line(stroke, a.facing);
                a.line(r, butt, tip, CUE);
                a.line(r, butt, along((butt, tip), 0.2), dark(wood));
            }
        },
    }
}

/// The cue a player holds ready while it waits for a partner, for one
/// facing `facing` with its upper body at `(x, y)` and its neck at `neck`.
pub fn ready(r: &mut Raster, facing: Facing, (x, y, neck): (f32, f32, f32)) {
    let ahead = if facing == Facing::Down { 1.0 } else { -1.0 };
    let from = r
        .projection
        .project((x + 0.15, y + 0.05 * ahead, neck - 0.3));
    let to = r.projection.project((x - 0.2, y + 0.5 * ahead, 0.76));
    let width = (r.projection.scale.px() / 2.0).max(1.0) as i64;
    r.line(from, to, width, CUE);
}
