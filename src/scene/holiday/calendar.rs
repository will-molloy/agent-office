//! The dates of each holiday's window.

use chrono::{Datelike, Days, NaiveDate};

use crate::scene::holiday::Holiday;

/// How many days either side of Easter Sunday its window reaches.
const EASTER_REACH: u64 = 3;

/// Easter Sunday in `year`, by the anonymous Gregorian algorithm.
pub fn easter(year: i32) -> NaiveDate {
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

/// The holiday whose window holds `date`.
pub fn on(date: NaiveDate) -> Option<Holiday> {
    let (month, day) = (date.month(), date.day());
    match (month, day) {
        (2, 11..=15) => Some(Holiday::Valentines),
        (10, 25..=31) => Some(Holiday::Halloween),
        (12, 18..=30) => Some(Holiday::Christmas),
        (12, 31) => Some(Holiday::NewYear(new_year(date))),
        (1, 1) => Some(Holiday::NewYear(new_year(date))),
        _ => {
            let easter = easter(date.year());
            let reach = Days::new(EASTER_REACH);
            let near = easter.checked_sub_days(reach)? <= date
                && date <= easter.checked_add_days(reach)?;
            near.then_some(Holiday::Easter)
        }
    }
}

/// The year a New Year holiday shown on `date` rings in, which is the next year except in January.
pub fn new_year(date: NaiveDate) -> u16 {
    let year = if date.month() == 1 {
        date.year()
    } else {
        date.year() + 1
    };
    year as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn easter_sunday_matches_the_known_dates() {
        assert_eq!(easter(2019), date(2019, 4, 21));
        assert_eq!(easter(2024), date(2024, 3, 31));
        assert_eq!(easter(2025), date(2025, 4, 20));
        assert_eq!(easter(2026), date(2026, 4, 5));
        assert_eq!(easter(2027), date(2027, 3, 28));
        assert_eq!(easter(2038), date(2038, 4, 25));
        assert_eq!(easter(2285), date(2285, 3, 22));
    }

    #[test]
    fn christmas_runs_from_the_eighteenth_to_the_thirtieth_of_december() {
        assert_eq!(on(date(2026, 12, 17)), None);
        assert_eq!(on(date(2026, 12, 18)), Some(Holiday::Christmas));
        assert_eq!(on(date(2026, 12, 30)), Some(Holiday::Christmas));
    }

    #[test]
    fn new_year_takes_the_last_and_first_day_and_rings_in_the_next_year() {
        assert_eq!(on(date(2026, 12, 31)), Some(Holiday::NewYear(2027)));
        assert_eq!(on(date(2027, 1, 1)), Some(Holiday::NewYear(2027)));
        assert_eq!(on(date(2027, 1, 2)), None);
    }

    #[test]
    fn easter_reaches_three_days_either_side_of_its_sunday() {
        assert_eq!(on(date(2026, 4, 1)), None);
        assert_eq!(on(date(2026, 4, 2)), Some(Holiday::Easter));
        assert_eq!(on(date(2026, 4, 8)), Some(Holiday::Easter));
        assert_eq!(on(date(2026, 4, 9)), None);
        assert_eq!(on(date(2027, 3, 25)), Some(Holiday::Easter));
    }

    #[test]
    fn halloween_and_valentines_have_their_windows() {
        assert_eq!(on(date(2026, 10, 24)), None);
        assert_eq!(on(date(2026, 10, 25)), Some(Holiday::Halloween));
        assert_eq!(on(date(2026, 10, 31)), Some(Holiday::Halloween));
        assert_eq!(on(date(2026, 11, 1)), None);
        assert_eq!(on(date(2026, 2, 10)), None);
        assert_eq!(on(date(2026, 2, 11)), Some(Holiday::Valentines));
        assert_eq!(on(date(2026, 2, 15)), Some(Holiday::Valentines));
        assert_eq!(on(date(2026, 2, 16)), None);
    }

    #[test]
    fn an_ordinary_day_has_no_holiday() {
        assert_eq!(on(date(2026, 7, 4)), None);
    }
}
