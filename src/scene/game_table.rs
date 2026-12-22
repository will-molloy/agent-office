//! A game table's balls, drawn on each frame from the players at it, as a
//! sprite just in front of the table. Each game works out its own balls, and
//! this module finds the players and hands them over.

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::{SUB, Scale};
use crate::scene::gesture::Gesture;
use crate::scene::layout::{Facing, Furniture, Game, Layout, Tiles};
use crate::scene::props::pool::POOL_FRONT;
use crate::scene::props::pool::balls::{self, Balls, RESTING};
use crate::scene::props::pool::game::{self, End, Players};
use crate::scene::props::table_tennis::ball::{self, Flight};
use crate::scene::room_frame::Drawn;

/// How far from a game table its players stand, in tiles, at most.
const PLAYER_REACH: f32 = 0.5;

/// What a game table shows on one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OnTable {
    /// A pool table's balls, `frame` frames into their loop.
    Pool {
        balls: Balls,
        frame: u8,
    },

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
    /// The point its balls are drawn about: a pool table's front player's
    /// place, or the middle of a table tennis net.
    pub fn anchor(&self) -> (f32, f32) {
        let Tiles { x0, x1, y0, y1 } = self.foot;
        match self.game {
            Game::Pool => (x1 - POOL_FRONT.0, y1 + POOL_FRONT.1),
            Game::TableTennis => ((x0 + x1) / 2.0, (y0 + y1) / 2.0),
        }
    }

    /// How deep its balls are drawn, in tiles: its front, to a sixteenth.
    pub fn front(&self) -> f32 {
        (self.foot.y1 * 16.0).round() / 16.0
    }

    /// What it shows on `beat` among `agents`: a pool table the balls of the
    /// game its players play, or at rest with none, and a table tennis table
    /// the ball while it flies to a player.
    pub fn shows(&self, agents: &[Drawn], beat: u64) -> Option<OnTable> {
        let Tiles { x0, x1, y0, y1 } = self.foot;
        let near = |v: f32, lo: f32, hi: f32| (lo - PLAYER_REACH..=hi + PLAYER_REACH).contains(&v);
        let players = agents.iter().filter(|a| {
            let (x, y) = (a.x as f32 / SUB, a.y as f32 / SUB);
            near(x, x0, x1) && near(y, y0, y1)
        });
        match self.game {
            Game::Pool => {
                let pool: Vec<&Drawn> = players
                    .filter(|a| matches!(a.look.act.map(|x| x.gesture), Some(Gesture::Pool(_))))
                    .collect();
                let balls = match pool.as_slice() {
                    [] => RESTING,
                    [only] => {
                        let end = match only.look.facing {
                            Facing::Up => End::Front,
                            _ => End::Back,
                        };
                        game::balls(Players::Practising(end), beat)
                    }
                    _ => game::balls(Players::Playing, beat),
                };
                Some(OnTable::Pool {
                    balls,
                    frame: (beat % 4) as u8,
                })
            }
            Game::TableTennis => ball::in_flight(players).map(OnTable::TableTennis),
        }
    }
}

/// What a game table shows on one frame, its anchor at the table's `anchor`.
pub fn sprite(scale: Scale, on: OnTable) -> Sprite {
    match on {
        OnTable::Pool { balls, frame } => balls::sprite(scale, balls, frame),
        OnTable::TableTennis(flight) => ball::sprite(scale, flight),
    }
}
