//! The Idle room's furniture and places.
//!
//! A drinks station stands in the first column's prop span, and from four
//! columns a mirrored one in the last. Games and couch sets alternate like a
//! checkerboard from the back-left cell, and the games take table tennis and
//! pool in turn. Places run through the first drinks station, the games in
//! reading order, the second drinks station, then the couch sets in reading
//! order.

use crate::domain::room::Room;
use crate::scene::camera::snap;
use crate::scene::growth::{ACTIVITY_W, Cell, MODULE_D, cell_at};
use crate::scene::layout::{
    Drink, Facing, Fixture, Furniture, Game, Layout, Piece, Place, Slot, Tiles, WALL_ALONG,
};
use crate::scene::props::Side;
use crate::scene::props::pool::game::Player;
use crate::scene::props::pool::positions::{Stand, TABLE};

/// How far out from the back wall a drinks machine's user stands, in tiles.
const DRINKS_FRONT: f32 = 0.6;

/// A couch set's width across, and a couch's length and depth, in tiles.
pub const CORNER_W: f32 = 3.6;
pub const COUCH_L: f32 = 1.9;
pub const COUCH_D: f32 = 1.0;

impl Layout {
    pub(super) fn idle(&mut self, slots: &[Slot]) {
        let grid = self.camera.grid;
        let cells = (0..grid.rows).flat_map(|row| (0..grid.cols).map(move |col| (col, row)));
        let (games, couches): (Vec<Cell>, Vec<Cell>) = cells.partition(|(c, r)| (c + r) % 2 == 0);
        let at = |cell| {
            let (x, y) = cell_at(Room::Idle, cell);
            (self.camera.left + x, self.camera.top + y)
        };
        let games: Vec<_> = games.into_iter().map(at).collect();
        let couches: Vec<_> = couches.into_iter().map(at).collect();
        self.drinks(&slots[0], false);
        let cycle = [Game::TableTennis, Game::Pool].into_iter().cycle();
        for ((x, y), game) in games.into_iter().zip(cycle) {
            self.game(game, x, y);
        }
        if grid.drinks_stations() == 2 {
            self.drinks(&slots[slots.len() - 1], true);
        }
        for (x, y) in couches {
            let x = x + (ACTIVITY_W - CORNER_W) / 2.0;
            self.couch_set(x, y + (MODULE_D - COUCH_L) / 2.0);
        }
    }

    /// A water cooler and coffee machine in the middle of `slot`'s prop span,
    /// cooler on the left unless `mirrored`, each with a place at its outer side.
    fn drinks(&mut self, slot: &Slot, mirrored: bool) {
        let middle = (slot.prop.0 + slot.prop.1) / 2.0;
        let side = if mirrored { -1.0 } else { 1.0 };
        let across = |a: f32, b: f32| {
            let (a, b) = (middle - a * side, middle - b * side);
            (snap(a.min(b)), snap(a.max(b)))
        };
        let y = WALL_ALONG;
        let (c0, c1) = across(0.7, 0.2);
        let (k0, k1) = across(0.0, -0.7);
        let (cooler, coffee) = (Furniture::Cooler, Furniture::Coffee);
        let cooler = Piece::new(cooler, (c0, y), Tiles::new((c0, c1), (y, y + 0.5)));
        let coffee = Piece::new(coffee, (k0, y), Tiles::new((k0, k1), (y, y + 0.55)));
        self.pieces.extend([cooler, coffee]);
        self.stations.extend([
            (Drink::Water, (snap(middle - 0.45 * side), y + 0.8)),
            (Drink::Coffee, (snap(middle + 0.35 * side), y + 0.85)),
        ]);
        let front = y + DRINKS_FRONT;
        let (cooler, coffee) = match mirrored {
            false => ((c0, Facing::Right), (k1, Facing::Left)),
            true => ((c1, Facing::Left), (k0, Facing::Right)),
        };
        let places = [(cooler, Drink::Water), (coffee, Drink::Coffee)];
        self.places.extend(places.map(|((x, facing), drink)| Place {
            x,
            y: front,
            facing,
            fixture: Fixture::Drinks(drink),
            piece: None,
            partner: None,
        }));
    }

