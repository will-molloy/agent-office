//! A theme's palette at night: every colour sinks towards violet, while
//! lights and screens keep their glow.

use std::sync::OnceLock;

use crate::scene::palette::Palette;
use crate::scene::raster::{Rgb, blend};
use crate::scene::theme::Theme;

/// The colour the room sinks towards, and how many tenths of the way.
const DUSK: Rgb = (18, 12, 44);
const SINK: u16 = 3;

/// The night sky in a window.
const SKY: Rgb = (34, 42, 96);

static NIGHT: [OnceLock<Palette>; Theme::ALL.len()] = [const { OnceLock::new() }; Theme::ALL.len()];

/// `theme`'s palette at night.
pub fn palette(theme: Theme) -> &'static Palette {
    let i = Theme::ALL
        .iter()
        .position(|&t| t == theme)
        .expect("a theme");
    NIGHT[i].get_or_init(|| dim(theme.palette()))
}

fn dim(day: &Palette) -> Palette {
    let mut night = day.map(|c| blend(c, DUSK, SINK));
    night.glass = SKY;
    night.screen = day.screen;
    night.code = day.code;
    night.on = day.on;
    night.fail = day.fail;
    night.alert = day.alert;
    night.green = day.green;
    night.marquee = day.marquee;
    night.lit = day.lit;
    night.highlight = day.highlight;
    night.shell.fire = day.shell.fire;
    night
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_is_darker_than_day_and_keeps_the_lights() {
        let day = Theme::Classic.palette();
        let night = palette(Theme::Classic);

        assert_eq!(night.wall, blend(day.wall, DUSK, SINK));
        assert!(night.floor.0 < day.floor.0);
        assert_eq!(night.highlight, day.highlight);
        assert_eq!(night.on, day.on);
        assert_eq!(night.glass, SKY);
    }
}
