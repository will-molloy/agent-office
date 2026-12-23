//! A cosy office: a warm woven carpet, cream striped walls over walnut
//! panelling, a rug under each desk pair and dark walnut desks.

mod bookcase;
mod card_catalogue;
mod chess;
mod curio_cabinet;
mod decor;
mod drawing_table;
mod fireplace;
mod furnishings;
mod gallery;
mod globe;
mod gramophone;
mod grandfather_clock;
mod microscope_table;
mod outfit;
mod piano;
mod reading_lamp;
mod stamp_desk;
mod tea_trolley;
mod writing_desk;

use crate::scene::glow::Glow;
use crate::scene::layout::{Furniture, Layout};
use crate::scene::palette::{Palette, Shell};
use crate::scene::props::{Rooms, Sided, Walls, plant, pool};
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::theme::Theme;

/// The fire, the pendulum and the turning record of each prop that has one.
fn glows(layout: &Layout) -> Vec<Glow> {
    let props = layout
        .pieces
        .iter()
        .filter_map(|piece| match piece.furniture {
            Furniture::Prop(prop) if std::ptr::eq(prop, &fireplace::PROP) => {
                Some(fireplace::glow(piece))
            }
            Furniture::Prop(prop) if std::ptr::eq(prop, &grandfather_clock::PROP) => {
                Some(grandfather_clock::glow(piece))
            }
            Furniture::Prop(prop) if std::ptr::eq(prop, &gramophone::PROP) => {
                Some(gramophone::glow(piece))
            }
            _ => None,
        });
    props.collect()
}

pub static THEME: Theme = Theme {
    name: "carpet",
    about: "A woven carpet, cream walls over walnut panelling and a rug under each desk pair",
    palette: Palette {
        outside: (30, 22, 20),
        floor: (204, 160, 118),
        wall: (232, 218, 192),
        shell: Shell {
            tint: 1,
            floor_alt: (209, 166, 124),
            seam: (186, 142, 102),
            dado: (104, 68, 48),
            trim: (72, 46, 32),
            wall_alt: (222, 204, 174),
            rug: (236, 220, 190),
            rug_edge: (168, 104, 78),
            ..Palette::STANDARD.shell
        },
        wood: (168, 118, 76),
        desk: (96, 62, 42),
        leg: (62, 40, 28),
        upholstery: (46, 92, 98),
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
    games: &[chess::GAME, pool::GAME],
    rooms: Rooms {
        research: Walls {
            back: &[
                &bookcase::PROP,
                &globe::PROP,
                &card_catalogue::PROP,
                &curio_cabinet::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&globe::PROP),
                Sided::new(&card_catalogue::PROP),
                Sided::new(&curio_cabinet::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        design: Walls {
            back: &[
                &drawing_table::PROP,
                &gallery::PROP,
                &reading_lamp::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&drawing_table::PROP),
                Sided::new(&reading_lamp::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        dev: Walls {
            back: &[
                &writing_desk::PROP,
                &grandfather_clock::PROP,
                &card_catalogue::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&writing_desk::PROP),
                Sided::new(&grandfather_clock::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        test: Walls {
            back: &[
                &microscope_table::PROP,
                &curio_cabinet::PROP,
                &stamp_desk::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&microscope_table::PROP),
                Sided::new(&stamp_desk::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        review: Walls {
            back: &[
                &stamp_desk::PROP,
                &card_catalogue::PROP,
                &bookcase::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&stamp_desk::PROP),
                Sided::new(&card_catalogue::PROP),
                Sided::new(&reading_lamp::PROP),
                Sided::new(&plant::PROP),
            ],
        },
        idle: Walls {
            back: &[
                &fireplace::PROP,
                &gramophone::PROP,
                &tea_trolley::PROP,
                &grandfather_clock::PROP,
                &piano::PROP,
                &reading_lamp::PROP,
                &globe::PROP,
                &plant::PROP,
            ],
            sides: &[
                Sided::new(&gramophone::PROP),
                Sided::new(&tea_trolley::PROP),
                Sided::new(&globe::PROP),
                Sided::new(&reading_lamp::PROP),
                Sided::new(&plant::PROP),
            ],
        },
    },
};
