//! New Year, 31 December and 1 January: bunting along the back wall and the
//! year being rung in on one opening of each room.

mod bunting;
mod digits;
mod sign;

use chrono::{Datelike, NaiveDate};

use crate::scene::holiday::{Dress, Holiday};
use crate::scene::layout::Layout;
use crate::scene::raster::Raster;

pub static HOLIDAY: Holiday = Holiday {
    name: "new-year",
    about: "Bunting and the year being rung in, 31 December and 1 January",
    on,
    dress: Dress {
        wall,
        ..Dress::NONE
    },
};

/// Whether `date` is 31 December or 1 January.
fn on(date: NaiveDate) -> bool {
    matches!((date.month(), date.day()), (12, 31) | (1, 1))
}

/// The year being rung in on `date`. In January that is the date's own year,
/// and in every other month the coming one.
fn year(date: NaiveDate) -> i32 {
    match date.month() {
        1 => date.year(),
        _ => date.year() + 1,
    }
}

/// Draws the bunting and the year's sign.
fn wall(r: &mut Raster, layout: &Layout) {
    bunting::wall(r, layout);
    if let Some(dressing) = layout.camera.holiday {
        sign::draw(r, layout, year(dressing.date) as u16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn it_runs_over_the_turn_of_the_year() {
        let days = [
            date(2026, 12, 30),
            date(2026, 12, 31),
            date(2027, 1, 1),
            date(2027, 1, 2),
            date(2027, 6, 1),
        ];

        assert_eq!(days.map(on), [false, true, true, false, false]);
    }

    #[test]
    fn the_year_rung_in_is_the_next_one_until_january() {
        let years = [
            date(2026, 12, 31),
            date(2027, 1, 1),
            date(2027, 1, 20),
            date(2027, 7, 4),
        ];

        assert_eq!(years.map(year), [2027, 2027, 2027, 2028]);
    }
}
