//! How a theme builds a room's shell: what its floor, back wall and openings
//! are made of. The colours come from the palette.

/// Everything about a shell that colours alone don't say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    pub floor: FloorPattern,
    pub wall: WallFinish,
    pub openings: Openings,

    /// Whether each desk pair stands on a rug.
    pub rugs: bool,
}

/// How a floor's tiles are laid, in floor coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorPattern {
    /// Tiles in two alternating tones.
    Checker,

    /// Carpet tiles in two tones, with a woven grain when the picture is big enough to show it.
    Weave,

    /// Boards in staggered rows across the room, each a slightly different tone.
    Planks,

    /// Flagstones of three widths in staggered rows, some cracked.
    Flags,

    /// Large concrete slabs with joints between them and specks of grit.
    Slabs,
}

/// How the back wall is finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallFinish {
    /// One flat colour above a dark base.
    Plain,

    /// Striped wallpaper over panelling, with a rail and skirting.
    Panelled,

    /// Blocks of rough stone in courses, set in mortar.
    Stone,

    /// Concrete panels, painted over their lower part.
    Painted,
}

/// What the back wall's openings hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Openings {
    Windows,

    /// A banner in the room's accent between two torches.
    Torches,

    /// Windows behind iron bars.
    Bars,
}
