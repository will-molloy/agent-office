//! Everything on a room's floor as its camera frames it: the furniture, the windows in
//! the back wall, and the places agents go.
//!
//! Each column of modules has a stretch of back wall with a window at its
//! right. A work room module is a desk pair: a back desk whose agent faces
//! the viewer and a front desk whose agent faces away. The Idle room's places
//! run through its first drinks station, its games in reading order, its
//! second drinks station, then its couch sets in reading order.

use crate::domain::room::Room;
use crate::scene::camera::{Camera, snap};
use crate::scene::growth::{
    ACTIVITY_W, AISLE_X, Cell, DESK_W, Growth, MODULE_D, PANE, PIECE_GAP, WORK_W, cell_at, module,
};

/// A desk's depth front to back, and how far its seat is from its edge, in tiles.
pub const DESK_D: f32 = 0.6;
const SEAT_GAP: f32 = 0.35;

/// Where a desk pair's desks start from its module's back edge, in tiles.
const BACK_DESK_Y: f32 = 0.85;
const FRONT_DESK_Y: f32 = BACK_DESK_Y + DESK_D;

/// How far from the back wall wall furniture stands, and its users stand, in tiles.
const WALL_ALONG: f32 = 0.1;
const DRINKS_FRONT: f32 = 0.6;

/// An Idle room couch set's width across, and a couch's length and depth, in tiles.
const CORNER_W: f32 = 3.6;
const COUCH_L: f32 = 1.9;
const COUCH_D: f32 = 1.0;

/// Which way an agent faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

/// A rectangle of floor, in tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiles {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

impl Tiles {
    fn new((x0, x1): (f32, f32), (y0, y1): (f32, f32)) -> Tiles {
        Tiles { x0, x1, y0, y1 }
    }
}

/// What a piece of furniture is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Furniture {
    /// A desk, and which way its agent faces.
    Desk(Facing),

    /// An office chair whose sitter faces this way.
    Chair(Facing),
}

/// A piece of furniture: its corner or centre, as its art draws it, and the
/// floor it stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub furniture: Furniture,
    pub at: (f32, f32),
    pub foot: Tiles,

    /// Whether it can stand in front of an agent, so it is drawn again over agents behind it.
    pub occludes: bool,
}

/// An Idle room game table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    TableTennis,
    Pool,
}

/// What a place belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    DeskPair,
    Drinks,
    Game(Game),
    CouchSet,
}

/// Somewhere an agent sits or stands, facing its fixture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub facing: Facing,
    pub fixture: Fixture,
}

/// A room's floor as its camera frames it.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub camera: Camera,
    pub pieces: Vec<Piece>,
    pub places: Vec<Place>,

    /// The left edge of each window in the back wall, in tiles.
    pub windows: Vec<f32>,
}

/// One column's stretch of back wall: the span its prop stands in the middle
/// of, and its window's left edge, in tiles.
struct Slot {
    prop: (f32, f32),
    window: f32,
}

impl Layout {
    pub fn new(camera: Camera) -> Layout {
        let slots = slots(&camera);
        let mut layout = Layout {
            camera,
            pieces: Vec::new(),
            places: Vec::new(),
            windows: slots.iter().map(|s| s.window).collect(),
        };
        let cells = Growth::new(camera.room, camera.width, camera.height).cells(camera.tier);
        match camera.room {
            Room::Idle => layout.idle(&slots),
            Room::Department(_) => cells.into_iter().for_each(|cell| layout.desk_pair(cell)),
        }
        layout
    }

    /// The desk pair in `cell`, back desk first, each with its chair before it.
    fn desk_pair(&mut self, cell: Cell) {
        let (left, by) = cell_at(self.camera.room, cell);
        let x = left + (WORK_W - DESK_W) / 2.0;
        let middle = x + DESK_W / 2.0;
        let back = (by + BACK_DESK_Y, by + BACK_DESK_Y - SEAT_GAP, Facing::Down);
        let front_seat = by + FRONT_DESK_Y + DESK_D + SEAT_GAP;
        let front = (by + FRONT_DESK_Y, front_seat, Facing::Up);
        let (grid_x, grid_y) = (self.camera.left, self.camera.top);
        let seats = [back, front].map(|(y, seat_y, facing)| {
            let (x, y) = (grid_x + x, grid_y + y);
            let (sx, sy) = (grid_x + middle, grid_y + seat_y);
            let back_to_front = match facing {
                Facing::Up => (sy - 0.2, sy + 0.35),
                _ => (sy - 0.35, sy + 0.2),
            };
            let chair = Piece {
                furniture: Furniture::Chair(facing),
                at: (sx, sy),
                foot: Tiles::new((sx - 0.25, sx + 0.25), back_to_front),
                occludes: facing == Facing::Up,
            };
            let desk = Piece {
                furniture: Furniture::Desk(facing),
                at: (x, y),
                foot: Tiles::new((x, x + DESK_W), (y, y + DESK_D)),
                occludes: true,
            };
            self.pieces.extend([chair, desk]);
            (sx, sy, facing)
        });
        self.pair(Fixture::DeskPair, seats);
    }

