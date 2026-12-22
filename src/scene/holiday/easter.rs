//! Easter, three days either side of Easter Sunday: painted eggs on the floor,
//! a basket of eggs in the Idle room and bunny ears on every agent.

mod basket;
mod ears;
mod eggs;

use chrono::{Datelike, Days, NaiveDate};

use crate::scene::holiday::{Dress, Holiday};

pub static HOLIDAY: Holiday = Holiday {
    name: "easter",
    about: "Painted eggs, a basket of eggs and bunny ears, three days either side of Easter Sunday",
    on,
    dress: Dress {
        floor: eggs::floor,
        pieces: basket::pieces,
        headwear: Some(&ears::BUNNY),
        ..Dress::NONE
    },
};

/// How many days either side of Easter Sunday the holiday reaches.
const REACH: u64 = 3;

/// Whether `date` is within `REACH` days of Easter Sunday.
fn on(date: NaiveDate) -> bool {
    let sunday = sunday(date.year());
    let reach = Days::new(REACH);
    match (
        sunday.checked_sub_days(reach),
        sunday.checked_add_days(reach),
    ) {
        (Some(first), Some(last)) => (first..=last).contains(&date),
        _ => false,
    }
}

/// Easter Sunday in `year`, by the anonymous Gregorian algorithm. It is a
/// date between 22 March and 25 April.
fn sunday(year: i32) -> NaiveDate {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let (d, e) = (b / 4, b % 4);
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32).expect("a date in March or April")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn easter_sunday_matches_the_known_dates() {
        let known = [
            (1961, date(1961, 4, 2)),
            (2000, date(2000, 4, 23)),
            (2019, date(2019, 4, 21)),
            (2024, date(2024, 3, 31)),
            (2025, date(2025, 4, 20)),
            (2026, date(2026, 4, 5)),
            (2027, date(2027, 3, 28)),
            (2038, date(2038, 4, 25)),
            (2285, date(2285, 3, 22)),
        ];

        assert_eq!(known.map(|(year, _)| sunday(year)), known.map(|(_, d)| d));
    }

    #[test]
    fn it_reaches_three_days_either_side_of_the_sunday() {
        let days = [
            date(2026, 4, 1),
            date(2026, 4, 2),
            date(2026, 4, 5),
            date(2026, 4, 8),
            date(2026, 4, 9),
            date(2027, 3, 25),
            date(2027, 3, 24),
            date(2026, 3, 28),
        ];

        assert_eq!(
            days.map(on),
            [false, true, true, true, false, true, false, false]
        );
    }
}
