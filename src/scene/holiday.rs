//! The holidays the office is dressed for.
//!
//! `HOLIDAYS` lists every holiday, and a holiday is one plain value in a file
//! of its own. Nothing else names a holiday, so drawing never branches on one,
//! and the command line reads its choices from the list.
//!
//! A camera carries the `Dressing` it is drawn for, so every cached picture
//! and sprite is keyed by it.

mod christmas;
mod easter;
#[cfg(test)]
pub mod fixture;
mod halloween;
mod new_year;
pub mod spots;
pub mod swag;
mod valentines;

use chrono::NaiveDate;
use clap::builder::{PossibleValue, PossibleValuesParser, TypedValueParser};

use crate::scene::avatar::headwear::Headwear;
use crate::scene::glow::Glow;
use crate::scene::layout::{Layout, Piece};
use crate::scene::palette::Palette;
use crate::scene::raster::Raster;
use crate::scene::theme::Theme;

/// A holiday the office can be dressed for.
///
/// A holiday is identified by its name, so two holidays are equal when their
/// names are, and comparing or hashing one never walks its hooks.
#[derive(Debug)]
pub struct Holiday {
    /// How the command line spells it, in lower case with hyphens between words.
    pub name: &'static str,

    /// A line of help text for the command line.
    pub about: &'static str,

    /// Whether `auto` dresses the office for it on a date. No date may satisfy
    /// two holidays, and a holiday whose dates move computes them here.
    pub on: fn(NaiveDate) -> bool,

    /// What it adds to each room.
    pub dress: Dress,
}

impl PartialEq for Holiday {
    fn eq(&self, other: &Holiday) -> bool {
        self.name == other.name
    }
}

impl Eq for Holiday {}

impl std::hash::Hash for Holiday {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

/// What a holiday adds to a room, as one hook for each place drawing offers.
///
/// A hook reads the room from its `Layout`, whose camera carries the
/// `Dressing`. A holiday sets the hooks it uses and takes `Dress::NONE` for
/// the rest.
#[derive(Clone, Copy, Debug)]
pub struct Dress {
    /// Draws what lies flat on the floor, over the rugs and under the furniture.
    pub floor: fn(&mut Raster, &Layout),

    /// Draws what hangs on the back wall, over its openings.
    pub wall: fn(&mut Raster, &Layout),

    /// Draws what it adds to a piece of furniture, after the piece itself.
    pub on_piece: fn(&mut Raster, &Piece),

    /// The decorations it stands in the room, found on floor that nothing
    /// else uses. See `spots`.
    pub pieces: fn(&Layout) -> Vec<Piece>,

    /// What every agent wears on its head.
    pub headwear: Option<&'static Headwear>,

    /// What it adds to the room's glows, which change from beat to beat.
    pub glows: fn(&Layout) -> Vec<Glow>,

    /// The palette a room is drawn in, given its theme's. A holiday that
    /// recolours the room keeps one palette for each theme, so asking for it
    /// again costs a lookup.
    pub palette: fn(&'static Theme) -> &'static Palette,
}

impl Dress {
    /// A dress that adds nothing.
    pub const NONE: Dress = Dress {
        floor: |_, _| {},
        wall: |_, _| {},
        on_piece: |_, _| {},
        pieces: |_| Vec::new(),
        headwear: None,
        glows: |_| Vec::new(),
        palette: |theme| &theme.palette,
    };
}

/// A decoration a holiday stands among the furniture, drawn as one piece.
///
/// A decoration is identified by its name, so two are equal when their names
/// are. It is a plain value in the file of the holiday that stands it.
#[derive(Clone, Copy, Debug)]
pub struct Decor {
    pub name: &'static str,

