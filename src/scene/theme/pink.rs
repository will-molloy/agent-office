//! A soft pink office: blush walls over white panelling, a pink woven carpet
//! with a rose rug under each desk pair, white desks on rose-gold legs and
//! berry chairs.

use crate::scene::palette::{Palette, Shell};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "pink",
    about: "A pink woven carpet, blush walls over white panelling, rose rugs and white desks",
    palette: Palette {
        outside: (38, 22, 32),
        floor: (238, 166, 190),
        wall: (248, 220, 226),
        shell: Shell {
            tint: 1,
            floor_alt: (244, 180, 200),
            seam: (212, 140, 166),
            dado: (252, 244, 242),
            trim: (226, 170, 186),
            wall_alt: (242, 206, 214),
            rug: (214, 118, 152),
            rug_edge: (252, 232, 232),
            ..Palette::STANDARD.shell
        },
        frame: (214, 168, 184),
        wood: (208, 152, 130),
        desk: (250, 246, 244),
        leg: (192, 124, 108),
        upholstery: (150, 38, 92),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Weave,
        wall: WallFinish::Panelled,
        openings: Openings::Windows,
        rugs: Rugs::Bordered,
    },
};
