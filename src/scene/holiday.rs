//! The holidays the office is dressed for.
//!
//! A holiday is a closed set. Each variant has a window of dates around it
//! and decorations that go over whichever theme is active.

mod calendar;
pub mod choice;

use chrono::NaiveDate;

/// A holiday the office is dressed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Holiday {
    /// From 18 December to 30 December.
    Christmas,

    /// New Year's Eve and New Year's Day, ringing in the year it holds.
    NewYear(u16),

    /// Three days either side of Easter Sunday.
    Easter,

    /// From 25 October to 31 October.
    Halloween,

    /// From 11 February to 15 February.
    Valentines,
}

impl Holiday {
    /// The holiday `date` falls in, if any. The windows never overlap, so
    /// at most one holiday fits.
    pub fn on(date: NaiveDate) -> Option<Holiday> {
        calendar::on(date)
    }
}
