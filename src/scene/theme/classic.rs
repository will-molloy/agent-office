//! The classic office: cool blue-grey walls over a checkered floor in each
//! room's accent, and warm wood furniture.

use crate::scene::palette::Palette;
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
};
