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
use crate::scene::layout::Tiles;
use crate::scene::raster::{Raster, Rgb};
/// How tall a prop along a wall stands, in tiles, up into the windows' band.
pub const SHARED_Z: f32 = 1.6;

/// A prop that stands against the back wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
