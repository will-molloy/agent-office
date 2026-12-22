//! A warm office: walnut plank floors, sand walls over dark panelling, and
//! light oak desks that stand out from the boards.

use crate::scene::palette::{Palette, Shell};
use crate::scene::theme::classic;

pub const PALETTE: Palette = Palette {
    outside: (28, 20, 16),
    floor: (132, 86, 54),
    wall: (224, 204, 170),
    shell: Shell {
        tint: 1,
        floor_alt: (150, 100, 64),
        seam: (84, 52, 34),
        dado: (92, 60, 42),
        trim: (62, 40, 28),
        wall_alt: (214, 192, 156),
        ..classic::PALETTE.shell
    },
    wood: (196, 146, 92),
    desk: (222, 186, 132),
    leg: (104, 72, 48),
    upholstery: (52, 70, 84),
    ..classic::PALETTE
};
