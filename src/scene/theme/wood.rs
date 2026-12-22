//! A warm office: staggered walnut planks, sand walls over dark panelling and
//! light oak desks that stand out from the boards.

use crate::scene::palette::{Palette, Shell};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "wood",
    about: "Walnut plank floors, sand walls over dark panelling and light oak desks",
    palette: Palette {
        outside: (28, 20, 16),
        floor: (118, 74, 46),
        wall: (224, 204, 170),
        shell: Shell {
            tint: 1,
            floor_alt: (142, 92, 56),
            seam: (62, 38, 24),
            dado: (92, 60, 42),
            trim: (62, 40, 28),
            wall_alt: (214, 192, 156),
            ..Palette::STANDARD.shell
        },
        wood: (196, 146, 92),
        desk: (222, 186, 132),
        leg: (104, 72, 48),
        upholstery: (70, 102, 128),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Planks,
        wall: WallFinish::Panelled,
        openings: Openings::Windows,
        rugs: Rugs::None,
    },
};
