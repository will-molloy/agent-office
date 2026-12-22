//! How a theme builds a room's shell. The colours come from its palette.
//!
//! Each variant has a small module of its own that draws it.

/// What a theme's floor, back wall, openings and rugs are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub floor: FloorPattern,
    pub wall: WallFinish,
    pub openings: Openings,
    pub rugs: Rugs,
}

/// How a floor is laid. Every pattern lies in floor coordinates, so it stays
/// put when the picture zooms or pans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorPattern {
    /// Tiles in two alternating tones.
    Checker,

    /// Carpet tiles in two tones, with a woven grain when the picture is big
    /// enough to show it.
    Weave,

    /// Boards in staggered rows across the room, each a slightly different
    /// tone, with grain and nails when the picture is big enough to show them.
    Planks,

    /// Flagstones in staggered rows a tile deep, each of one of six widths,
    /// some cracked.
    Flags,

    /// Large concrete slabs with joints between them, grit, stains and
    /// hairline cracks.
    Slabs,
}

/// How the back wall is finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallFinish {
    /// One flat colour above a dark base.
    Plain,

    /// Striped wallpaper over panelling, with a rail and skirting.
    Panelled,

    /// Rough stone blocks in courses, on a plinth.
    Stone,

    /// Concrete panels, painted over their lower part.
    Painted,
}

/// What fills the back wall's openings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Openings {
    /// Glass in a frame.
    Windows,

    /// A banner in the room's colour between two torches, whose flames flicker
    /// on the beat.
    Torches,

    /// Windows behind iron bars.
    Bars,
}

/// What lies under the desks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rugs {
    /// Bare floor.
    None,

    /// A bordered rug under each desk pair.
    Bordered,
}
