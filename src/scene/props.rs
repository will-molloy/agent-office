//! Every kind of furniture, how big the wall props are, and the drawing each
//! piece draws with. Each prop draws in a module of its own.
//!
//! A side-on prop shows its near end and whatever stands out of its face,
//! which a box seen from the front never shows, so it has its own drawing.

pub mod arcade;
pub mod big_screen;
pub mod bookshelf;
pub mod bug_board;
pub mod cabinets;
pub mod couch_set;
pub mod dartboard;
pub mod drinks;
pub mod easel;
pub mod fish_tank;
pub mod jukebox;
pub mod lab_bench;
pub mod pinboard;
pub mod plant;
pub mod pool;
pub mod printer;
pub mod rack;
pub mod reading_table;
pub mod screens;
pub mod table_tennis;
pub mod test_rack;
pub mod vending;
pub mod whiteboard;

use crate::domain::room::Room;
use crate::scene::chair::chair;
use crate::scene::desk::desk;
use crate::scene::holiday;
use crate::scene::layout::{Furniture, Game, Piece, Tiles};
use crate::scene::raster::{Raster, Rgb};

/// How tall a prop along a wall stands, in tiles, up into the windows' band.
pub const SHARED_Z: f32 = 1.6;

/// A prop that stands against the back wall, and what agents use at a prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Prop {
    LabBench,
    Bookshelf,
    Plant,
    Whiteboard,
    Pinboard,
    Easel,
    BigScreen,
    Rack,
    Printer,
    TestRack,
    BugBoard,
    Screens,
    ReadingTable,
    Cabinets,
    Arcade,
    FishTank,
    Dartboard,
    Vending,
    Jukebox,
}

/// A prop that stands side on against a side wall, facing into the room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SideProp {
    LabBench,
    Rack,
    Printer,
    TestRack,
    Cabinets,
    ReadingTable,
    Plant,
    Arcade,
    FishTank,
    Vending,
    Jukebox,
}

/// A side wall of the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Prop {
    /// Its width along the wall and depth out from it, in tiles.
    pub fn size(self) -> (f32, f32) {
        match self {
            Prop::LabBench => (1.8, 0.6),
            Prop::Bookshelf => (1.6, 0.4),
            Prop::Plant => (1.1, 0.5),
            Prop::Whiteboard => (2.0, 0.25),
            Prop::Pinboard | Prop::BugBoard => (1.4, 0.2),
            Prop::Easel => (0.75, 0.3),
            Prop::BigScreen | Prop::Screens => (1.8, 0.3),
            Prop::Rack | Prop::Arcade => (0.8, 0.7),
            Prop::Printer => (0.7, 0.5),
            Prop::TestRack => (1.2, 0.5),
            Prop::ReadingTable => (1.7, 0.8),
            Prop::Cabinets => (1.3, 0.55),
            Prop::FishTank => (1.4, 0.5),
            Prop::Dartboard => (0.9, 0.15),
            Prop::Vending => (0.9, 0.6),
            Prop::Jukebox => (0.9, 0.55),
        }
    }
}

impl SideProp {
    /// The prop it is side on, which agents use the same way.
    pub fn prop(self) -> Prop {
        match self {
            SideProp::LabBench => Prop::LabBench,
            SideProp::Rack => Prop::Rack,
            SideProp::Printer => Prop::Printer,
            SideProp::TestRack => Prop::TestRack,
            SideProp::Cabinets => Prop::Cabinets,
            SideProp::ReadingTable => Prop::ReadingTable,
            SideProp::Plant => Prop::Plant,
            SideProp::Arcade => Prop::Arcade,
            SideProp::FishTank => Prop::FishTank,
            SideProp::Vending => Prop::Vending,
            SideProp::Jukebox => Prop::Jukebox,
        }
    }

