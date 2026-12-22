//! A soft pink office: blush walls over white panelling, a pink woven carpet
//! with a rose rug under each desk pair, white desks on rose-gold legs and
//! berry chairs.

use crate::scene::palette::{Palette, Shell};
use crate::scene::theme::classic;

pub const PALETTE: Palette = Palette {
    outside: (38, 22, 32),
    floor: (234, 178, 194),
    wall: (248, 220, 226),
    shell: Shell {
        tint: 1,
        floor_alt: (240, 188, 204),
        seam: (214, 152, 172),
        dado: (252, 244, 242),
        trim: (226, 170, 186),
        wall_alt: (242, 206, 214),
        rug: (214, 118, 152),
        rug_edge: (252, 232, 232),
        ..classic::PALETTE.shell
    },
    frame: (214, 168, 184),
    wood: (232, 198, 180),
    desk: (250, 246, 244),
    leg: (192, 124, 108),
    upholstery: (150, 38, 92),
    ..classic::PALETTE
};
