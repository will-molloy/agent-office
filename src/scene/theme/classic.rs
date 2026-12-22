//! The classic office: cool blue-grey walls over a checkered floor in each
//! room's accent, and warm wood furniture.

use crate::scene::palette::{Accents, Palette};
use crate::scene::room_shell::style::{FloorPattern, Openings, Style, WallFinish};
use crate::scene::theme::Theme;

pub static THEME: Theme = Theme {
    name: "classic",
    about: "Blue-grey walls over a checkered floor in each room's colour",
    palette: Palette {
        outside: (22, 20, 32),
        floor: (150, 132, 112),
        accents: Accents {
            research: (80, 140, 230),
            design: (240, 110, 190),
            dev: (90, 200, 110),
            test: (230, 200, 70),
            review: (80, 200, 210),
            idle: (220, 140, 90),
        },
        wall: (176, 180, 200),
        mat: (150, 60, 56),
        frame: (70, 74, 96),
        glass: (126, 176, 222),
        wood: (176, 124, 76),
        desk: (176, 124, 76),
        leg: (123, 86, 53),
        metal: (120, 126, 140),
        dark: (44, 46, 58),
        paper: (238, 238, 232),
        print: (200, 200, 196),
        screen: (24, 36, 56),
        upholstery: (60, 64, 80),
        mug: (210, 80, 70),
        coffee: (90, 60, 40),
        tablet: (90, 120, 200),
        books: [
            (200, 70, 70),
            (70, 110, 200),
            (230, 190, 70),
            (70, 160, 100),
            (160, 90, 180),
        ],
        flasks: [(90, 210, 220), (150, 230, 90), (230, 120, 200)],
        code: [
            (120, 200, 250),
            (240, 200, 90),
            (130, 220, 130),
            (230, 120, 200),
        ],
        ink: [
            (90, 120, 200),
            (240, 110, 190),
            (90, 170, 110),
            (230, 150, 60),
        ],
        on: (90, 230, 120),
        fail: (230, 80, 70),
        alert: (240, 80, 70),
        green: (90, 200, 110),
        marquee: (250, 200, 70),
        lit: (255, 230, 90),
        highlight: (96, 224, 72),
    },
    style: Style {
        floor: FloorPattern::Checker,
        wall: WallFinish::Plain,
        openings: Openings::Windows,
    },
};