    /// The Idle room's places: a drinks station in the first column's prop
    /// span, games and couch sets alternating like a checkerboard from the
    /// back-left cell, and from four columns a mirrored drinks station in the
    /// last column's span.
    fn idle(&mut self, slots: &[Slot]) {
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
            let seat = y + (MODULE_D - COUCH_L) / 2.0 + COUCH_L / 2.0;
            let left = (x + 0.15 + COUCH_D, seat, Facing::Right);
            let right = (x + CORNER_W - 0.15 - COUCH_D, seat, Facing::Left);
            self.pair(Fixture::CouchSet, [left, right]);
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
        let (c0, c1) = across(0.7, 0.2);
        let (k0, k1) = across(0.0, -0.7);
        let front = WALL_ALONG + DRINKS_FRONT;
        let (cooler, coffee) = match mirrored {
            false => ((c0, Facing::Right), (k1, Facing::Left)),
            true => ((c1, Facing::Left), (k0, Facing::Right)),
        };
        let ends = [cooler, coffee].map(|(x, facing)| (x, front, facing));
        self.pair(Fixture::Drinks, ends);
    }

    /// The table for `game` in the middle of the cell with its back-left corner at `(x, y)`.
    fn game(&mut self, game: Game, x: f32, y: f32) {
        let (w, d) = match game {
            Game::TableTennis => (2.5, 1.3),
            Game::Pool => (2.2, 1.2),
        };
        let (x0, y0) = (x + (ACTIVITY_W - w) / 2.0, y + (MODULE_D - d) / 2.0);
        let (x1, y1) = (x0 + w, y0 + d);
        let middle = (y0 + y1) / 2.0;
        use Facing::{Down, Left, Right, Up};
        let ends = match game {
            Game::Pool => [(x1 - 0.7, y1 + 0.35, Up), (x0 + 0.7, y0 - 0.35, Down)],
            Game::TableTennis => [(x0 - 0.3, middle, Right), (x1 + 0.3, middle, Left)],
        };
        self.pair(Fixture::Game(game), ends);
    }

    fn pair(&mut self, fixture: Fixture, ends: [(f32, f32, Facing); 2]) {
        let place = |(x, y, facing)| Place {
            x,
            y,
            facing,
            fixture,
        };
        self.places.extend(ends.map(place));
    }
}

/// Each column's stretch of `camera`'s back wall, left to right: one module and
/// an aisle wide, holding its prop on the left and its window at the right,
/// with a gap between them and half a gap at each end.
fn slots(camera: &Camera) -> Vec<Slot> {
    let stretch = module(camera.room).0 + AISLE_X;
    (0..camera.grid.cols)
        .map(|col| {
            let start = camera.left + cell_at(camera.room, (col, 0)).0 - AISLE_X / 2.0;
            let window = start + stretch - PIECE_GAP / 2.0 - PANE;
            Slot {
                prop: (start + PIECE_GAP / 2.0, window - PIECE_GAP),
                window: snap(window),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;

    #[test]
    fn a_work_room_seats_a_facing_pair_at_each_desk_pair() {
        let layout = Layout::new(Camera::new(Room::Department(Department::Dev), 2, 592, 288));
        let seats: Vec<_> = layout.places.iter().map(|p| (p.x, p.y, p.facing)).collect();

        assert_eq!(
            seats,
            [
                (6.16875, 2.328125, Facing::Down),
                (6.16875, 4.228125, Facing::Up)
            ]
        );
        assert_eq!(layout.windows, [6.46875]);
        assert_eq!(layout.pieces.len(), 4);
    }

    #[test]
    fn the_idle_room_fills_its_drinks_then_games_then_other_drinks_then_couches() {
        let layout = Layout::new(Camera::new(Room::Idle, 20, 2000, 400));
        let fixtures: Vec<Fixture> = layout.places.iter().step_by(2).map(|p| p.fixture).collect();

        let games =
            [Game::TableTennis, Game::Pool, Game::TableTennis, Game::Pool].map(Fixture::Game);
        let couches = [Fixture::CouchSet; 4];

        assert_eq!(fixtures[0], Fixture::Drinks);
        assert_eq!(fixtures[1..5], games);
        assert_eq!(fixtures[5], Fixture::Drinks);
        assert_eq!(fixtures[6..], couches);
    }
}
