//! The office's themes: the looks the rooms can be drawn in.
//!
//! `THEMES` lists every theme, and a theme is one plain value in a file of its
//! own. Nothing else names a theme, so drawing never branches on one, and the
//! command line reads its choices from the list.

mod carpet;
mod classic;
mod dungeon;
#[cfg(test)]
pub mod fixture;
mod pink;
mod prison;
mod wood;

use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};

use crate::scene::avatar::outfit::Outfit;
use crate::scene::game::Game;
use crate::scene::glow::Glow;
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::props::{Furnishings, Rooms};
use crate::scene::room_shell::style::Style;

/// A look for the whole office.
///
/// A theme is identified by its name, so two themes are equal when their
/// names are, and comparing or hashing one never walks its palette.
#[derive(Debug)]
pub struct Theme {
    /// How the command line spells it, in lower case.
    pub name: &'static str,

    /// A line of help text for the command line.
    pub about: &'static str,

    /// The colours the scene is drawn in.
    pub palette: Palette,

    /// How each room's shell is built.
    pub style: Style,

    /// The props each room stands along its walls.
    pub rooms: Rooms,

    /// The glows a room's layout has, which a theme without any leaves empty.
    pub glows: fn(&Layout) -> Vec<Glow>,

    /// What every agent wears, robots included.
    pub outfit: Outfit,

    /// The Idle room's drinks machines and couch sets.
    pub furnishings: Furnishings,

    /// The games the Idle room's tables play, in the order its game cells
    /// take them, repeating.
    pub games: &'static [Game],
}

impl PartialEq for Theme {
    fn eq(&self, other: &Theme) -> bool {
        self.name == other.name
    }
}

impl Eq for Theme {}

impl std::hash::Hash for Theme {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

/// Every theme, in the order they are listed.
pub const THEMES: &[&Theme] = &[
    &classic::THEME,
    &carpet::THEME,
    &wood::THEME,
    &dungeon::THEME,
    &prison::THEME,
    &pink::THEME,
];

/// The theme used unless a person picks another.
pub const DEFAULT: &Theme = &classic::THEME;

/// A command line value parser that accepts exactly the listed names, with
/// each theme's `about` as its help.
pub fn value_parser() -> impl TypedValueParser<Value = &'static Theme> {
    let names = THEMES
        .iter()
        .map(|theme| PossibleValue::new(theme.name).help(theme.about));
    PossibleValuesParser::new(names).map(|name| {
        let listed = THEMES.iter().copied().find(|theme| theme.name == name);
        listed.expect("the parser accepts only listed names")
    })
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[test]
    fn names_are_distinct_lower_case_words() {
        let mut names: Vec<&str> = THEMES.iter().map(|theme| theme.name).collect();
        names.sort_unstable();
        names.dedup();

        assert_eq!(names.len(), THEMES.len());
        for name in names {
            assert!(
                !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase()),
                "{name:?}"
            );
        }
    }

    #[test]
    fn the_default_is_listed() {
        assert!(THEMES.contains(&DEFAULT));
    }

    #[test]
    fn the_value_parser_reads_each_listed_name_and_nothing_else() {
        #[derive(Parser)]
        struct Args {
            #[arg(long, value_parser = value_parser())]
            theme: &'static Theme,
        }
        let parse = |name: &str| {
            Args::try_parse_from(["test", "--theme", name])
                .ok()
                .map(|args| args.theme.name)
        };

        for theme in THEMES {
            assert_eq!(parse(theme.name), Some(theme.name));
        }
        assert_eq!(parse("no-such-theme"), None);
    }
}
