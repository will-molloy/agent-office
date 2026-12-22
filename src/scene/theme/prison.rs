//! A prison block: poured concrete floors, concrete walls painted grey-green
//! up to a dark line, barred windows and steel desks.

use crate::scene::palette::{Palette, Shell};
use crate::scene::theme::classic;

pub const PALETTE: Palette = Palette {
    outside: (16, 18, 20),
    floor: (124, 126, 124),
    wall: (176, 178, 172),
    shell: Shell {
        tint: 0,
        floor_alt: (134, 136, 134),
        seam: (84, 86, 86),
        dado: (108, 130, 116),
        trim: (62, 78, 68),
        wall_alt: (146, 150, 146),
        iron: (58, 62, 68),
        ..classic::PALETTE.shell
    },
    frame: (92, 96, 100),
    glass: (150, 178, 172),
    desk: (170, 182, 194),
    leg: (66, 72, 80),
    upholstery: (66, 90, 82),
    ..classic::PALETTE
};
