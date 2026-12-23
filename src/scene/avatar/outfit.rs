//! What agents wear. A theme gives one outfit, which every agent wears,
//! robots included.

use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb};

/// An agent's trunk, which an outfit may draw over.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub facing: Facing,

    /// The middle of the trunk's footprint, in tiles.
    pub at: (f32, f32),

    /// The trunk's lowest and highest height, in tiles.
    pub chest: f32,
    pub neck: f32,

    /// Half the trunk's width across the screen and half its depth, in tiles.
    pub half: (f32, f32),

    /// The shirt colour the agent was given.
    pub shirt: Rgb,

    /// Whether the agent is a robot.
    pub robot: bool,
}

/// An agent's head, which an outfit may draw on.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub facing: Facing,

    /// Where the neck stands, in tiles, and how high it is.
    pub at: (f32, f32, f32),
    pub hair: Rgb,

    /// Whether the agent is a robot. A robot's antenna is drawn after its
    /// headwear, so headwear should leave the head's top free.
    pub robot: bool,
}

/// What agents wear.
#[derive(Debug)]
pub struct Outfit {
    /// The shirt colours agents pick from. It must not be empty.
    pub shirts: &'static [Rgb],
    pub trousers: Rgb,

    /// Drawn over the trunk after its shirt, such as stripes, a number, an
    /// apron or a robe.
    pub over: Option<fn(&mut Raster, &Body)>,

    /// Drawn on the head after its hair.
    pub headwear: Option<fn(&mut Raster, &Head)>,
}
