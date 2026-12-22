//! The holidays the office is dressed for.
//!
//! A holiday is a closed set. Each variant has a window of dates around it
//! and decorations that go over whichever theme is active. A holiday adds
//! to a room in four ways. It draws on the floor under the furniture and on
//! the wall behind it, it stands its own pieces among the furniture so they
//! sort by depth like it, and it lists glows that change with the beat.

mod bunting;
mod calendar;
pub mod choice;
pub mod christmas;
pub mod decor;
mod easter;
mod halloween;
mod new_year;
mod spots;
mod swag;
mod valentines;

use chrono::NaiveDate;

use crate::scene::avatar::headwear::Headwear;
use crate::scene::glow::Glow;
use crate::scene::layout::{Layout, Piece};
use crate::scene::palette::Palette;
use crate::scene::raster::Raster;
use crate::scene::theme::Theme;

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
    pub fn floor(self, r: &mut Raster, layout: &Layout) {
        match self {
            Holiday::Easter => easter::floor(r, layout),
            Holiday::Christmas | Holiday::NewYear(_) | Holiday::Halloween | Holiday::Valentines => {
            }
        }
    }

    /// Draws what hangs on the back wall, behind the furniture against it.
    pub fn wall(self, r: &mut Raster, layout: &Layout) {
        match self {
            Holiday::Christmas => christmas::wall(r, layout),
            Holiday::Halloween => halloween::wall(r, layout),
            Holiday::NewYear(year) => new_year::wall(r, layout, year),
            Holiday::Valentines => valentines::wall(r, layout),
            Holiday::Easter => {}
        }
    }

    /// Draws what it adds to `piece`, after the piece itself.
    pub fn on_piece(self, r: &mut Raster, piece: &Piece) {
        match self {
            Holiday::Valentines => valentines::on_piece(r, piece),
            Holiday::Christmas | Holiday::NewYear(_) | Holiday::Easter | Holiday::Halloween => {}
        }
    }

    /// The pieces it stands in `layout`, clear of the furniture and places.
    pub fn pieces(self, layout: &Layout) -> Vec<Piece> {
        match self {
            Holiday::Christmas => christmas::pieces(layout),
            Holiday::Easter => easter::pieces(layout),
            Holiday::Halloween => halloween::pieces(layout),
            Holiday::NewYear(_) | Holiday::Valentines => Vec::new(),
        }
    }

    /// The colours `theme` is drawn in on this holiday.
    pub fn palette(self, theme: Theme) -> &'static Palette {
        match self {
            Holiday::Halloween => halloween::palette(theme),
            Holiday::Christmas | Holiday::NewYear(_) | Holiday::Easter | Holiday::Valentines => {
                theme.palette()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;
    use crate::scene::layout::Furniture;

    const ALL: [Holiday; 5] = [
        Holiday::Christmas,
        Holiday::NewYear(2027),
        Holiday::Easter,
        Holiday::Halloween,
        Holiday::Valentines,
    ];

    #[test]
    fn decorations_stand_clear_of_the_furniture_and_every_place() {
        for holiday in ALL {
            for room in Room::ALL {
                for tier in [2, 4, 12, 40] {
                    for (w, h) in [(640, 400), (360, 480), (960, 600)] {
                        let camera = Camera::new(room, tier, w, h).dressed(Some(holiday));
                        let layout = Layout::new(camera);
                        let (decor, others): (Vec<&Piece>, Vec<&Piece>) = layout
                            .pieces
                            .iter()
                            .partition(|p| matches!(p.furniture, Furniture::Decor(_)));
                        let which = format!("{holiday:?} {room:?} tier {tier} at {w}x{h}");
                        for piece in &decor {
                            let foot = piece.foot;
                            for other in others.iter().chain(&decor).filter(|o| *o != piece) {
                                let f = other.foot;
                                let apart = foot.x1 <= f.x0
                                    || f.x1 <= foot.x0
                                    || foot.y1 <= f.y0
                                    || f.y1 <= foot.y0;
                                assert!(
                                    apart,
                                    "{which}: {:?} meets {:?}",
                                    piece.furniture, other.furniture
                                );
                            }
                            for place in layout.places.iter().chain(&layout.props) {
                                let inside = (foot.x0..=foot.x1).contains(&place.x)
                                    && (foot.y0..=foot.y1).contains(&place.y);
                                assert!(!inside, "{which}: a place is under {:?}", piece.furniture);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_idle_room_stands_its_decoration_when_there_is_room() {
        let idle = |holiday| {
            let layout = Layout::new(Camera::new(Room::Idle, 4, 640, 400).dressed(Some(holiday)));
            let decor = layout.pieces.iter().map(|p| p.furniture);
            decor
                .filter(|f| matches!(f, Furniture::Decor(_)))
                .collect::<Vec<_>>()
        };

        assert_eq!(
            idle(Holiday::Christmas),
            [Furniture::Decor(decor::Decor::Tree)]
        );
        assert_eq!(
            idle(Holiday::Easter),
            [Furniture::Decor(decor::Decor::Basket)]
        );
    }
}
