//! A prison block: poured concrete floors, concrete walls painted grey-green
//! up to a dark line, barred windows and steel desks.

use crate::scene::palette::{Palette, Shell};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "prison",
    about: "Concrete slabs, painted concrete walls, barred windows and steel desks",
    palette: Palette {
        outside: (16, 18, 20),
        floor: (126, 128, 126),
        wall: (170, 172, 166),
        shell: Shell {
            tint: 1,
            floor_alt: (136, 138, 136),
            seam: (70, 72, 72),
            dado: (104, 128, 114),
            trim: (56, 72, 62),
            wall_alt: (126, 130, 126),
            iron: (58, 62, 68),
            ..Palette::STANDARD.shell
        },
        frame: (92, 96, 100),
        glass: (150, 178, 172),
        desk: (178, 190, 202),
        leg: (62, 68, 78),
        upholstery: (48, 66, 62),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Slabs,
        wall: WallFinish::Painted,
        openings: Openings::Bars,
        rugs: Rugs::None,
    },
};
