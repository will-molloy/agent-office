//! The colours a room's picture is drawn in.
//!
//! A palette is plain data. Drawing reads every shared colour from the
//! palette its camera carries, so a theme is another `Palette` value.

mod map;

use crate::domain::room::{Department, Room};
use crate::scene::raster::Rgb;

/// Every colour the scene's shell, furniture and props are drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Behind the room, around its floor and wall.
    pub outside: Rgb,

    /// The floor's base colour, and its front slab's.
    pub floor: Rgb,

    /// What each room's floor leans towards.
    pub accents: Accents,
    pub wall: Rgb,
    pub shell: Shell,

    /// The Idle room's rugs, blended with its accent.
    pub mat: Rgb,

    /// Window frames, and the frames of boards and tanks.
    pub frame: Rgb,
    pub glass: Rgb,

    /// Tables, desks, shelves and frames of wood.
    pub wood: Rgb,

    /// A work desk's top, and its legs.
    pub desk: Rgb,
    pub leg: Rgb,
    pub metal: Rgb,
    pub dark: Rgb,
    pub paper: Rgb,
    pub print: Rgb,
    pub screen: Rgb,
    pub upholstery: Rgb,
    pub mug: Rgb,
    pub coffee: Rgb,
    pub tablet: Rgb,
    pub books: [Rgb; 5],
    pub flasks: [Rgb; 3],

    /// The lines of code on a screen.
    pub code: [Rgb; 4],
    pub ink: [Rgb; 4],

    /// A lit status light, a failed one and a warning one.
    pub on: Rgb,
    pub fail: Rgb,
    pub alert: Rgb,
    pub green: Rgb,
    pub marquee: Rgb,

    /// A lit button or key.
    pub lit: Rgb,

    /// The selection ring and arrow.
    pub highlight: Rgb,
}

/// The colours a room's floor, back wall and openings are built from, beyond
/// the floor's and wall's base colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shell {
    /// How many tenths the floor leans towards its room's accent.
    pub tint: u16,

    /// The floor's second tone, beside the base one.
    pub floor_alt: Rgb,

    /// The gaps between planks and flagstones, and a carpet's darker threads.
    pub seam: Rgb,

    /// The wall's lower panelling or paint, its rails and skirting, and its
    /// stripes or mortar.
    pub dado: Rgb,
    pub trim: Rgb,
    pub wall_alt: Rgb,

    /// A rug under a desk pair, blended with its room's accent, and its border.
    pub rug: Rgb,
    pub rug_edge: Rgb,

    /// Wrought metal: a torch's sconce and a window's bars.
    pub iron: Rgb,

    /// A flame from its outer edge to its hot core.
    pub fire: [Rgb; 3],
}

/// A colour for each room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accents {
    pub research: Rgb,
    pub design: Rgb,
    pub dev: Rgb,
    pub test: Rgb,
    pub review: Rgb,
    pub idle: Rgb,
}

impl Accents {
    pub fn of(self, room: Room) -> Rgb {
        match room {
            Room::Department(Department::Research) => self.research,
            Room::Department(Department::Design) => self.design,
            Room::Department(Department::Dev) => self.dev,
            Room::Department(Department::Test) => self.test,
            Room::Department(Department::Review) => self.review,
            Room::Idle => self.idle,
        }
    }
}
