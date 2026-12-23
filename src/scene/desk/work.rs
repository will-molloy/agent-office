//! What agents do at a desk pair.

use crate::scene::desk::{DESK_TOP, MOUSE_ACROSS};
use crate::scene::gesture;
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::Facing;
use crate::scene::layout::department::SEAT_GAP;
use crate::scene::uses::{Action, Play, Uses, after, here};

/// A gesture at a desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Type,
    ReadScreen,
    UseMouse,
    LeanBack,
}

/// Typing, which gives the arms their typing bob and holds nothing.
pub const TYPE: gesture::Gesture =
    gesture::Gesture::bare("desk: type", |m| shape(Gesture::Type, m));

const READ_SCREEN: gesture::Gesture =
    gesture::Gesture::bare("desk: read screen", |m| shape(Gesture::ReadScreen, m));

const USE_MOUSE: gesture::Gesture =
    gesture::Gesture::bare("desk: use mouse", |m| shape(Gesture::UseMouse, m));

const LEAN_BACK: gesture::Gesture =
    gesture::Gesture::bare("desk: lean back", |m| shape(Gesture::LeanBack, m));

pub const USES: Uses = Uses {
    stops: &[],
    actions: &[
        Action::Solo(here(READ_SCREEN)),
        Action::Solo(here(USE_MOUSE)),
        Action::Solo(here(gesture::SIP)),
        Action::Solo(here(LEAN_BACK)),
        Action::Paired(here(gesture::CHAT), after(2, here(gesture::CHAT))),
    ],
    pair_every: 5,
    play: Play::Sometimes {
        rest: Some(TYPE),
        first: None,
    },
};

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::Type => Shape::default(),
        Gesture::ReadScreen => {
            let lean = [0.05, 0.07, 0.07, 0.05][f];
            Shape::one((0.13, 0.07, m.neck - 0.02)).leaning((lean, 0.02))
        }
        Gesture::UseMouse => {
            // The agent's right hand on the mouse, nudging it about.
            let (df, du) = [(0.0, 0.0), (0.02, 0.01), (0.0, 0.02), (-0.01, 0.0)][f];
            let right = if m.facing == Facing::Up { 1.0 } else { -1.0 };
            let along = right * (MOUSE_ACROSS + du);
            let hand = (SEAT_GAP + 0.13 + df, along, DESK_TOP + 0.05);
            match right > 0.0 {
                true => Shape::one(hand),
                false => Shape::other(hand),
            }
        }
        Gesture::LeanBack => {
            let up = m.neck + 0.2;
            let lean = [-0.06, -0.07, -0.08, -0.07][f];
            Shape::both([(-0.08, 0.12, up), (-0.08, -0.12, up)]).leaning((lean, 0.0))
        }
    }
}
