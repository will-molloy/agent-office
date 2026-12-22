//! Colours for what text means, in the terminal's own palette.
//!
//! Normal text uses the terminal's default foreground and nothing sets a
//! background. Secondary text is dimmed rather than drawn in a fixed grey.

use ratatui::style::{Color, Modifier, Style};

use crate::domain::room::{Department, Room};

/// Which palette to use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum ThemeChoice {
    /// Guess from the `COLORFGBG` hint, falling back to dark.
    #[default]
    Auto,

    /// Colours for a dark background.
    Dark,

    /// Colours for a light background.
    Light,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    Dark,
    Light,

    /// `NO_COLOR` is set, so styles use modifiers only.
    #[default]
    Plain,
}

/// What a piece of text means, which decides how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Bold,

    /// Supports the main text, such as hints and quiet agents.
    Secondary,

    /// An agent at work.
    Active,
    Room(Room),

    /// An agent that needs the person, bold even without colour.
    Attention,
}

impl Palette {
    /// The palette for `choice` in this terminal.
    pub fn detect(choice: ThemeChoice) -> Palette {
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        Palette::resolve(choice, no_color, std::env::var("COLORFGBG").ok().as_deref())
    }

    /// `colorfgbg` is like `15;0`, and its last field is the background colour index.
    fn resolve(choice: ThemeChoice, no_color: bool, colorfgbg: Option<&str>) -> Palette {
        let light_background = || {
            let background: u8 = colorfgbg?.rsplit(';').next()?.trim().parse().ok()?;
            Some(matches!(background, 7 | 9..=15))
        };
        match choice {
            _ if no_color => Palette::Plain,
            ThemeChoice::Dark => Palette::Dark,
            ThemeChoice::Light => Palette::Light,
            ThemeChoice::Auto if light_background() == Some(true) => Palette::Light,
            ThemeChoice::Auto => Palette::Dark,
        }
    }

    pub fn style(self, tone: Tone) -> Style {
        let (dark, light) = match tone {
            Tone::Plain => return Style::new(),
            Tone::Bold => return Style::new().add_modifier(Modifier::BOLD),
            Tone::Secondary | Tone::Room(Room::Idle) => {
                return Style::new().add_modifier(Modifier::DIM);
            }
            Tone::Active | Tone::Room(Room::Department(Department::Dev)) => {
                (Color::LightGreen, Color::Green)
            }
            Tone::Room(Room::Department(Department::Research)) => (Color::LightBlue, Color::Blue),
            Tone::Room(Room::Department(Department::Design)) => {
                (Color::Indexed(213), Color::Indexed(162))
            }
            Tone::Room(Room::Department(Department::Test)) => (Color::Yellow, Color::Indexed(130)),
            Tone::Room(Room::Department(Department::Review)) => (Color::LightCyan, Color::Cyan),
            Tone::Attention => {
                let bold = Style::new().add_modifier(Modifier::BOLD);
                return bold.patch(self.fg(Color::LightRed, Color::Red));
            }
        };
        self.fg(dark, light)
    }

    /// The foreground for a dark or light background, or none without colour.
    fn fg(self, dark: Color, light: Color) -> Style {
        match self {
            Palette::Dark => Style::new().fg(dark),
            Palette::Light => Style::new().fg(light),
            Palette::Plain => Style::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_honours_no_color_then_the_choice_then_the_background_hint() {
        let resolve = |choice, hint| Palette::resolve(choice, false, hint);

        assert_eq!(
            Palette::resolve(ThemeChoice::Dark, true, None),
            Palette::Plain
        );
        assert_eq!(resolve(ThemeChoice::Light, Some("15;0")), Palette::Light);
        assert_eq!(resolve(ThemeChoice::Auto, Some("0;15")), Palette::Light);
        assert_eq!(
            resolve(ThemeChoice::Auto, Some("15;default;0")),
            Palette::Dark
        );
        assert_eq!(resolve(ThemeChoice::Auto, Some("garbage")), Palette::Dark);
        assert_eq!(resolve(ThemeChoice::Auto, None), Palette::Dark);
    }
}
