//! A prop is one plain value, defined in a module of its own, and the
//! drawing each piece of furniture draws with.
//!
//! A theme lists the props each room stands along its walls. A side-on prop
//! shows its near end and whatever stands out of its face, which a box seen
//! from the front never shows, so it has its own drawing.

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

use std::hash::{Hash, Hasher};

use crate::domain::room::{Department, Room};
use crate::scene::chair::chair;
use crate::scene::desk::desk;
use crate::scene::layout::{Furniture, Piece, Tiles};
use crate::scene::raster::{Raster, Rgb};
use crate::scene::uses::Uses;

/// How tall a prop along a wall stands, in tiles, up into the windows' band.
pub const SHARED_Z: f32 = 1.6;

/// A side wall of the floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Where a prop's front drawing is anchored on its footprint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    /// The back-left corner.
    Corner,

    /// The middle of the footprint.
    Centre,

    /// The middle of its width, this many tiles out from the wall, where an
    /// easel's mast stands.
    Stem(f32),
}

/// A prop's drawing standing side on against a side wall, facing into the room.
#[derive(Clone, Copy, Debug)]
pub struct SideView {
    /// Its length along the wall and depth out from it, in tiles.
    pub size: (f32, f32),
    pub draw: fn(&mut Raster, Against),
}

/// A prop that stands against a wall, and what agents do at it.
///
/// A prop is identified by its name, so two props are equal when their names
/// are, and a theme must not give two different props one name.
pub struct Prop {
    pub name: &'static str,

    /// Its width along the back wall and depth out from it, in tiles.
    pub size: (f32, f32),
    pub origin: Origin,

    /// Draws it standing against the back wall, at the point its `origin` names.
    pub front: fn(&mut Raster, (f32, f32)),

    /// How it stands against a side wall, for a prop that can.
    pub side: Option<SideView>,

    /// What agents do at it, and where along it they stand.
    pub uses: Uses,
}

impl Prop {
    /// The point its front drawing is anchored at when it stands on `foot`.
    pub fn at(&self, foot: Tiles) -> (f32, f32) {
        match self.origin {
            Origin::Corner => (foot.x0, foot.y0),
            Origin::Centre => ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0),
            Origin::Stem(out) => (foot.x0 + self.size.0 / 2.0, foot.y0 + out),
        }
    }
}

impl PartialEq for Prop {
    fn eq(&self, other: &Prop) -> bool {
        self.name == other.name
    }
}

impl Eq for Prop {}

impl Hash for Prop {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl std::fmt::Debug for Prop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Prop({})", self.name)
    }
}

/// A prop that can stand side on, which makes a list of side-wall props
/// hold only props that have a side drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sided(&'static Prop);

impl Sided {
    /// `prop`, which must have a side drawing. A list that breaks this does not compile.
    pub const fn new(prop: &'static Prop) -> Sided {
        assert!(prop.side.is_some(), "a side-wall prop needs a side drawing");
        Sided(prop)
    }

    pub fn prop(self) -> &'static Prop {
        self.0
    }

    /// Its side drawing.
    pub fn view(self) -> SideView {
        self.0.side.expect("checked on construction")
    }
}

/// The props one room stands along its walls.
#[derive(Debug)]
pub struct Walls {
    /// The back wall's props, in the order its columns take them.
    pub back: &'static [&'static Prop],

    /// The side walls' props, in the order its rows take them.
    pub sides: &'static [Sided],
}

/// How a theme draws the Idle room's drinks machines and couch sets. Each
/// stands in the same place and has the same size and uses in every theme.
#[derive(Debug)]
pub struct Furnishings {
    /// The water cooler, from its back-left corner.
    pub cooler: fn(&mut Raster, (f32, f32)),

    /// The coffee machine, from its back-left corner.
    pub coffee: fn(&mut Raster, (f32, f32)),

    /// A two-seat couch on one side of its set, from its back-left corner.
    pub couch: fn(&mut Raster, (f32, f32), Side),

    /// The couch arm nearest the viewer, from its back-left corner.
    pub arm: fn(&mut Raster, (f32, f32)),

    /// The coffee table between the couches, from its back-left corner.
    pub coffee_table: fn(&mut Raster, (f32, f32)),
}

/// The props of every room.
#[derive(Debug)]
pub struct Rooms {
    pub research: Walls,
    pub design: Walls,
    pub dev: Walls,
    pub test: Walls,
    pub review: Walls,
    pub idle: Walls,
}

impl Rooms {
    pub fn of(&self, room: Room) -> &Walls {
        match room {
            Room::Department(Department::Research) => &self.research,
            Room::Department(Department::Design) => &self.design,
            Room::Department(Department::Dev) => &self.dev,
            Room::Department(Department::Test) => &self.test,
            Room::Department(Department::Review) => &self.review,
            Room::Idle => &self.idle,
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
        Furniture::Prop(prop) => (prop.front)(r, at),
        Furniture::Side(prop, side) => (prop.view().draw)(r, Against { side, foot }),
        Furniture::Cooler => (r.theme.furnishings.cooler)(r, at),
        Furniture::Coffee => (r.theme.furnishings.coffee)(r, at),
        Furniture::Table(game) => game.draw_table(r, foot),
        Furniture::Couch(side) => (r.theme.furnishings.couch)(r, at, side),
        Furniture::CouchArm => (r.theme.furnishings.arm)(r, at),
        Furniture::CoffeeTable => (r.theme.furnishings.coffee_table)(r, at),
    }
}