    /// The table for `game` in the middle of the cell with its back-left corner at `(x, y)`.
    fn game(&mut self, game: Game, x: f32, y: f32) {
        let (w, d) = match game {
            Game::TableTennis => (2.5, 1.3),
            Game::Pool => TABLE,
        };
        let (x0, y0) = (x + (ACTIVITY_W - w) / 2.0, y + (MODULE_D - d) / 2.0);
        let (x1, y1) = (x0 + w, y0 + d);
        let foot = Tiles::new((x0, x1), (y0, y1));
        self.pieces
            .push(Piece::new(Furniture::Table(game), (x0, y0), foot));
        let middle = (y0 + y1) / 2.0;
        use Facing::{Left, Right};
        let ends = match game {
            Game::Pool => [Player::First, Player::Second].map(|player| {
                let stand = Stand::Shooting(player.place());
                let (x, y) = stand.offset();
                ((x0 + x1) / 2.0 + x, middle + y, stand.facing(), None)
            }),
            Game::TableTennis => [
                (x0 - 0.3, middle, Right, None),
                (x1 + 0.3, middle, Left, None),
            ],
        };
        self.pair(Fixture::Game(game), ends);
    }

    /// Two couches facing across a coffee table, with the set's back-left
    /// corner at `(x, y)`, and a guest in the middle of each.
    fn couch_set(&mut self, x: f32, y: f32) {
        self.rugs.push((x, y));
        let left = (Side::Left, x + 0.15);
        let right = (Side::Right, x + CORNER_W - 0.15 - COUCH_D);
        let couches = [self.pieces.len(), self.pieces.len() + 2].map(Some);
        for (side, x0) in [left, right] {
            let foot = Tiles::new((x0, x0 + COUCH_D), (y, y + COUCH_L));
            let couch = Piece::new(Furniture::Couch(side), (x0, y), foot);
            self.pieces.push(Piece {
                occludes: false,
                ..couch
            });
            let arm = Tiles::new((x0, x0 + COUCH_D), (y + COUCH_L - 0.25, y + COUCH_L));
            let at = (x0, y + COUCH_L - 0.25);
            self.pieces.push(Piece::new(Furniture::CouchArm, at, arm));
        }
        let (tx, ty) = (x + CORNER_W / 2.0 - 0.3, y + 0.4);
        let table = Tiles::new((tx, tx + 0.6), (ty, ty + 1.1));
        self.pieces
            .push(Piece::new(Furniture::CoffeeTable, (tx, ty), table));
        let seat = y + COUCH_L / 2.0;
        let ends = [
            (left.1 + COUCH_D, seat, Facing::Right, couches[0]),
            (right.1, seat, Facing::Left, couches[1]),
        ];
        self.pair(Fixture::CouchSet, ends);
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;
    use crate::scene::layout::{Drink, Fixture, Game, Layout};

    #[test]
    fn the_idle_room_fills_its_drinks_then_games_then_other_drinks_then_couches() {
        let layout = Layout::new(Camera::new(Room::Idle, 20, 2000, 400));
        let fixtures: Vec<Fixture> = layout.places.iter().step_by(2).map(|p| p.fixture).collect();

        let games =
            [Game::TableTennis, Game::Pool, Game::TableTennis, Game::Pool].map(Fixture::Game);
        let couches = [Fixture::CouchSet; 4];

        assert_eq!(fixtures[0], Fixture::Drinks(Drink::Water));
        assert_eq!(fixtures[1..5], games);
        assert_eq!(fixtures[5], Fixture::Drinks(Drink::Water));
        assert_eq!(fixtures[6..], couches);
        assert_eq!(layout.rugs.len(), 4);
    }
}
