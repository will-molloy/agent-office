//! The short loops of four frames agents play at their places: how each
//! holds the body, and what it holds or uses. Each fixture's own gestures
//! live with it, and a few, like sipping a drink, are played at several.

pub mod actor;
pub mod shape;

use crate::scene::acts::Act;
use crate::scene::camera::SUB;
use crate::scene::desk::work;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::{Drink, Facing};
use crate::scene::props::{
    arcade, big_screen, bookshelf, cabinets, couch_set, dartboard, drinks, fish_tank, jukebox,
    lab_bench, pool, rack, table_tennis, test_rack, vending, whiteboard,
};
use crate::scene::raster::Raster;

/// A short loop of four frames an agent plays while it does an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Sipping its drink, at a drinks machine, a desk or a couch.
    Sip,

    /// Watching a board, screen or tank, turning its head now and then.
    Watch,

    /// Talking with the agent opposite, at a desk or a couch.
    Chat,
    Desk(work::Gesture),
    Drinks(drinks::Gesture),
    LabBench(lab_bench::Gesture),
    Whiteboard(whiteboard::Gesture),
    BigScreen(big_screen::Gesture),
    Rack(rack::Gesture),
    TestRack(test_rack::Gesture),
    Cabinets(cabinets::Gesture),
    CouchSet(couch_set::Gesture),
    TableTennis(table_tennis::Gesture),
    Pool(pool::Gesture),
    Arcade(arcade::Gesture),
    Dartboard(dartboard::Gesture),
    Vending(vending::Gesture),
    FishTank(fish_tank::Gesture),
    Jukebox(jukebox::Gesture),
    Bookshelf(bookshelf::Gesture),
}

/// How `act` holds the body on `frame`. `sitting` says whether the agent sits.
pub fn shape(act: Act, facing: Facing, frame: u8, sitting: bool) -> Shape {
    let m = Moment {
        f: usize::from(frame % 4),
        facing,
        neck: if sitting { 1.05 } else { 0.96 },
        back: f32::from(act.back) / SUB,
    };
    match act.gesture {
        Gesture::Sip => sip(&m),
        Gesture::Watch => Shape {
            head: [0.0, 0.03, 0.0, -0.03][m.f],
            ..Shape::default()
        },
        Gesture::Chat => match m.f {
            0 => Shape::one((0.16, 0.22, m.neck - 0.12)),
            1 => Shape::one((0.17, 0.24, m.neck - 0.04)),
            _ => Shape::default(),
        },
        Gesture::Desk(g) => work::shape(g, &m),
        Gesture::Drinks(g) => drinks::shape(g, &m),
        Gesture::LabBench(g) => lab_bench::shape(g, &m),
        Gesture::Whiteboard(g) => whiteboard::shape(g, &m),
        Gesture::BigScreen(g) => big_screen::shape(g, &m),
        Gesture::Rack(g) => rack::shape(g, &m),
        Gesture::TestRack(g) => test_rack::shape(g, &m),
        Gesture::Cabinets(g) => cabinets::shape(g, &m),
        Gesture::CouchSet(g) => couch_set::shape(g, &m),
        Gesture::TableTennis(g) => table_tennis::shape(g, &m),
        Gesture::Pool(g) => pool::shape(g, &m),
        Gesture::Arcade(g) => arcade::shape(g, &m),
        Gesture::Dartboard(g) => dartboard::shape(g, &m),
        Gesture::Vending(g) => vending::shape(g, &m),
        Gesture::FishTank(g) => fish_tank::shape(g, &m),
        Gesture::Jukebox(g) => jukebox::shape(g, &m),
        Gesture::Bookshelf(g) => bookshelf::shape(g, &m),
    }
}

/// A sip: the cup raised to the mouth in the middle of the loop, and held low either side.
fn sip(m: &Moment) -> Shape {
    Shape::one(match (m.f, m.side()) {
        (1 | 2, true) => (0.16, 0.1, m.neck + 0.02),
        (1 | 2, false) => (0.16, 0.08, m.neck + 0.02),
        (_, true) => (0.13, 0.12, m.neck - 0.3),
        (_, false) => (0.13, 0.2, m.neck - 0.3),
    })
}

/// Draws what `a`'s gesture holds or uses that belongs in `layer`.
pub fn draw(a: &Actor, r: &mut Raster, layer: Layer) {
    match a.act.gesture {
        Gesture::Sip => {
            if layer == Layer::Front {
                let hand = a.hand();
                let drink = a.drink.unwrap_or(Drink::Coffee);
                a.cup(r, (hand.0 + 0.02, hand.1, hand.2 - 0.03), drink);
            }
        }
        Gesture::Watch | Gesture::Chat | Gesture::Desk(_) => {}
        Gesture::Drinks(g) => drinks::draw(g, a, r, layer),
        Gesture::LabBench(g) => lab_bench::draw(g, a, r, layer),
        Gesture::Whiteboard(g) => whiteboard::draw(g, a, r, layer),
        Gesture::BigScreen(g) => big_screen::draw(g, a, r, layer),
        Gesture::Rack(g) => rack::draw(g, a, r, layer),
        Gesture::TestRack(g) => test_rack::draw(g, a, r, layer),
        Gesture::Cabinets(g) => cabinets::draw(g, a, r, layer),
        Gesture::CouchSet(g) => couch_set::draw(g, a, r, layer),
        Gesture::TableTennis(g) => table_tennis::draw(g, a, r, layer),
        Gesture::Pool(g) => pool::draw(g, a, r, layer),
        Gesture::Arcade(_) => {}
        Gesture::Dartboard(g) => dartboard::draw(g, a, r, layer),
        Gesture::Vending(g) => vending::draw(g, a, r, layer),
        Gesture::FishTank(g) => fish_tank::draw(g, a, r, layer),
        Gesture::Jukebox(g) => jukebox::draw(g, a, r, layer),
        Gesture::Bookshelf(g) => bookshelf::draw(g, a, r, layer),
    }
}
