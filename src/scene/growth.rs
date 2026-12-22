//! How a room grows in its panel, and the tiers it steps through.
//!
//! A room is a full rectangle of identical modules, each a floor cell with
//! two places: a desk pair in a work room, and an activity in the Idle room.
//! The first grids are 1x1, 2x1 and 2x2. Each later step adds one whole
//! column or row, whichever brings the room's least picture closer to its
//! panel's shape. A tier is the places one step's grid holds, and the Idle
//! room adds two places at each drinks station along its back wall.

use crate::domain::room::Room;
use crate::scene::camera::{Scale, pixels_at};

/// Aisles between modules, across and front to back, in tiles.
pub const AISLE_X: f32 = 0.9;
pub const AISLE_Y: f32 = 0.9;

/// A module's depth, and an Idle room module's width, in tiles.
pub const MODULE_D: f32 = 2.8;
pub const ACTIVITY_W: f32 = 3.8;

/// A desk's width across, in tiles.
pub const DESK_W: f32 = 1.9;

/// A window pane's width, and the least wall either side of it, in tiles.
pub const PANE: f32 = 1.6;
pub const PIECE_GAP: f32 = 0.2;

/// A work room column's stretch of back wall: room for the widest prop, 2
/// tiles, and a window, with a gap between them and half a gap at each end.
const WALL_SLOT: f32 = 2.0 + PIECE_GAP + PANE + PIECE_GAP;

/// A work room module's width: its stretch of back wall less an aisle, so
/// the desks stand with room to spare under their wall.
pub const WORK_W: f32 = WALL_SLOT.max(DESK_W + AISLE_X) - AISLE_X;

/// How far the grid starts from the back wall, and the floor a back-row chair
/// keeps clear of the prop above its desk, in tiles.
const BACK: f32 = 0.95;
const UNDER_PROP: f32 = 0.3;

/// Floor either side of the grid, and in front of it, in tiles, when the room
/// is as narrow as its tier allows.
const PAD_X: f32 = 1.6;
const FRONT_PAD: f32 = 0.6;

/// From how many columns the Idle room has a second drinks station.
const SECOND_DRINKS: usize = 4;

/// A module's cell in its room's grid: column and row.
pub type Cell = (usize, usize);

/// A full rectangle of modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Grid {
    pub cols: usize,
    pub rows: usize,
}

impl Grid {
    pub const ONE: Grid = Grid { cols: 1, rows: 1 };

    /// The Idle room's drinks stations with this grid.
    pub fn drinks_stations(self) -> usize {
        if self.cols >= SECOND_DRINKS { 2 } else { 1 }
    }
}

/// How many places `room` has with `grid`.
pub fn places(room: Room, grid: Grid) -> usize {
    let modules = grid.cols * grid.rows * 2;
    match room {
        Room::Idle => modules + grid.drinks_stations() * 2,
        Room::Department(_) => modules,
    }
}

/// How a room grows in a panel of a given shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Growth {
    room: Room,
    aspect: f32,
}

impl Growth {
    /// How `room` grows in a panel `width` by `height` pixels.
    pub fn new(room: Room, width: u32, height: u32) -> Growth {
        let aspect = width.max(1) as f32 / height.max(1) as f32;
        Growth { room, aspect }
    }

    /// Each step's grid, smallest first.
    pub fn grids(self) -> impl Iterator<Item = Grid> {
        std::iter::successors(Some(Grid::ONE), move |&grid| {
            Some(match (grid.cols, grid.rows) {
                (1, 1) => Grid { cols: 2, rows: 1 },
                (2, 1) => Grid { cols: 2, rows: 2 },
                (cols, rows) => {
                    let wider = Grid {
                        cols: cols + 1,
                        rows,
                    };
                    let deeper = Grid {
                        cols,
                        rows: rows + 1,
                    };
                    let miss = |grid| {
                        let (w, d) = least_floor(self.room, grid);
                        let (x, y) = pixels_at(w, d, Scale::ONE);
                        (x / y / self.aspect).ln().abs()
                    };
                    if miss(deeper) < miss(wider) {
                        deeper
                    } else {
                        wider
                    }
                }
            })
        })
    }

    /// Every tier, smallest first.
    pub fn tiers(self) -> impl Iterator<Item = usize> {
        self.grids().map(move |grid| places(self.room, grid))
    }

