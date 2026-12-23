//! A castle dungeon: grey flagstones, rough stone walls hung with a banner in
//! each room's colour between two flickering torches, and heavy oak desks.
//! Agents wear tunics and spar with swords in a sand ring.

use crate::scene::glow::Glow;
use crate::scene::layout::Layout;
use crate::scene::palette::{Palette, Shell};
use crate::scene::props::{Furnishings, Rooms, Sided, Walls, bookshelf, dartboard, plant};
use crate::scene::room_shell::openings::torches;
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

mod alchemy_shelf;
mod anvil;
mod archery;
mod armour_stand;
mod art;
mod cauldron;
mod chest;
mod dummy;
mod forge;
mod furnishings;
mod heraldry;
mod keg;
mod lectern;
mod map_table;
mod outfit;
mod scroll_rack;
mod sparring;
mod sword;
mod weapon_rack;

/// The torches' flames, and the fires under cauldrons and in forges.
fn glows(layout: &Layout) -> Vec<Glow> {
    let mut glows = torches::glows(layout);
    glows.extend(cauldron::glows(layout));
    glows.extend(forge::glows(layout));
    glows
}

pub static THEME: Theme = Theme {
    name: "dungeon",
    about: "Flagstone floors, torchlit stone walls and heavy oak desks, with sword sparring",
    palette: Palette {
        outside: (14, 14, 20),
        floor: (104, 104, 114),
        wall: (92, 92, 104),
        shell: Shell {
            tint: 1,
            floor_alt: (120, 118, 126),
            seam: (48, 48, 58),
            dado: (70, 70, 82),
            trim: (50, 50, 60),
            wall_alt: (44, 44, 54),
            ..Palette::STANDARD.shell
        },
        wood: (112, 74, 48),
        desk: (128, 80, 44),
        leg: (60, 38, 24),
        upholstery: (112, 36, 40),
        ..Palette::STANDARD
    },
    style: Style {
        floor: FloorPattern::Flags,
        wall: WallFinish::Stone,
        openings: Openings::Torches,
        rugs: Rugs::None,
    },
    glows,
    outfit: outfit::OUTFIT,
    furnishings: Furnishings {
        cooler: furnishings::cooler,
        coffee: furnishings::coffee,
        couch: furnishings::couch,
        arm: furnishings::arm,
        coffee_table: furnishings::coffee_table,
    },
    games: &[sparring::GAME],
    rooms: Rooms {
        research: Walls {
            back: &[
                &lectern::PROP,
                &alchemy_shelf::PROP,
                &cauldron::PROP,
                &bookshelf::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&lectern::PROP),
                Sided::new(&alchemy_shelf::PROP),
                Sided::new(&cauldron::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        design: Walls {
            back: &[
                &map_table::PROP,
                &heraldry::PROP,
                &bookshelf::PROP,
                &plant::PROP,
            ],
            sides: &[Sided::new(&map_table::PROP), Sided::new(&plant::PROP)],
        },
        dev: Walls {
            back: &[&forge::PROP, &anvil::PROP, &weapon_rack::PROP, &plant::PROP],
            sides: &[
                Sided::new(&forge::PROP),
                Sided::new(&anvil::PROP),
                Sided::new(&weapon_rack::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        test: Walls {
            back: &[
                &dummy::PROP,
                &archery::PROP,
                &weapon_rack::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&dummy::PROP),
                Sided::new(&weapon_rack::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        review: Walls {
            back: &[
                &scroll_rack::PROP,
                &armour_stand::PROP,
                &lectern::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&scroll_rack::PROP),
                Sided::new(&armour_stand::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        idle: Walls {
            back: &[
                &chest::PROP,
                &keg::PROP,
                &cauldron::PROP,
                &weapon_rack::PROP,
                &dartboard::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&chest::PROP),
                Sided::new(&keg::PROP),
                Sided::new(&cauldron::PROP),
                Sided::new(&weapon_rack::PROP),
                Sided::new(&plant::PROP),
            ],
        },
    },
};
