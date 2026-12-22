//! A castle dungeon: grey flagstones, rough stone walls hung with a banner in
//! each room's colour between two flickering torches, and heavy oak desks.

use crate::scene::palette::{Palette, Shell};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "dungeon",
    about: "Flagstone floors, rough stone walls with banners between torches and heavy oak desks",
    palette: Palette {
        outside: (14, 14, 20),
        floor: (104, 104, 114),
        wall: (92, 92, 104),
        shell: Shell {
            tint: 1,
            floor_alt: (120, 118, 126),
            seam: (48, 48, 58),
            dado: (70, 70, 82),
            trim: (50, 50, 60),
            wall_alt: (44, 44, 54),
            ..Palette::STANDARD.shell
        },
        wood: (112, 74, 48),
        desk: (128, 80, 44),
        leg: (60, 38, 24),
        upholstery: (112, 36, 40),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Flags,
        wall: WallFinish::Stone,
        openings: Openings::Torches,
        rugs: Rugs::None,
    },
};