    /// The smallest tier.
    pub fn least(self) -> usize {
        places(self.room, Grid::ONE)
    }

    /// The smallest tier with a place for each of `count` agents.
    pub fn tier_for(self, count: usize) -> usize {
        self.tiers().find(|&t| t >= count).expect("tiers never end")
    }

    /// The cells of the grid reached at `tier`, in the order they appear:
    /// each smaller grid's cells first, then the new ones row by row, so a
    /// module keeps its index as the room grows.
    pub fn cells(self, tier: usize) -> Vec<Cell> {
        let mut cells = Vec::new();
        let mut last = Grid { cols: 0, rows: 0 };
        let tier = tier.max(self.least());
        for grid in self.grids().take_while(|&g| places(self.room, g) <= tier) {
            for row in 0..grid.rows {
                let from = if row < last.rows { last.cols } else { 0 };
                cells.extend((from..grid.cols).map(|col| (col, row)));
            }
            last = grid;
        }
        cells
    }
}

/// A module's width and depth in `room`, in tiles.
pub fn module(room: Room) -> (f32, f32) {
    match room {
        Room::Idle => (ACTIVITY_W, MODULE_D),
        Room::Department(_) => (WORK_W, MODULE_D),
    }
}

/// The width and depth of `grid` in `room`, aisles included, in tiles.
pub fn grid_size(room: Room, grid: Grid) -> (f32, f32) {
    let (w, d) = module(room);
    (
        grid.cols as f32 * w + (grid.cols - 1) as f32 * AISLE_X,
        grid.rows as f32 * d + (grid.rows - 1) as f32 * AISLE_Y,
    )
}

/// A cell's back-left corner from the grid's back-left corner, in tiles.
pub fn cell_at(room: Room, (col, row): Cell) -> (f32, f32) {
    let (w, d) = module(room);
    (col as f32 * (w + AISLE_X), row as f32 * (d + AISLE_Y))
}

/// How far `room`'s grid starts from the back wall, in tiles. A work room
/// leaves room for its back-row chairs under each column's prop.
pub fn back(room: Room) -> f32 {
    match room {
        Room::Idle => BACK,
        Room::Department(_) => BACK + UNDER_PROP,
    }
}

/// How far in from its module's sides `room`'s furniture starts, in tiles.
pub fn inset(room: Room) -> f32 {
    match room {
        Room::Idle => 0.0,
        Room::Department(_) => (WORK_W - DESK_W) / 2.0,
    }
}

/// The least floor `room` needs with `grid`, in tiles: the grid with floor
/// either side of its outer furniture, and in front.
pub fn least_floor(room: Room, grid: Grid) -> (f32, f32) {
    let (w, d) = grid_size(room, grid);
    (w + 2.0 * (PAD_X - inset(room)), back(room) + d + FRONT_PAD)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;

    const DEV: Room = Room::Department(Department::Dev);

    fn shapes(room: Room, (width, height): (u32, u32), n: usize) -> Vec<(usize, usize)> {
        let grids = Growth::new(room, width, height).grids().take(n);
        grids.map(|g| (g.cols, g.rows)).collect()
    }

    #[test]
    fn grids_start_small_then_grow_towards_the_panel_s_shape() {
        assert_eq!(
            shapes(DEV, (2000, 200), 5),
            [(1, 1), (2, 1), (2, 2), (3, 2), (4, 2)]
        );
        assert_eq!(
            shapes(DEV, (200, 2000), 5),
            [(1, 1), (2, 1), (2, 2), (2, 3), (2, 4)]
        );
    }

    #[test]
    fn tiers_count_two_places_per_module_and_per_drinks_station() {
        let tiers = |room| {
            Growth::new(room, 592, 288)
                .tiers()
                .take(8)
                .collect::<Vec<_>>()
        };

        assert_eq!(tiers(DEV), [2, 4, 8, 12, 16, 20, 30, 36]);
        assert_eq!(tiers(Room::Idle), [4, 6, 10, 14, 20, 28, 34, 44]);
        assert_eq!(Growth::new(DEV, 592, 288).tier_for(5), 8);
    }

    #[test]
    fn cells_keep_every_smaller_grid_s_cells_first() {
        let cells = Growth::new(DEV, 2000, 200).cells(12);

        assert_eq!(cells, [(0, 0), (1, 0), (0, 1), (1, 1), (2, 0), (2, 1)]);
    }
}
