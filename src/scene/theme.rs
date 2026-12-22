//! The office's themes: the looks a person can pick for every room.
//!
//! A theme is a closed set. Each variant says which `Palette` the scene is
//! drawn in and how its shell is built, so drawing never branches on a name.

mod carpet;
pub(super) mod classic;
mod dungeon;
mod pink;
mod prison;
mod wood;

use crate::scene::palette::Palette;
use crate::scene::room_shell::style::{FloorPattern, Openings, Style, WallFinish};

/// A look for the whole office.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, clap::ValueEnum)]
pub enum Theme {
    /// Blue-grey walls over a checkered floor in each room's accent.
    #[default]
    Classic,

    /// A warm woven carpet, panelled walls and a rug under each desk pair.
    Carpet,

    /// Walnut plank floors under panelled walls, with light desks.
    Wood,

    /// Flagstones and rough stone walls, lit by torches and hung with banners.
    Dungeon,

    /// Concrete floors and walls, barred windows and steel desks.
    Prison,

    /// Blush walls, a soft pink carpet, white desks and berry chairs.
    Pink,
}

impl Theme {
    /// Every theme, in the order they are listed.
    pub const ALL: [Theme; 6] = [
        Theme::Classic,
        Theme::Carpet,
        Theme::Wood,
        Theme::Dungeon,
        Theme::Prison,
        Theme::Pink,
    ];

    /// The colours the scene is drawn in.
    pub fn palette(self) -> &'static Palette {
        match self {
            Theme::Classic => &classic::PALETTE,
            Theme::Carpet => &carpet::PALETTE,
            Theme::Wood => &wood::PALETTE,
            Theme::Dungeon => &dungeon::PALETTE,
            Theme::Prison => &prison::PALETTE,
            Theme::Pink => &pink::PALETTE,
        }
    }

    /// How the room's shell is built.
    pub fn style(self) -> Style {
        match self {
            Theme::Classic => Style {
                floor: FloorPattern::Checker,
                wall: WallFinish::Plain,
                openings: Openings::Windows,
                rugs: false,
            },
            Theme::Carpet => Style {
                floor: FloorPattern::Weave,
                wall: WallFinish::Panelled,
                openings: Openings::Windows,
                rugs: true,
            },
            Theme::Wood => Style {
                floor: FloorPattern::Planks,
                wall: WallFinish::Panelled,
                openings: Openings::Windows,
                rugs: false,
            },
            Theme::Dungeon => Style {
                floor: FloorPattern::Flags,
                wall: WallFinish::Stone,
                openings: Openings::Torches,
                rugs: false,
            },
            Theme::Prison => Style {
                floor: FloorPattern::Slabs,
                wall: WallFinish::Painted,
                openings: Openings::Bars,
                rugs: false,
            },
            Theme::Pink => Style {
                floor: FloorPattern::Weave,
                wall: WallFinish::Panelled,
                openings: Openings::Windows,
                rugs: true,
            },
        }
    }

    /// The theme's name as the command line spells it.
    pub fn name(self) -> &'static str {
        match self {
            Theme::Classic => "classic",
            Theme::Carpet => "carpet",
            Theme::Wood => "wood",
            Theme::Dungeon => "dungeon",
            Theme::Prison => "prison",
            Theme::Pink => "pink",
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::ValueEnum;

    use super::*;
    use crate::scene::raster::dark;

    #[test]
    fn every_theme_parses_from_its_name() {
        for theme in Theme::ALL {
            assert_eq!(Theme::from_str(theme.name(), false), Ok(theme));
        }
    }

    #[test]
    fn all_lists_every_variant_once() {
        assert_eq!(Theme::ALL.as_slice(), Theme::value_variants());
    }

    #[test]
    fn classic_desks_are_its_wood_with_darker_legs() {
        let p = Theme::Classic.palette();

        assert_eq!(p.desk, p.wood);
        assert_eq!(p.leg, dark(p.wood));
    }
}
