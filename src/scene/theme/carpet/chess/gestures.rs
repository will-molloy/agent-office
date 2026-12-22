//! How a chess player holds the body and the piece in hand.

use super::board::{Kind, Piece, Side};
use super::draw::{TOP, height, piece};
use super::timeline::{Act, Spot};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::Facing;
use crate::scene::raster::Raster;

/// How far above the board a carried piece's base is lifted, in tiles, and how
/// far the hand holds above the piece's top.
const LIFT: f32 = 0.18;
const GRIP: f32 = 0.03;

/// How high an empty hand hovers over a piece it is about to take.
const HOVER: f32 = TOP + 0.33;

/// A move's stage, which says how high the hand holds the piece.
#[derive(Clone, Copy)]
enum Stage {
    Grasp,
    Carry,
    Set,
}

const STAGES: [Stage; 3] = [Stage::Grasp, Stage::Carry, Stage::Set];
const KINDS: [Kind; 6] = [
    Kind::Pawn,
    Kind::Knight,
    Kind::Bishop,
    Kind::Rook,
    Kind::Queen,
    Kind::King,
];

const NAMES: [[&str; 6]; 3] = [
    [
        "carpet: grasp pawn",
        "carpet: grasp knight",
        "carpet: grasp bishop",
        "carpet: grasp rook",
        "carpet: grasp queen",
        "carpet: grasp king",
    ],
    [
        "carpet: carry pawn",
        "carpet: carry knight",
        "carpet: carry bishop",
        "carpet: carry rook",
        "carpet: carry queen",
        "carpet: carry king",
    ],
    [
        "carpet: set down pawn",
        "carpet: set down knight",
        "carpet: set down bishop",
        "carpet: set down rook",
        "carpet: set down queen",
        "carpet: set down king",
    ],
];

/// Where the hand is for a piece of `kind` at `stage`, as the height of the hand.
fn hand_height(stage: Stage, kind: Kind) -> f32 {
    let grip = TOP + height(kind) + GRIP;
    match stage {
        Stage::Grasp | Stage::Set => grip,
        Stage::Carry => grip + LIFT,
    }
}

const fn holding<const S: usize, const K: usize>() -> Gesture {
    Gesture::new(NAMES[S][K], hold::<S, K>, draw_held::<S, K>)
}

fn hold<const S: usize, const K: usize>(m: &Moment) -> Shape {
    let z = hand_height(STAGES[S], KINDS[K]);
    Shape::one((m.back, m.across, z)).leaning((0.04, 0.02))
}

fn draw_held<const S: usize, const K: usize>(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let (f, u, z) = a.hand();
    let (x, y, _) = a.at(f, u, 0.0);
    let kind = KINDS[K];
    let side = match a.facing {
        Facing::Left => Side::Black,
        _ => Side::White,
    };
    let base = z - height(kind) - GRIP;
    piece(r, (x, y), base, Piece { side, kind }, a.facing, 1.0);
}

/// The hand to the chin, tapping, the head tilted.
const THINK: Gesture = Gesture::bare("carpet: weigh a move", |m| {
    let tap = [0.0, 0.02, 0.0, -0.02][m.f];
    Shape {
        head: [0.0, 0.015, 0.03, 0.015][m.f],
        ..Shape::one((0.1, 0.08, m.neck - 0.1 + tap))
    }
});

/// Looking on, the head nodding slightly.
const WATCH: Gesture = Gesture::bare("carpet: watch the board", |m| Shape {
    head: [0.0, 0.01, 0.0, -0.01][m.f],
    ..Shape::default()
});

/// An empty hand held over a piece.
const HOVER_OVER: Gesture = Gesture::bare("carpet: hover over a piece", |m| {
    Shape::one((m.back, m.across, HOVER)).leaning((0.04, 0.02))
});

/// The hand letting go of a piece and rising.
const RELEASE: Gesture = Gesture::bare("carpet: let go of a piece", |m| {
    Shape::one((m.back, m.across, HOVER - 0.08)).leaning((0.03, 0.01))
});

/// The gesture for watching, which the game's two players hold between moves.
pub const WATCHING: Gesture = WATCH;

/// The gesture `act` is, and where it reaches for.
pub fn of(act: Act) -> (Gesture, Option<Spot>) {
    let kind = |k: Kind| KINDS.iter().position(|&c| c == k).unwrap_or(0);
    match act {
        Act::Think => (THINK, None),
        Act::Watch => (WATCH, None),
        Act::Hover(at) => (HOVER_OVER, Some(at)),
        Act::Release(at) => (RELEASE, Some(at)),
        Act::Grasp(k, at) => (GRASPS[kind(k)], Some(at)),
        Act::Carry(k, at) => (CARRIES[kind(k)], Some(at)),
        Act::Set(k, at) => (SETS[kind(k)], Some(at)),
    }
}

const GRASPS: [Gesture; 6] = [
    holding::<0, 0>(),
    holding::<0, 1>(),
    holding::<0, 2>(),
    holding::<0, 3>(),
    holding::<0, 4>(),
    holding::<0, 5>(),
];

const CARRIES: [Gesture; 6] = [
    holding::<1, 0>(),
    holding::<1, 1>(),
    holding::<1, 2>(),
    holding::<1, 3>(),
    holding::<1, 4>(),
    holding::<1, 5>(),
];

const SETS: [Gesture; 6] = [
    holding::<2, 0>(),
    holding::<2, 1>(),
    holding::<2, 2>(),
    holding::<2, 3>(),
    holding::<2, 4>(),
    holding::<2, 5>(),
];
