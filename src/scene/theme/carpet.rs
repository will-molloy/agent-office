//! A cosy office: a warm woven carpet, cream striped walls over walnut
//! panelling, a rug under each desk pair and dark walnut desks.

use crate::scene::palette::{Palette, Shell};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "carpet",
    about: "A woven carpet, cream walls over walnut panelling and a rug under each desk pair",
    palette: Palette {
        outside: (30, 22, 20),
        floor: (204, 160, 118),
        wall: (232, 218, 192),
        shell: Shell {
            tint: 1,
            floor_alt: (209, 166, 124),
            seam: (186, 142, 102),
            dado: (104, 68, 48),
            trim: (72, 46, 32),
            wall_alt: (222, 204, 174),
            rug: (236, 220, 190),
            rug_edge: (168, 104, 78),
            ..Palette::STANDARD.shell
        },
        wood: (168, 118, 76),
        desk: (96, 62, 42),
        leg: (62, 40, 28),
        upholstery: (46, 92, 98),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Weave,
        wall: WallFinish::Panelled,
        openings: Openings::Windows,
        rugs: Rugs::Bordered,
    },
};
