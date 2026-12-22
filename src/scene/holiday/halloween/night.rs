//! A theme's palette at night.
//!
//! Every colour sinks towards a deep blue, the lighter ones further than the
//! darker ones, so a dark floor stays apart from a dark head of hair. Lights,
//! screens, status colours and flames keep their day colours and so glow
//! against the dimmer room, and the glass turns to night sky.
//!
//! Each theme's night palette is made once, the first time a room asks for it.

use std::ptr;
use std::sync::OnceLock;

use crate::scene::palette::{Palette, Shell};
use crate::scene::raster::{Rgb, blend};
use crate::scene::theme::{THEMES, Theme};

/// The colour the room sinks towards.
const DUSK: Rgb = (20, 24, 64);

/// The night sky in a window.
const SKY: Rgb = (22, 30, 78);

/// How many tenths of the way to `DUSK` the lightest colours sink, and the
/// least any colour sinks.
const MOST: u16 = 5;
const LEAST: u16 = 1;

/// The brightness at which a colour sinks the most.
const BRIGHT: u16 = 160;

static NIGHT: [OnceLock<Palette>; THEMES.len()] = [const { OnceLock::new() }; THEMES.len()];

/// `theme`'s palette at night.
pub fn palette(theme: &'static Theme) -> &'static Palette {
    let listed = THEMES.iter().position(|&t| ptr::eq(t, theme));
    let i = listed.expect("a listed theme");
    NIGHT[i].get_or_init(|| dim(&theme.palette))
}

/// How bright `colour` is, from 0 to 255.
fn brightness((r, g, b): Rgb) -> u16 {
    (u16::from(r) * 3 + u16::from(g) * 6 + u16::from(b)) / 10
}

/// `colour` at night.
fn sink(colour: Rgb) -> Rgb {
    let tenths = (brightness(colour) * MOST / BRIGHT).clamp(LEAST, MOST);
    blend(colour, DUSK, tenths)
}

fn dim(day: &Palette) -> Palette {
    let night = day.map(sink);
    Palette {
        glass: SKY,
        screen: day.screen,
        code: day.code,
        tablet: day.tablet,
        on: day.on,
        fail: day.fail,
        alert: day.alert,
        green: day.green,
        marquee: day.marquee,
        lit: day.lit,
        highlight: day.highlight,
        shell: Shell {
            fire: day.shell.fire,
            ..night.shell
        },
        ..night
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::avatar::draw::Colours;

    fn day(theme: &Theme) -> &Palette {
        &theme.palette
    }

    #[test]
    fn night_is_darker_than_day_and_keeps_the_lights_and_the_flames() {
        for theme in THEMES {
            let (day, night) = (day(theme), palette(theme));
            let what = theme.name;

            assert!(brightness(night.floor) < brightness(day.floor), "{what}");
            assert!(brightness(night.wall) < brightness(day.wall), "{what}");
            assert_eq!(night.glass, SKY, "{what}");
            let kept = |p: &Palette| {
                (
                    [p.screen, p.on, p.fail, p.alert, p.green, p.marquee, p.lit],
                    (p.code, p.tablet, p.highlight, p.shell.fire),
                )
            };
            assert_eq!(kept(night), kept(day), "{what}");
        }
    }

    /// The darkest and the lightest hair an agent can have.
    fn hair() -> [Rgb; 2] {
        [1, 4].map(|n| Colours::of(n << 8, false).hair)
    }

    /// The WCAG relative luminance of `colour`.
    fn luminance((r, g, b): Rgb) -> f32 {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    fn contrast(a: Rgb, b: Rgb) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn the_darkest_and_lightest_hair_stand_out_from_the_night_floor_and_wall() {
        for theme in THEMES {
            let (day, night) = (&theme.palette, palette(theme));
            for hair in hair() {
                for (by_day, by_night) in [(day.floor, night.floor), (day.wall, night.wall)] {
                    let (was, now) = (contrast(hair, by_day), contrast(hair, by_night));
                    assert!(
                        now >= was.min(1.5),
                        "{} {hair:?}: {was} by day, {now}",
                        theme.name
                    );
                }
            }
        }
    }

    #[test]
    fn each_theme_has_one_night_palette_that_is_made_once() {
        for theme in THEMES {
            assert!(ptr::eq(palette(theme), palette(theme)), "{}", theme.name);
        }
    }

    #[test]
    fn the_darker_a_colour_the_less_it_sinks() {
        let lost = |c: Rgb| brightness(c).saturating_sub(brightness(sink(c)));

        assert!(lost((250, 250, 250)) > lost((120, 120, 120)));
        assert!(lost((120, 120, 120)) > lost((40, 40, 40)));
    }
}
