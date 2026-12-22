//! A soft pink office: blush walls over white panelling, a pink woven carpet
//! with a rose rug under each desk pair, white desks on rose-gold legs and
//! berry chairs.

use crate::scene::glow::Glow;
use crate::scene::layout::Layout;
use crate::scene::palette::{Palette, Shell};
use crate::scene::props::table_tennis;
use crate::scene::props::{Rooms, Sided, Walls};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

mod art;
mod book_tower;
mod claw_machine;
mod cupcake;
mod dance;
mod flower_stand;
mod furnishings;
mod gumball;
mod moodboard;
mod neon;
mod outfit;
mod plush_shelf;
mod server;
mod sewing;
mod stamp_table;
mod telescope;
mod tick_board;
mod vanity;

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
        mat: (250, 236, 238),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Weave,
        wall: WallFinish::Panelled,
        openings: Openings::Windows,
        rugs: Rugs::Bordered,
    },
    glows,
    outfit: outfit::OUTFIT,
    furnishings: furnishings::FURNISHINGS,
    games: &[dance::GAME, table_tennis::GAME],
    rooms: Rooms {
        research: Walls {
            back: &[&telescope::PROP, &book_tower::PROP, &flower_stand::PROP],
            sides: &[
                Sided::new(&telescope::PROP),
                Sided::new(&flower_stand::PROP),
            ],
        },
        design: Walls {
            back: &[&sewing::PROP, &moodboard::PROP, &flower_stand::PROP],
            sides: &[Sided::new(&sewing::PROP), Sided::new(&flower_stand::PROP)],
        },
        dev: Walls {
            back: &[&neon::PROP, &server::PROP, &flower_stand::PROP],
            sides: &[Sided::new(&server::PROP), Sided::new(&flower_stand::PROP)],
        },
        test: Walls {
            back: &[&cupcake::PROP, &tick_board::PROP, &flower_stand::PROP],
            sides: &[Sided::new(&cupcake::PROP), Sided::new(&flower_stand::PROP)],
        },
        review: Walls {
            back: &[
                &vanity::PROP,
                &stamp_table::PROP,
                &book_tower::PROP,
                &flower_stand::PROP,
            ],
            sides: &[
                Sided::new(&vanity::PROP),
                Sided::new(&stamp_table::PROP),
                Sided::new(&flower_stand::PROP),
            ],
        },
        idle: Walls {
            back: &[
                &claw_machine::PROP,
                &gumball::PROP,
                &plush_shelf::PROP,
                &neon::PROP,
                &flower_stand::PROP,
            ],
            sides: &[
                Sided::new(&claw_machine::PROP),
                Sided::new(&gumball::PROP),
                Sided::new(&plush_shelf::PROP),
                Sided::new(&flower_stand::PROP),
            ],
        },
    },
};

/// The theme's glows: the dance floors' tiles, neon signs and vanity bulbs.
fn glows(layout: &Layout) -> Vec<Glow> {
    let mut all = dance::glows(layout);
    all.extend(neon::glows(layout));
    all.extend(vanity::glows(layout));
    all
}
