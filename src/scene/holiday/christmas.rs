//! Christmas, 18 to 30 December: a garland of fairy lights along the back
//! wall, a tree with presents in the Idle room, snow falling past the
//! windows and a Santa hat on every agent.

mod garland;
mod hat;
mod snow;
mod tree;

use chrono::{Datelike, NaiveDate};

use crate::scene::glow::Glow;
use crate::scene::holiday::{Dress, Holiday};
use crate::scene::layout::Layout;

pub static HOLIDAY: Holiday = Holiday {
    name: "christmas",
    about: "A garland of fairy lights, a tree, snow past the windows and Santa hats, 18 to 30 December",
    on,
    dress: Dress {
        wall: garland::wall,
        pieces: tree::pieces,
        headwear: Some(&hat::SANTA),
        glows,
        ..Dress::NONE
    },
};

/// Whether `date` is between 18 and 30 December.
fn on(date: NaiveDate) -> bool {
    date.month() == 12 && (18..=30).contains(&date.day())
}

/// The garland's bulbs, the tree's lights and the snow at each window.
fn glows(layout: &Layout) -> Vec<Glow> {
    let mut glows = garland::glows(layout);
    glows.extend(tree::glows(layout));
    glows.extend(snow::glows(layout));
    glows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    #[test]
    fn it_runs_from_the_eighteenth_to_the_thirtieth_of_december() {
        let days = [
            (12, 17),
            (12, 18),
            (12, 25),
            (12, 30),
            (12, 31),
            (1, 1),
            (11, 25),
        ];

        assert_eq!(
            days.map(|(m, d)| on(date(m, d))),
            [false, true, true, true, false, false, false]
        );
    }
}
