//! The colours a room's picture is drawn in.
//!
//! A palette is plain data. Drawing reads every shared colour from the
//! palette of its camera, which is its theme's unless its holiday recolours
//! the room.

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

impl Palette {
    /// The colours of the classic office. A theme starts from these and
    /// replaces what its look changes, with `..Palette::STANDARD`.
    pub const STANDARD: Palette = Palette {
        outside: (22, 20, 32),
        floor: (150, 132, 112),
        accents: Accents {
            research: (80, 140, 230),
            design: (240, 110, 190),
            dev: (90, 200, 110),
            test: (230, 200, 70),
            review: (80, 200, 210),
            idle: (220, 140, 90),
        },
        wall: (176, 180, 200),
        shell: Shell {
            tint: 3,
            floor_alt: (150, 132, 112),
            seam: (120, 106, 90),
            dado: (126, 130, 150),
            trim: (70, 74, 96),
            wall_alt: (168, 172, 192),
            rug: (200, 190, 170),
            rug_edge: (120, 110, 100),
            iron: (54, 52, 60),
            fire: [(214, 78, 36), (250, 160, 52), (255, 232, 140)],
        },
        mat: (150, 60, 56),
        frame: (70, 74, 96),
        glass: (126, 176, 222),
        wood: (176, 124, 76),
        desk: (176, 124, 76),
        leg: (123, 86, 53),
        metal: (120, 126, 140),
        dark: (44, 46, 58),
        paper: (238, 238, 232),
        print: (200, 200, 196),
        screen: (24, 36, 56),
        upholstery: (60, 64, 80),
        mug: (210, 80, 70),
        coffee: (90, 60, 40),
        tablet: (90, 120, 200),
        books: [
            (200, 70, 70),
            (70, 110, 200),
            (230, 190, 70),
            (70, 160, 100),
            (160, 90, 180),
        ],
        flasks: [(90, 210, 220), (150, 230, 90), (230, 120, 200)],
        code: [
            (120, 200, 250),
            (240, 200, 90),
            (130, 220, 130),
            (230, 120, 200),
        ],
        ink: [
            (90, 120, 200),
            (240, 110, 190),
            (90, 170, 110),
            (230, 150, 60),
        ],
        on: (90, 230, 120),
        fail: (230, 80, 70),
        alert: (240, 80, 70),
        green: (90, 200, 110),
        marquee: (250, 200, 70),
        lit: (255, 230, 90),
        highlight: (96, 224, 72),
    };
}

/// The colours a room's floor, back wall and rugs are built from, beyond the
/// floor's and wall's base colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shell {
    /// How many tenths the floor leans towards its room's accent.
    pub tint: u16,

    /// The floor's second tone, beside the base one.
    pub floor_alt: Rgb,

    /// The gaps between planks, and a carpet's darker threads.
    pub seam: Rgb,

    /// The wall's lower panelling, its rails and skirting, and its stripes.
    pub dado: Rgb,
    pub trim: Rgb,
    pub wall_alt: Rgb,

    /// A rug under a desk pair, blended with its room's accent, and its border.
    pub rug: Rgb,
    pub rug_edge: Rgb,

    /// Wrought iron, in sconces and banner rods, and a flame's outer, middle
    /// and core pixels.
    pub iron: Rgb,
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
