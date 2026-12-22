//! The holidays the office is dressed for.
//!
//! A holiday is a closed set. Each variant has a window of dates around it
//! and decorations that go over whichever theme is active. A holiday adds
//! to a room in four ways. It draws on the floor under the furniture and on
//! the wall behind it, it stands its own pieces among the furniture so they
//! sort by depth like it, and it lists glows that change with the beat.

mod calendar;
pub mod choice;
pub mod christmas;
pub mod decor;
mod spots;
mod swag;

use chrono::NaiveDate;

use crate::scene::avatar::headwear::Headwear;
use crate::scene::glow::Glow;
use crate::scene::layout::{Layout, Piece};
use crate::scene::raster::Raster;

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

    /// What every agent wears on its head.
    pub fn headwear(self) -> Option<Headwear> {
        match self {
            Holiday::Christmas => Some(Headwear::SantaHat),
            Holiday::Easter => Some(Headwear::BunnyEars),
            Holiday::NewYear(_) | Holiday::Halloween | Holiday::Valentines => None,
        }
    }

    /// Draws what lies flat on the floor, under the furniture.
    pub fn floor(self, _r: &mut Raster, _layout: &Layout) {}

    /// Draws what hangs on the back wall, behind the furniture against it.
    pub fn wall(self, r: &mut Raster, layout: &Layout) {
        match self {
            Holiday::Christmas => christmas::wall(r, layout),
            Holiday::NewYear(_) | Holiday::Easter | Holiday::Halloween | Holiday::Valentines => {}
        }
    }

    /// The pieces it stands in `layout`, clear of the furniture and places.
    pub fn pieces(self, layout: &Layout) -> Vec<Piece> {
        match self {
            Holiday::Christmas => christmas::pieces(layout),
            Holiday::NewYear(_) | Holiday::Easter | Holiday::Halloween | Holiday::Valentines => {
                Vec::new()
            }
        }
    }

    /// What it adds to `layout`'s glows.
    pub fn glows(self, layout: &Layout) -> Vec<Glow> {
        match self {
            Holiday::Christmas => christmas::glows(layout),
            Holiday::NewYear(_) | Holiday::Easter | Holiday::Halloween | Holiday::Valentines => {
                Vec::new()
            }
        }
    }
}
