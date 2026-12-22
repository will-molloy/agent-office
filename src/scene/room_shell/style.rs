//! How a theme builds a room's shell. The colours come from its palette.
//!
//! Each variant has a small module of its own that draws it.

/// What a theme's floor, back wall and openings are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub floor: FloorPattern,
    pub wall: WallFinish,
    pub openings: Openings,
}

/// How a floor is laid. Every pattern lies in floor coordinates, so it stays
/// put when the picture zooms or pans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorPattern {
    /// Tiles in two alternating tones.
    Checker,
}

/// How the back wall is finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallFinish {
    /// One flat colour above a dark base.
    Plain,
}

/// What fills the back wall's openings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Openings {
    /// Glass in a frame.
    Windows,
}
