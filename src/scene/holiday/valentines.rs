//! Valentine's Day, 11 to 15 February: strings of hearts along the back wall
//! and hearts stuck on the whiteboard and the pinboard.

mod heart;
mod strings;

use chrono::{Datelike, NaiveDate};

use crate::scene::holiday::{Dress, Holiday};
use crate::scene::layout::{Furniture, Piece};
use crate::scene::props::Prop;
use crate::scene::raster::{Raster, Rgb};

pub static HOLIDAY: Holiday = Holiday {
    name: "valentines",
    about: "Strings of hearts along the wall and hearts on the boards, 11 to 15 February",
    on,
    dress: Dress {
        wall: strings::wall,
        on_piece,
        ..Dress::NONE
    },
};

const STICKER: Rgb = (214, 36, 76);

/// Whether `date` is between 11 and 15 February.
fn on(date: NaiveDate) -> bool {
    date.month() == 2 && (11..=15).contains(&date.day())
}

/// Sticks a heart on `piece` when it is a board.
fn on_piece(r: &mut Raster, piece: &Piece) {
    let (x, y) = piece.at;
    match piece.furniture {
        Furniture::Prop(Prop::Whiteboard) => heart::stick(r, y + 0.22, (x + 1.62, 0.64), STICKER),
        Furniture::Prop(Prop::Pinboard) => heart::stick(r, y + 0.18, (x + 0.9, 0.66), STICKER),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Dressing;
    use crate::scene::layout::Layout;
    use crate::scene::render;
    use crate::scene::theme::THEMES;

    #[test]
    fn a_heart_shows_on_the_whiteboard_and_strings_hang_in_every_theme() {
        let dressing = Dressing {
            holiday: &HOLIDAY,
            date: NaiveDate::from_ymd_opt(2026, 2, 14).unwrap(),
        };
        let count = |camera: Camera, colour: Rgb| {
            let layers = render::layers(&Layout::new(camera), None);
            let pixels = layers.background.pixels();
            pixels
                .filter(|p| (p.0[0], p.0[1], p.0[2]) == colour)
                .count()
        };
        for theme in THEMES {
            let camera = Camera::new(Room::Department(Department::Design), 2, 900, 600)
                .themed(theme)
                .dressed(Some(dressing));
            // The sticker's own colour appears only on the board, the
            // strings' hearts use other colours.
            assert!(count(camera, STICKER) > 0, "{}", theme.name);
            assert!(count(camera, strings::HEARTS[0]) > 0, "{}", theme.name);
        }
    }

    #[test]
    fn it_runs_from_the_eleventh_to_the_fifteenth_of_february() {
        let day = |m, d| NaiveDate::from_ymd_opt(2026, m, d).unwrap();
        let days = [
            (2, 10),
            (2, 11),
            (2, 14),
            (2, 15),
            (2, 16),
            (1, 12),
            (3, 14),
        ];

        assert_eq!(
            days.map(|(m, d)| on(day(m, d))),
            [false, true, true, true, false, false, false]
        );
    }
}