    /// Draws the decoration for its piece, which holds where it stands.
    pub draw: fn(&mut Raster, &Piece),
}

impl PartialEq for Decor {
    fn eq(&self, other: &Decor) -> bool {
        self.name == other.name
    }
}

impl Eq for Decor {}

/// A holiday and the date it is shown on.
///
/// The date reaches every hook through the camera, so a holiday that depends
/// on it, such as the year it rings in, reads it there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Dressing {
    pub holiday: &'static Holiday,
    pub date: NaiveDate,
}

/// Every holiday, in the order they are listed.
pub const HOLIDAYS: &[&Holiday] = &[
    &christmas::HOLIDAY,
    &new_year::HOLIDAY,
    &easter::HOLIDAY,
    &halloween::HOLIDAY,
    &valentines::HOLIDAY,
];

/// The holiday that `auto` dresses the office for on `date`, if any.
pub fn on(date: NaiveDate) -> Option<Dressing> {
    on_in(HOLIDAYS, date)
}

fn on_in(holidays: &[&'static Holiday], date: NaiveDate) -> Option<Dressing> {
    let holiday = holidays.iter().copied().find(|h| (h.on)(date))?;
    Some(Dressing { holiday, date })
}

/// What a person asks for with `--holiday`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Choice {
    /// The holiday the date falls in, if any.
    #[default]
    Auto,

    /// No holiday.
    None,

    /// This holiday, whatever the date is, so it can be previewed out of season.
    Named(&'static Holiday),
}

/// The value `Choice::Auto` has on the command line, which is also the default.
pub const AUTO: &str = "auto";

/// The value `Choice::None` has on the command line.
const NONE: &str = "none";

impl Choice {
    /// The holiday to dress the office for on `date`.
    pub fn resolve(self, date: NaiveDate) -> Option<Dressing> {
        match self {
            Choice::Auto => on(date),
            Choice::None => None,
            Choice::Named(holiday) => Some(Dressing { holiday, date }),
        }
    }
}

/// A command line value parser that accepts `auto`, `none` and exactly the
/// listed names, with each holiday's `about` as its help.
pub fn value_parser() -> impl TypedValueParser<Value = Choice> {
    parser_for(HOLIDAYS)
}

fn parser_for(holidays: &'static [&'static Holiday]) -> impl TypedValueParser<Value = Choice> {
    let choices = [
        PossibleValue::new(AUTO).help("The holiday the local date falls in, if any"),
        PossibleValue::new(NONE).help("No holiday"),
    ];
    let named = holidays
        .iter()
        .map(|holiday| PossibleValue::new(holiday.name).help(holiday.about));
    PossibleValuesParser::new(choices.into_iter().chain(named)).map(|name| match name.as_str() {
        AUTO => Choice::Auto,
        NONE => Choice::None,
        _ => {
            let listed = holidays.iter().copied().find(|h| h.name == name);
            Choice::Named(listed.expect("the parser accepts only listed names"))
        }
    })
}

#[cfg(test)]
mod tests {
    use chrono::Datelike;
    use clap::Parser;
    use image::{Rgba, RgbaImage};

    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;
    use crate::scene::holiday::fixture;
    use crate::scene::layout::Furniture;
    use crate::scene::raster::Rgb;
    use crate::scene::{render, room_shell};

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    /// The first date in `years` that two of `holidays` share, with their names.
    fn shared_date(
        holidays: &[&Holiday],
        years: std::ops::RangeInclusive<i32>,
    ) -> Option<(NaiveDate, &'static str, &'static str)> {
        let first = date(*years.start(), 1, 1);
        let mut days = first.iter_days().take_while(|d| years.contains(&d.year()));
        days.find_map(|day| {
            let mut on = holidays.iter().filter(|h| (h.on)(day));
            Some((day, on.next()?.name, on.next()?.name))
        })
    }

    #[test]
    fn names_are_distinct_lower_case_words_that_are_not_choices() {
        let mut names: Vec<&str> = HOLIDAYS.iter().map(|holiday| holiday.name).collect();
        names.sort_unstable();
        names.dedup();

        assert_eq!(names.len(), HOLIDAYS.len());
        for name in names {
            let word = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_lowercase());
            assert!(name.split('-').all(word), "{name:?}");
            assert!(![AUTO, NONE].contains(&name), "{name:?}");
        }
    }

    #[test]
    fn at_most_one_holiday_falls_on_any_date() {
        assert_eq!(shared_date(HOLIDAYS, 1900..=2300), None);
    }

    #[test]
    fn two_holidays_that_share_a_date_are_found() {
        let both = [&fixture::EVERY_FIRST, &fixture::JANUARY];

        assert_eq!(
            shared_date(&both, 2026..=2026),
            Some((date(2026, 1, 1), "every-first", "january"))
        );
    }

