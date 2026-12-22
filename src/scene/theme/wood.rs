//! A log cabin: walnut planks under dark panelling and sand walls, with a wood
//! stove, an axe-throwing target, a canoe on trestles and a cornhole court.
//! Everyone wears plaid flannel, braces and a woolly hat.

mod antler_rack;
mod art;
mod axe_target;
mod canoe;
mod chopping_block;
mod cornhole;
mod fishing_rods;
mod furnishings;
mod herb_rack;
mod ledger_desk;
mod log_stack;
mod outfit;
mod quilt_rack;
mod stove;
mod trail_map;
mod workbench;

use crate::scene::palette::{Palette, Shell};
use crate::scene::props::{Furnishings, Rooms, Sided, Walls, bookshelf, plant, pool, table_tennis};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "wood",
    about: "A log cabin of walnut planks and panelling, with flannel shirts and a stove",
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
    glows: stove::glows,
    outfit: outfit::OUTFIT,
    furnishings: Furnishings {
        cooler: furnishings::cooler,
        coffee: furnishings::coffee,
        couch: furnishings::couch,
        arm: furnishings::arm,
        coffee_table: furnishings::coffee_table,
    },
    games: &[cornhole::GAME, table_tennis::GAME, pool::GAME],
    rooms: Rooms {
        research: Walls {
            back: &[
                &trail_map::PROP,
                &herb_rack::PROP,
                &bookshelf::PROP,
                &plant::PROP,
            ],
            sides: &[Sided::new(&herb_rack::PROP), Sided::new(&plant::PROP)],
        },
        design: Walls {
            back: &[&workbench::PROP, &quilt_rack::PROP, &plant::PROP],
            sides: &[
                Sided::new(&workbench::PROP),
                Sided::new(&quilt_rack::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        dev: Walls {
            back: &[
                &stove::PROP,
                &chopping_block::PROP,
                &log_stack::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&log_stack::PROP),
                Sided::new(&stove::PROP),
                Sided::new(&chopping_block::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        test: Walls {
            back: &[&fishing_rods::PROP, &axe_target::PROP, &plant::PROP],
            sides: &[Sided::new(&fishing_rods::PROP), Sided::new(&plant::PROP)],
        },
        review: Walls {
            back: &[
                &ledger_desk::PROP,
                &antler_rack::PROP,
                &bookshelf::PROP,
                &plant::PROP,
            ],
            sides: &[Sided::new(&ledger_desk::PROP), Sided::new(&plant::PROP)],
        },
        idle: Walls {
            back: &[
                &canoe::PROP,
                &axe_target::PROP,
                &stove::PROP,
                &antler_rack::PROP,
                &plant::PROP,
                &fishing_rods::PROP,
                &bookshelf::PROP,
            ],
            sides: &[
                Sided::new(&canoe::PROP),
                Sided::new(&stove::PROP),
                Sided::new(&fishing_rods::PROP),
                Sided::new(&herb_rack::PROP),
                Sided::new(&plant::PROP),
            ],
        },
    },
};
