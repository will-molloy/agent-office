//! What the person asks for with `--holiday`.

use chrono::NaiveDate;

use crate::scene::holiday::Holiday;
use crate::scene::holiday::calendar::new_year;

/// Which holiday to dress the office for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum Choice {
    /// The holiday the local date falls in, if any.
    #[default]
    Auto,

    /// No holiday.
    None,
    Christmas,
    NewYear,
    Easter,
    Halloween,
    Valentines,
}

impl Choice {
    /// The holiday to dress for on `date`. A named holiday shows whatever the
    /// date is, so it can be previewed out of season.
    pub fn resolve(self, date: NaiveDate) -> Option<Holiday> {
        match self {
            Choice::Auto => Holiday::on(date),
            Choice::None => None,
            Choice::Christmas => Some(Holiday::Christmas),
            Choice::NewYear => Some(Holiday::NewYear(new_year(date))),
            Choice::Easter => Some(Holiday::Easter),
            Choice::Halloween => Some(Holiday::Halloween),
            Choice::Valentines => Some(Holiday::Valentines),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_named_holiday_shows_on_any_date_and_new_year_rings_in_the_next_year() {
        let date = NaiveDate::from_ymd_opt(2026, 7, 4).unwrap();

        assert_eq!(Choice::Easter.resolve(date), Some(Holiday::Easter));
        assert_eq!(Choice::NewYear.resolve(date), Some(Holiday::NewYear(2027)));
        assert_eq!(Choice::None.resolve(date), None);
        assert_eq!(Choice::Auto.resolve(date), None);
    }
}