    #[test]
    fn auto_gives_the_first_holiday_on_the_date_with_the_date() {
        let both = [&fixture::JANUARY, &fixture::EVERY_FIRST];

        assert_eq!(
            on_in(&both, date(2026, 1, 1)),
            Some(Dressing {
                holiday: &fixture::JANUARY,
                date: date(2026, 1, 1),
            })
        );
        assert_eq!(on_in(&both, date(2026, 3, 2)), None);
        assert_eq!(on(date(2026, 7, 4)), None);
    }

    #[test]
    fn a_choice_resolves_on_a_date() {
        let day = date(2026, 7, 4);
        let named = Choice::Named(&fixture::JANUARY);

        assert_eq!(
            named.resolve(day),
            Some(Dressing {
                holiday: &fixture::JANUARY,
                date: day,
            })
        );
        assert_eq!(Choice::None.resolve(day), None);
        assert_eq!(Choice::Auto.resolve(day), on(day));
        assert_eq!(Choice::default(), Choice::Auto);
    }

    #[test]
    fn the_value_parser_reads_auto_none_and_each_listed_name_and_nothing_else() {
        static LISTED: [&Holiday; 2] = [&fixture::JANUARY, &fixture::EVERY_FIRST];
        #[derive(Parser)]
        struct Args {
            #[arg(long, value_parser = parser_for(&LISTED))]
            holiday: Choice,
        }
        let parse = |name: &str| {
            Args::try_parse_from(["test", "--holiday", name])
                .ok()
                .map(|args| args.holiday)
        };

        assert_eq!(parse("auto"), Some(Choice::Auto));
        assert_eq!(parse("none"), Some(Choice::None));
        for holiday in LISTED {
            assert_eq!(parse(holiday.name), Some(Choice::Named(holiday)));
        }
        assert_eq!(parse("arbor-day"), None);
    }

    fn dressed(date: NaiveDate) -> Camera {
        let dressing = Dressing {
            holiday: &fixture::DRESSED,
            date,
        };
        Camera::new(Room::Department(Department::Dev), 2, 592, 288).dressed(Some(dressing))
    }

    /// `layout`'s shell, drawn on its own.
    fn shell(layout: &Layout) -> RgbaImage {
        let camera = &layout.camera;
        let mut image = RgbaImage::new(camera.width, camera.height);
        room_shell::draw(&mut camera.raster(&mut image), layout);
        image
    }

    fn colour((r, g, b): Rgb) -> Rgba<u8> {
        Rgba([r, g, b, 255])
    }

    #[test]
    fn a_hook_draws_on_the_floor_and_on_the_wall_of_the_shell() {
        let layout = Layout::new(dressed(date(2026, 3, 9)));
        let camera = &layout.camera;
        let image = shell(&layout);
        let at = |point| {
            let (x, y) = camera.pixel_at(point);
            *image.get_pixel(x as u32, y as u32)
        };

        let floor = (camera.floor_w / 2.0, camera.depth - 0.3, 0.0);
        let wall = (camera.floor_w / 2.0, 0.0, 0.1);
        assert_eq!(at(floor), colour(fixture::FLOOR));
        assert_eq!(at(wall), colour(fixture::wall_mark(date(2026, 3, 9))));
    }

    #[test]
    fn a_hook_reads_the_date_through_the_camera() {
        let days = [date(2026, 3, 9), date(2027, 1, 1)];
        let marks = days.map(|day| {
            let layout = Layout::new(dressed(day));
            let (x, y) = layout.camera.pixel_at((1.0, 0.0, 0.1));
            *shell(&layout).get_pixel(x as u32, y as u32)
        });

        assert_eq!(marks, [colour((3, 9, 250)), colour((1, 1, 250))]);
    }

    #[test]
    fn a_hook_draws_over_each_piece_and_adds_its_glows() {
        let layout = Layout::new(dressed(date(2026, 3, 9)));
        let camera = &layout.camera;
        let layers = render::layers(&layout, None);
        let front = layout
            .pieces
            .iter()
            .max_by(|a, b| a.foot.y1.total_cmp(&b.foot.y1))
            .expect("a piece");
        let (x, y) = camera.pixel_at(((front.foot.x0 + front.foot.x1) / 2.0, front.foot.y1, 0.05));

        assert_eq!(
            *layers.background.get_pixel(x as u32, y as u32),
            colour(fixture::PIECE)
        );
        assert!(layout.glows.contains(&fixture::GLOW));
    }

