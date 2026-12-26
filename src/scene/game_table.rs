//! A game table's balls, drawn on each frame from the players at it. Each
//! game works out its own balls, and this module finds the players and
//! hands them over.

use crate::scene::avatar::draw::{Sprite, Window};
use crate::scene::camera::{SUB, Scale};
use crate::scene::layout::{Furniture, Game, Layout, Tiles};
use crate::scene::props::pool::balls::{self, Balls, RESTING};
use crate::scene::props::table_tennis::ball::{self, Flight};
use crate::scene::room_frame::Drawn;

/// How far from a game table its players stand, in tiles, at most.
const PLAYER_REACH: f32 = 0.5;

/// What a game table shows on one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OnTable {
    Pool(Balls),
    TableTennis(Flight),
}

/// A game table, whose balls are drawn on each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameTable {
    pub game: Game,
    pub foot: Tiles,
}

/// `layout`'s game tables.
pub fn tables(layout: &Layout) -> Vec<GameTable> {
    let tables = layout
        .pieces
        .iter()
        .filter_map(|piece| match piece.furniture {
            Furniture::Table(game) => Some(GameTable {
                game,
                foot: piece.foot,
            }),
            _ => None,
        });
    tables.collect()
}

impl GameTable {
    /// The point its balls are drawn about: the table's middle.
    pub fn anchor(&self) -> (f32, f32) {
        let Tiles { x0, x1, y0, y1 } = self.foot;
        ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
    }

    /// How deep its balls are drawn, in tiles: its front, to a sixteenth.
    pub fn front(&self) -> f32 {
        (self.foot.y1 * 16.0).round() / 16.0
    }

    /// Whether `agent` stands close enough to be playing at it.
    pub fn seats(&self, agent: &Drawn) -> bool {
        let Tiles { x0, x1, y0, y1 } = self.foot;
        let near = |v: f32, lo: f32, hi: f32| (lo - PLAYER_REACH..=hi + PLAYER_REACH).contains(&v);
        let (x, y) = (agent.x as f32 / SUB, agent.y as f32 / SUB);
        near(x, x0, x1) && near(y, y0, y1)
    }

    /// What it shows among `agents`: a pool table the balls of the game its
    /// players play, or at rest with none, and a table tennis table the ball
    /// while it flies to a player.
    pub fn shows(&self, agents: &[Drawn]) -> Option<OnTable> {
        let players = agents.iter().filter(|a| self.seats(a));
        match self.game {
            Game::Pool => {
                let balls = players.into_iter().find_map(|a| a.pool);
                Some(OnTable::Pool(balls.unwrap_or(RESTING)))
            }
            Game::TableTennis => ball::in_flight(players).map(OnTable::TableTennis),
        }
    }
}

/// What a game table shows on one frame, its anchor at the table's `anchor`,
/// as far as `window` shows it.
pub fn sprite(scale: Scale, on: OnTable, window: Window) -> Sprite {
    match on {
        OnTable::Pool(balls) => balls::sprite(scale, balls, window),
        OnTable::TableTennis(flight) => ball::sprite(scale, flight, window),
    }
}
