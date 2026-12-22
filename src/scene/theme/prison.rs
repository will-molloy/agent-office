//! A prison block: poured concrete floors, concrete walls painted grey-green
//! up to a dark line, barred windows and steel desks.

use crate::scene::palette::{Accents, Palette, Shell};
use crate::scene::props::{Furnishings, Rooms, Sided, Walls, bookshelf, plant, pool, vending};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

mod basketball;
mod bunk;
mod cctv;
mod evidence_board;
mod fingerprint;
mod furnishings;
mod laundry_cart;
mod law_library;
mod lockers;
mod mugshot;
mod outfit;
mod payphone;
mod plate_press;
mod tally_wall;
mod weights;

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
        mat: (58, 72, 66),
        accents: Accents {
            idle: (96, 124, 110),
            ..Palette::STANDARD.accents
        },
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Slabs,
        wall: WallFinish::Painted,
        openings: Openings::Bars,
        rugs: Rugs::None,
    },
    glows: |_| Vec::new(),
    outfit: outfit::OUTFIT,
    furnishings: Furnishings {
        cooler: furnishings::cooler,
        coffee: furnishings::coffee,
        couch: furnishings::couch,
        arm: furnishings::arm,
        coffee_table: furnishings::coffee_table,
    },
    games: &[basketball::GAME, pool::GAME],
    rooms: Rooms {
        research: Walls {
            back: &[&evidence_board::PROP, &law_library::PROP, &plant::PROP],
            sides: &[
                Sided::new(&law_library::PROP),
                Sided::new(&laundry_cart::PROP),
            ],
        },
        design: Walls {
            back: &[
                &tally_wall::PROP,
                &mugshot::PROP,
                &evidence_board::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&tally_wall::PROP),
                Sided::new(&mugshot::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        dev: Walls {
            back: &[
                &plate_press::PROP,
                &cctv::PROP,
                &lockers::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&plate_press::PROP),
                Sided::new(&cctv::PROP),
                Sided::new(&laundry_cart::PROP),
            ],
        },
        test: Walls {
            back: &[
                &fingerprint::PROP,
                &lockers::PROP,
                &cctv::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&fingerprint::PROP),
                Sided::new(&lockers::PROP),
                Sided::new(&laundry_cart::PROP),
            ],
        },
        review: Walls {
            back: &[
                &law_library::PROP,
                &evidence_board::PROP,
                &mugshot::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&law_library::PROP),
                Sided::new(&evidence_board::PROP),
                Sided::new(&laundry_cart::PROP),
            ],
        },
        idle: Walls {
            back: &[
                &weights::PROP,
                &bunk::PROP,
                &payphone::PROP,
                &mugshot::PROP,
                &tally_wall::PROP,
                &vending::PROP,
                &plant::PROP,
                &bookshelf::PROP,
            ],
            sides: &[
                Sided::new(&weights::PROP),
                Sided::new(&bunk::PROP),
                Sided::new(&payphone::PROP),
                Sided::new(&mugshot::PROP),
                Sided::new(&vending::PROP),
                Sided::new(&laundry_cart::PROP),
            ],
        },
    },
};
