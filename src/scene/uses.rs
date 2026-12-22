//! What agents do at each fixture: where along a wall prop they stand, the
//! actions they play there, and how those actions play over time. Each
//! fixture's uses live with it.
//!
//! An agent at a place does one of its fixture's actions: a solo action
//! alone, or a paired action in step with the agent at the fixture's other
//! place. At most fixtures an agent holds still and plays an action as a
//! short gesture now and then.

use crate::scene::desk::work;
use crate::scene::gesture::Gesture;
use crate::scene::layout::{Drink, Fixture, Game};
use crate::scene::props::{
    Prop, arcade, big_screen, bookshelf, cabinets, couch_set, dartboard, drinks, fish_tank,
    jukebox, lab_bench, pool, rack, table_tennis, test_rack, vending, whiteboard,
};

/// One agent's part in an action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Move {
    pub gesture: Gesture,

    /// How far it stands along the fixture from its place, in tiles:
    /// rightwards at a back-wall prop, and towards the viewer at a side-wall one.
    pub across: f32,

    /// How far it stands out from its place, away from the fixture, in tiles.
    pub back: f32,

    /// How many frames into the shared loop it starts, in a paired action.
    pub phase: u8,
}

/// One thing agents do at a fixture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Solo(Move),

    /// Played in step by the agents at both of the fixture's places. Either
    /// agent may make either move.
    Paired(Move, Move),
}

/// How a fixture's actions play over time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Play {
    /// Its users play their action without a break.
    Always,

    /// Its users rest, holding still or looping `rest`, and play their
    /// actions as short gestures now and then. On arrival they play `first`,
    /// or the action they stand for when it is `None`.
    Sometimes {
        rest: Option<Gesture>,
        first: Option<Gesture>,
    },
}

/// A fixture's actions, and where along it the users of a wall prop stand.
#[derive(Debug)]
pub struct Uses {
    /// How far along a wall prop from its left or back end each place is,
    /// in tiles. Empty for a fixture whose places are its seats or ends.
    pub stops: &'static [f32],
    pub actions: &'static [Action],

    /// Two agents at its places play a paired action on one chance in this
    /// many, and their own solo actions on the others.
    pub pair_every: u64,
    pub play: Play,
}

/// A move `back` out from its place and `across` along its fixture.
pub const fn act(gesture: Gesture, across: f32, back: f32) -> Move {
    Move {
        gesture,
        across,
        back,
        phase: 0,
    }
}

/// A move played where its place is.
pub const fn here(gesture: Gesture) -> Move {
    act(gesture, 0.0, 0.0)
}

/// A move `phase` frames into its paired action's loop.
pub const fn after(phase: u8, m: Move) -> Move {
    Move { phase, ..m }
}

/// Rests holding still, and plays the action it stands for on arrival.
pub const STILL: Play = Play::Sometimes {
    rest: None,
    first: None,
};

/// A wall prop's solo actions, played as gestures between holding still.
pub const fn prop(stops: &'static [f32], actions: &'static [Action]) -> Uses {
    Uses {
        stops,
        actions,
        pair_every: 1,
        play: STILL,
    }
}

/// How far the user of a break prop stands from it, in tiles.
pub const REACH_BACK: f32 = 0.25;

/// How far an agent watching a whiteboard or big screen stands from it, in tiles.
pub const ONLOOKER_BACK: f32 = 1.0;

/// A prop nobody uses, which has no places.
const UNUSED: Uses = prop(&[], &[]);

/// `fixture`'s uses.
pub fn uses(fixture: Fixture) -> &'static Uses {
    match fixture {
        Fixture::DeskPair => &work::USES,
        Fixture::Drinks(Drink::Water) => &drinks::COOLER,
        Fixture::Drinks(Drink::Coffee) => &drinks::COFFEE,
        Fixture::Game(Game::TableTennis) => &table_tennis::USES,
        Fixture::Game(Game::Pool) => &pool::USES,
        Fixture::CouchSet => &couch_set::USES,
        Fixture::Prop(prop) => match prop {
            Prop::LabBench => &lab_bench::USES,
            Prop::Whiteboard => &whiteboard::USES,
            Prop::BigScreen => &big_screen::USES,
            Prop::Rack => &rack::USES,
            Prop::TestRack => &test_rack::USES,
            Prop::Cabinets => &cabinets::USES,
            Prop::Arcade => &arcade::USES,
            Prop::Dartboard => &dartboard::USES,
            Prop::Vending => &vending::USES,
            Prop::FishTank => &fish_tank::USES,
            Prop::Jukebox => &jukebox::USES,
            Prop::Bookshelf => &bookshelf::USES,
            Prop::Plant
            | Prop::Pinboard
            | Prop::Easel
            | Prop::Printer
            | Prop::BugBoard
            | Prop::Screens
            | Prop::ReadingTable => &UNUSED,
        },
    }
}
