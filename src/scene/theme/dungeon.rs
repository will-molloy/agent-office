//! A castle dungeon: grey flagstones, rough stone walls hung with a banner in
//! each room's colour between two flickering torches, and heavy oak desks.

use crate::scene::palette::{Palette, Shell};
use crate::scene::theme::classic;

pub const PALETTE: Palette = Palette {
    outside: (14, 14, 20),
    floor: (118, 118, 126),
    wall: (86, 86, 98),
    shell: Shell {
        tint: 0,
        floor_alt: (134, 132, 138),
        seam: (58, 58, 68),
        dado: (70, 70, 82),
        trim: (50, 50, 60),
        wall_alt: (46, 46, 56),
        iron: (54, 52, 60),
        fire: [(214, 78, 36), (250, 160, 52), (255, 232, 140)],
        ..classic::PALETTE.shell
    },
    wood: (112, 74, 48),
    desk: (96, 62, 40),
    leg: (58, 38, 26),
    upholstery: (112, 36, 40),
    ..classic::PALETTE
};
