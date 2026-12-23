//! How a gesture holds the body on one frame: where the hands go, how far the
//! upper body leans, and whether the agent crouches or turns its head.
//!
//! A gesture is drawn about the agent's feet in its own frame: `f` forward,
//! the way it faces, `u` across, and `z` up, in tiles. `u` runs to the
//! screen's right when the agent faces up or down, and towards the viewer
//! when it faces left or right. A move's `back` is how far the agent stands
//! from its fixture's face, so a gesture reaches the face at `f = back`.

use crate::scene::layout::Facing;

/// A point in an agent's own frame: forward, across and up, in tiles.
pub type Fuz = (f32, f32, f32);

/// How an act changes the body: the upper body leans `lean.0` forward and
/// sinks `lean.1`, the hips drop `crouch`, each hand goes to a point, and the
/// head turns `head` across.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    pub lean: (f32, f32),
    pub crouch: f32,

    /// The hand on the `u` side, then the other. `None` leaves that arm as
    /// the pose has it.
    pub hands: [Option<Fuz>; 2],
    pub head: f32,
}

impl Shape {
    /// The hand on the `u` side at `hand`.
    pub fn one(hand: Fuz) -> Shape {
        let hands = [Some(hand), None];
        Shape {
            hands,
            ..Shape::default()
        }
    }

    /// The other hand at `hand`.
    pub fn other(hand: Fuz) -> Shape {
        let hands = [None, Some(hand)];
        Shape {
            hands,
            ..Shape::default()
        }
    }

    /// Both hands at `hands`.
    pub fn both(hands: [Fuz; 2]) -> Shape {
        let hands = hands.map(Some);
        Shape {
            hands,
            ..Shape::default()
        }
    }

    pub fn leaning(self, lean: (f32, f32)) -> Shape {
        Shape { lean, ..self }
    }
}

/// The frame a gesture's shape is worked out for: its frame of the loop, the
/// way the agent faces, how high its neck is, how far it stands from its
/// fixture's face, and how far along it, in tiles.
///
/// A game that moves its players gives `back` and `across` as the point its
/// gesture reaches for instead, in the player's own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub f: usize,
    pub facing: Facing,
    pub neck: f32,
    pub back: f32,
    pub across: f32,
}

impl Moment {
    pub fn side(&self) -> bool {
        matches!(self.facing, Facing::Left | Facing::Right)
    }
}

/// The way an agent facing `facing` faces, as a step across the floor.
pub fn forward(facing: Facing) -> (f32, f32) {
    match facing {
        Facing::Up => (0.0, -1.0),
        Facing::Down => (0.0, 1.0),
        Facing::Left => (-1.0, 0.0),
        Facing::Right => (1.0, 0.0),
    }
}
