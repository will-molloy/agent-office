//! Holidays for tests, which exercise what the list's holidays will use.

use chrono::{Datelike, NaiveDate};

use crate::scene::avatar::headwear::Headwear;
use crate::scene::glow::{Glow, flame};
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::holiday::{Decor, Dress, Holiday};
use crate::scene::layout::{Facing, Furniture, Layout, Piece, Tiles};
use crate::scene::palette::Palette;
use crate::scene::raster::{P3, Raster, Rgb};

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
        pieces,
        headwear: Some(&HAT),
        glows,
        palette: |_| &PALETTE,
    },
};

/// The palette `DRESSED` draws every room in, which only its outside colour
/// changes.
pub static PALETTE: Palette = Palette {
    outside: (250, 0, 120),
    ..Palette::STANDARD
};

pub const FLOOR: Rgb = (250, 0, 250);
pub const PIECE: Rgb = (0, 250, 250);
pub const BOX_TOP: Rgb = (250, 250, 0);

/// The colour of the hat on every head.
pub const HAT_COLOUR: Rgb = (250, 120, 0);

/// The hat the headwear hook gives every agent, a block on the crown.
pub static HAT: Headwear = Headwear {
    name: "hat",
    draw: draw_hat,
};

/// The decoration the pieces hook stands, a box against the back wall.
pub static BOX: Decor = Decor {
    name: "box",
    draw: draw_box,
};

/// How wide and deep the box is, and how tall, in tiles.
pub const BOX_SIZE: (f32, f32) = (0.8, 0.5);
pub const BOX_HEIGHT: f32 = 0.3;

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

fn pieces(layout: &Layout) -> Vec<Piece> {
    let foot = along_back(layout, BOX_SIZE, BOX_HEIGHT, End::Left, 4.0);
    let at = |foot: Tiles| ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
    let piece = |foot| Piece::new(Furniture::Decor(BOX), at(foot), foot);
    foot.map(piece).into_iter().collect()
}

fn draw_box(r: &mut Raster, piece: &Piece) {
    let foot = piece.foot;
    let (xs, ys) = ((foot.x0, foot.x1), (foot.y0, foot.y1));
    r.cuboid(xs, ys, (0.0, BOX_HEIGHT), BOX_TOP);
}

fn draw_hat(r: &mut Raster, _: Facing, (x, y, crown): P3) {
    let (xs, ys) = ((x - 0.1, x + 0.1), (y - 0.1, y + 0.1));
    r.cuboid(xs, ys, (crown, crown + 0.1), HAT_COLOUR);
}

fn glows(_: &Layout) -> Vec<Glow> {
    vec![GLOW]
}
