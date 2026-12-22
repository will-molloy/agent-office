//! A cosy office: a warm woven carpet, cream walls over walnut panelling, and
//! dark wood desks on rugs.

use crate::scene::palette::{Palette, Shell};
use crate::scene::theme::classic;

pub const PALETTE: Palette = Palette {
    outside: (30, 22, 20),
    floor: (204, 160, 118),
    wall: (232, 218, 192),
    shell: Shell {
        tint: 1,
        floor_alt: (209, 166, 124),
        seam: (186, 142, 102),
        dado: (136, 92, 62),
        trim: (96, 62, 42),
        wall_alt: (222, 204, 174),
        rug: (236, 220, 190),
        rug_edge: (168, 104, 78),
        ..classic::PALETTE.shell
    },
    wood: (150, 104, 68),
    desk: (96, 62, 42),
    leg: (62, 40, 28),
    upholstery: (46, 92, 98),
    ..classic::PALETTE
};
