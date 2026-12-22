//! Holidays for tests, which exercise what the list's holidays will use.

use chrono::{Datelike, NaiveDate};

use crate::scene::glow::{Glow, flame};
use crate::scene::holiday::{Dress, Holiday};
use crate::scene::layout::{Layout, Piece};
use crate::scene::raster::{Raster, Rgb};

/// Every day of January, with nothing added.
pub static JANUARY: Holiday = Holiday {
    name: "january",
    about: "The first month",
    on: |date| date.month() == 1,
    dress: Dress::NONE,
};

/// The first of every month, with nothing added.
pub static EVERY_FIRST: Holiday = Holiday {
    name: "every-first",
    about: "The first day of each month",
    on: |date| date.day() == 1,
    dress: Dress::NONE,
};

/// No date at all, with a mark from every hook.
pub static DRESSED: Holiday = Holiday {
    name: "dressed",
    about: "Marks everything it can",
    on: |_| false,
    dress: Dress {
        floor,
        wall,
        on_piece,
        glows,
    },
};

pub const FLOOR: Rgb = (250, 0, 250);
pub const PIECE: Rgb = (0, 250, 250);

/// The mark the wall hook makes on `date`, which shows the date it was given.
pub fn wall_mark(date: NaiveDate) -> Rgb {
    (date.month() as u8, date.day() as u8, 250)
}

/// The glow the glows hook adds.
pub const GLOW: Glow = Glow {
    kind: &flame::KIND,
    at: (1.0, 0.0, 1.0),
    front: 0.0,
};

fn floor(r: &mut Raster, layout: &Layout) {
    let camera = &layout.camera;
    r.flat((0.0, camera.floor_w), (0.0, camera.depth), 0.0, FLOOR);
}

fn wall(r: &mut Raster, layout: &Layout) {
    let dressing = layout.camera.holiday.expect("dressed");
    let colour = wall_mark(dressing.date);
    r.on_front(0.0, (0.0, layout.camera.floor_w), (0.0, 0.2), colour);
}

fn on_piece(r: &mut Raster, piece: &Piece) {
    let foot = piece.foot;
    r.on_front(foot.y1, (foot.x0, foot.x1), (0.0, 0.1), PIECE);
}

fn glows(_: &Layout) -> Vec<Glow> {
    vec![GLOW]
}