    #[test]
    fn a_decoration_is_one_more_piece_that_overlaps_no_piece_and_no_place_or_stop() {
        let dressing = Dressing {
            holiday: &fixture::DRESSED,
            date: date(2026, 3, 9),
        };
        let mut standing = 0;
        let sizes = [
            (2, (900, 600)),
            (4, (900, 600)),
            (2, (300, 200)),
            (12, (1400, 900)),
        ];
        for room in Room::ALL {
            for (tier, (w, h)) in sizes {
                let bare = Layout::new(Camera::new(room, tier, w, h));
                let dressed = Layout::new(bare.camera.dressed(Some(dressing)));
                let (old, new) = dressed.pieces.split_at(bare.pieces.len());

                assert_eq!(old, bare.pieces.as_slice());
                for decor in new {
                    standing += 1;
                    let foot = decor.foot;
                    assert_eq!(decor.furniture, Furniture::Decor(fixture::BOX));
                    for other in old {
                        let (a, b) = (foot, other.foot);
                        let apart = a.x1 <= b.x0 || b.x1 <= a.x0 || a.y1 <= b.y0 || b.y1 <= a.y0;
                        assert!(apart, "{room:?} tier {tier} overlaps {:?}", other.furniture);
                    }
                    for stop in bare.places.iter().chain(&bare.props) {
                        let inside = (foot.x0..=foot.x1).contains(&stop.x)
                            && (foot.y0..=foot.y1).contains(&stop.y);
                        assert!(!inside, "{room:?} tier {tier} covers a place");
                    }
                }
            }
        }
        assert!(standing > 0);
    }

    #[test]
    fn a_hook_chooses_the_palette_the_room_is_drawn_in() {
        let dressing = |holiday| Dressing {
            holiday,
            date: date(2026, 3, 9),
        };
        let bare = Camera::new(Room::Department(Department::Dev), 2, 592, 288);
        let outside = |camera: Camera| {
            let layout = Layout::new(camera);
            let layers = render::layers(&layout, None);
            // The bottom row lies below the front slab, where nothing is drawn.
            colour_of(layers.background.get_pixel(0, camera.height - 1))
        };

        let marked = bare.dressed(Some(dressing(&fixture::DRESSED)));
        let unchanged = bare.dressed(Some(dressing(&fixture::JANUARY)));
        assert!(std::ptr::eq(marked.palette(), &fixture::PALETTE));
        assert!(std::ptr::eq(unchanged.palette(), &bare.theme.palette));
        assert_eq!(outside(marked), fixture::PALETTE.outside);
        assert_eq!(outside(unchanged), bare.theme.palette.outside);
        assert_eq!(outside(bare), bare.theme.palette.outside);
    }

    fn colour_of(pixel: &Rgba<u8>) -> Rgb {
        (pixel.0[0], pixel.0[1], pixel.0[2])
    }

    #[test]
    fn a_dress_that_adds_nothing_leaves_the_picture_as_it_was() {
        let bare = Camera::new(Room::Department(Department::Dev), 2, 592, 288);
        let dressing = Dressing {
            holiday: &fixture::JANUARY,
            date: date(2026, 1, 1),
        };
        let layouts = [bare, bare.dressed(Some(dressing))].map(Layout::new);

        assert_eq!(layouts[0].glows, layouts[1].glows);
        assert_eq!(
            render::layers(&layouts[0], None),
            render::layers(&layouts[1], None)
        );
    }

    #[test]
    fn the_value_parser_reads_every_listed_holiday() {
        #[derive(Parser)]
        struct Args {
            #[arg(long, value_parser = value_parser())]
            holiday: Choice,
        }
        let parse = |name: &str| {
            Args::try_parse_from(["test", "--holiday", name])
                .ok()
                .map(|args| args.holiday)
        };

        for holiday in HOLIDAYS {
            assert_eq!(parse(holiday.name), Some(Choice::Named(holiday)));
        }
        assert_eq!(parse("auto"), Some(Choice::Auto));
    }
}
