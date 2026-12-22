//! Halloween, 25 to 31 October: the room dimmed to night, jack-o'-lanterns
//! whose faces flicker on the beat, cobwebs in the top corners and a moon in
//! each window.

mod cobweb;
mod moon;
mod night;
mod pumpkin;

use chrono::{Datelike, NaiveDate};

use crate::scene::holiday::{Dress, Holiday};
use crate::scene::layout::Layout;
use crate::scene::raster::Raster;

pub static HOLIDAY: Holiday = Holiday {
    name: "halloween",
    about: "A night-time room with jack-o'-lanterns, cobwebs and a moon in each window, 25 to 31 October",
    on,
    dress: Dress {
        wall,
        pieces: pumpkin::pieces,
        glows: pumpkin::glows,
        palette: night::palette,
        ..Dress::NONE
    },
};

/// Whether `date` is between 25 and 31 October.
fn on(date: NaiveDate) -> bool {
    date.month() == 10 && (25..=31).contains(&date.day())
}

/// Draws the moon and stars, then the cobwebs.
fn wall(r: &mut Raster, layout: &Layout) {
    moon::wall(r, layout);
    cobweb::wall(r, layout);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    #[test]
    fn it_runs_from_the_twenty_fifth_to_the_thirty_first_of_october() {
        let days = [(10, 24), (10, 25), (10, 31), (11, 1), (9, 30), (12, 25)];

        assert_eq!(
            days.map(|(m, d)| on(date(m, d))),
            [false, true, true, false, false, false]
        );
    }
}