    /// Its length along the wall and depth out from it, in tiles.
    pub fn size(self) -> (f32, f32) {
        match self {
            SideProp::LabBench => (1.8, 0.6),
            SideProp::Rack | SideProp::Arcade => (0.8, 0.7),
            SideProp::Printer => (0.7, 0.5),
            SideProp::TestRack => (1.2, 0.5),
            SideProp::Cabinets => (1.3, 0.55),
            SideProp::ReadingTable => (1.7, 0.8),
            SideProp::Plant => (0.7, 0.9),
            SideProp::FishTank => (1.4, 0.5),
            SideProp::Vending => (0.9, 0.6),
            SideProp::Jukebox => (0.9, 0.55),
        }
    }
}

/// A side-on prop's floor and wall, which turn distances out from the wall
/// into spans across the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Against {
    pub side: Side,
    pub foot: Tiles,
}

impl Against {
    /// The span across the floor from `u0` to `u1` tiles out from the wall.
    pub fn out(self, u0: f32, u1: f32) -> (f32, f32) {
        match self.side {
            Side::Left => (self.foot.x0 + u0, self.foot.x0 + u1),
            Side::Right => (self.foot.x1 - u1, self.foot.x1 - u0),
        }
    }

    /// A box `us` out from the wall, `ys` along it and `zs` up.
    pub fn block(self, r: &mut Raster, us: (f32, f32), ys: (f32, f32), zs: (f32, f32), c: Rgb) {
        r.cuboid(self.out(us.0, us.1), ys, zs, c);
    }
}

/// Draws `piece` in `room`. A prop draws from its back-left corner, the
/// middle of a plant, or the foot of an easel's mast.
pub fn draw(r: &mut Raster, room: Room, piece: &Piece) {
    let at = piece.at;
    let foot = piece.foot;
    match piece.furniture {
        Furniture::Desk(facing) => desk(r, room, at, facing),
        Furniture::Chair(facing) => chair(r, at, facing),
        Furniture::Prop(prop) => match prop {
            Prop::LabBench => lab_bench::front(r, at),
            Prop::Bookshelf => bookshelf::front(r, at),
            Prop::ReadingTable => reading_table::front(r, at),
            Prop::Cabinets => cabinets::front(r, at),
            Prop::Whiteboard => whiteboard::front(r, at),
            Prop::Pinboard => pinboard::front(r, at),
            Prop::Easel => easel::front(r, at),
            Prop::BugBoard => bug_board::front(r, at),
            Prop::BigScreen => big_screen::front(r, at),
            Prop::Screens => screens::front(r, at),
            Prop::Dartboard => dartboard::front(r, at),
            Prop::Rack => rack::front(r, at),
            Prop::Printer => printer::front(r, at),
            Prop::TestRack => test_rack::front(r, at),
            Prop::Plant => plant::draw(r, at),
            Prop::Arcade => arcade::front(r, at),
            Prop::FishTank => fish_tank::front(r, at),
            Prop::Jukebox => jukebox::front(r, at),
            Prop::Vending => vending::front(r, at),
        },
        Furniture::Side(prop, side) => {
            let w = Against { side, foot };
            match prop {
                SideProp::LabBench => lab_bench::side(r, w),
                SideProp::Cabinets => cabinets::side(r, w),
                SideProp::ReadingTable => reading_table::side(r, w),
                SideProp::Rack => rack::side(r, w),
                SideProp::Printer => printer::side(r, w),
                SideProp::TestRack => test_rack::side(r, w),
                SideProp::Plant => {
                    let centre = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
                    plant::draw(r, centre);
                }
                SideProp::Arcade => arcade::side(r, w),
                SideProp::FishTank => fish_tank::side(r, w),
                SideProp::Jukebox => jukebox::side(r, w),
                SideProp::Vending => vending::side(r, w),
            }
        }
        Furniture::Cooler => drinks::cooler(r, at),
        Furniture::Coffee => drinks::coffee(r, at),
        Furniture::Table(Game::TableTennis) => table_tennis::table(r, foot),
        Furniture::Table(Game::Pool) => pool::table(r, foot),
        Furniture::Couch(side) => couch_set::couch(r, at, side),
        Furniture::CouchArm => couch_set::arm(r, at),
        Furniture::CoffeeTable => couch_set::coffee_table(r, at),
        Furniture::Decor(decor) => holiday::decor::draw(r, decor, piece),
    }
}
