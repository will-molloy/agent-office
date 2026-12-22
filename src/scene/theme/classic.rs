//! The classic office: cool blue-grey walls over a checkered floor in each
//! room's accent, and warm wood furniture.

use crate::scene::avatar::outfit::Outfit;
use crate::scene::palette::Palette;
use crate::scene::props::{
    Furnishings, Rooms, Sided, Walls, arcade, big_screen, bookshelf, bug_board, cabinets,
    couch_set, dartboard, drinks, easel, fish_tank, jukebox, lab_bench, pinboard, plant, pool,
    printer, rack, reading_table, screens, table_tennis, test_rack, vending, whiteboard,
};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "classic",
    about: "Blue-grey walls over a checkered floor in each room's colour",
    palette: Palette::STANDARD,
    style: Style {
        floor: FloorPattern::Checker,
        wall: WallFinish::Plain,
        openings: Openings::Windows,
        rugs: Rugs::None,
    },
    glows: |_| Vec::new(),
    outfit: Outfit {
        shirts: &[
            (74, 140, 255),
            (224, 72, 72),
            (60, 179, 113),
            (155, 89, 182),
            (255, 159, 64),
            (32, 178, 170),
        ],
        trousers: (52, 60, 92),
        over: None,
        headwear: None,
    },
    furnishings: Furnishings {
        cooler: drinks::cooler,
        coffee: drinks::coffee,
        couch: couch_set::couch,
        arm: couch_set::arm,
        coffee_table: couch_set::coffee_table,
    },
    games: &[table_tennis::GAME, pool::GAME],
    rooms: Rooms {
        research: Walls {
            back: &[&lab_bench::PROP, &bookshelf::PROP, &plant::PROP],
            sides: &[Sided::new(&lab_bench::PROP), Sided::new(&plant::PROP)],
        },
        design: Walls {
            back: &[
                &whiteboard::PROP,
                &pinboard::PROP,
                &easel::PROP,
                &plant::PROP,
            ],
            sides: &[Sided::new(&plant::PROP)],
        },
        dev: Walls {
            back: &[&big_screen::PROP, &rack::PROP, &printer::PROP, &plant::PROP],
            sides: &[
                Sided::new(&rack::PROP),
                Sided::new(&printer::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        test: Walls {
            back: &[
                &test_rack::PROP,
                &bug_board::PROP,
                &screens::PROP,
                &plant::PROP,
            ],
            sides: &[Sided::new(&test_rack::PROP), Sided::new(&plant::PROP)],
        },
        review: Walls {
            back: &[
                &reading_table::PROP,
                &cabinets::PROP,
                &bookshelf::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&reading_table::PROP),
                Sided::new(&cabinets::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        idle: Walls {
            back: &[
                &arcade::PROP,
                &fish_tank::PROP,
                &plant::PROP,
                &dartboard::PROP,
                &vending::PROP,
                &jukebox::PROP,
                &bookshelf::PROP,
            ],
            sides: &[
                Sided::new(&arcade::PROP),
                Sided::new(&fish_tank::PROP),
                Sided::new(&plant::PROP),
                Sided::new(&vending::PROP),
                Sided::new(&jukebox::PROP),
            ],
        },
    },
};
