//! A game table's picture, drawn on each frame from the players at it. Each
//! game works out what its table shows, and this module finds the players
//! and hands them over.

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::{SUB, Scale};
use crate::scene::game::{Game, Opaque};
use crate::scene::layout::{Furniture, Layout, Tiles};
use crate::scene::room_frame::Drawn;
use crate::scene::theme::Theme;

/// How far from a game table its players stand, in tiles, at most.
const PLAYER_REACH: f32 = 0.5;

/// What a game table shows on one frame.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OnTable {
    game: Game,
    scene: Opaque,
}

/// A game table, whose picture is drawn on each frame.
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
    /// The point its picture is drawn about: the table's middle.
    pub fn anchor(&self) -> (f32, f32) {
        let Tiles { x0, x1, y0, y1 } = self.foot;
        ((x0 + x1) / 2.0, (y0 + y1) / 2.0)
    }

    /// How deep its picture is drawn, in tiles: its front, to a sixteenth.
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

    /// What its game has it show among `agents`.
    pub fn shows(&self, agents: &[Drawn]) -> Option<OnTable> {
        let players: Vec<&Drawn> = agents.iter().filter(|a| self.seats(a)).collect();
        let scene = self.game.scene(&players)?;
        Some(OnTable {
            game: self.game,
            scene,
        })
    }
}

/// What a game table shows on one frame, its anchor at the table's `anchor`.
pub fn sprite(theme: &Theme, scale: Scale, on: &OnTable) -> Sprite {
    on.game.picture(theme, scale, &on.scene)
}
