//! Where agents can walk in a room, and the routes they take.
//!
//! The floor inside the walls is cut into square cells an eighth of a tile
//! wide. Each cell belongs to the first piece of furniture covering any of
//! it, and is open when none does. Routes are found with A* over open cells,
//! moving along rows and columns and turning as little as possible. A walker
//! may enter the pieces it starts and ends in, such as its chair. A start or
//! end point in a cell that another piece covers, such as a spot on a piece's
//! edge, is joined to the open cells beside it by a straight step.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::scene::layout::{Layout, Tiles};
use crate::scene::props::Side;
use crate::scene::route::{Point, Route};

/// A cell's width, in tiles.
const CELL: f32 = 0.125;

/// Which piece covers each cell of one layout's floor.
#[derive(Clone, Debug, PartialEq)]
pub struct WalkGrid {
    left: f32,
    top: f32,
    columns: usize,
    rows: usize,

    /// Row by row: the index of the piece covering each cell, if any.
    owner: Vec<Option<usize>>,
}

type Cell = (usize, usize);

impl WalkGrid {
    pub fn new(layout: &Layout) -> WalkGrid {
        let bounds = layout.bounds();
        let count = |span: f32| (span / CELL).ceil().max(0.0) as usize;
        let columns = count(bounds.x1 - bounds.x0);
        let rows = count(bounds.y1 - bounds.y0);
        let mut grid = WalkGrid {
            left: bounds.x0,
            top: bounds.y0,
            columns,
            rows,
            owner: vec![None; columns * rows],
        };
        for (index, piece) in layout.pieces.iter().enumerate() {
            for (col, row) in grid.cells_over(&piece.foot) {
                grid.owner[row * columns + col].get_or_insert(index);
            }
        }
        grid
    }

    fn centre(&self, (col, row): Cell) -> Point {
        let x = self.left + (col as f32 + 0.5) * CELL;
        (x, self.top + (row as f32 + 0.5) * CELL)
    }

    fn cell(&self, (x, y): Point) -> Cell {
        let along = |v: f32, from: f32, cells: usize| {
            ((v - from) / CELL).floor().clamp(0.0, cells as f32 - 1.0) as usize
        };
        (
            along(x, self.left, self.columns),
            along(y, self.top, self.rows),
        )
    }

    /// The cells `area` covers any part of.
    fn cells_over(&self, area: &Tiles) -> impl Iterator<Item = Cell> + use<> {
        let first = |v: f32, from: f32| ((v - from) / CELL).floor().max(0.0) as usize;
        let end =
            |v: f32, from: f32, cells| (((v - from) / CELL).ceil().max(0.0) as usize).min(cells);
        let cols = first(area.x0, self.left)..end(area.x1, self.left, self.columns);
        let rows = first(area.y0, self.top)..end(area.y1, self.top, self.rows);
        rows.flat_map(move |row| cols.clone().map(move |col| (col, row)))
    }

    /// Whether a walker that may enter the pieces `own` may stand in `cell`.
    fn open(&self, (col, row): Cell, own: &[Option<usize>]) -> bool {
        let owner = self.owner[row * self.columns + col];
        owner.is_none() || own.contains(&owner)
    }

    /// The centre of the first open cell in the row at `y`, from `x` away from `side`.
    pub fn open_along(&self, x: f32, y: f32, side: Side) -> Point {
        let (col, row) = self.cell((x, y));
        let open = |&c: &usize| self.open((c, row), &[]);
        let found = match side {
            Side::Left => (col..self.columns).find(open),
            Side::Right => (0..=col).rev().find(open),
        };
        self.centre((found.unwrap_or(col), row))
    }

    /// A route from `from`, in piece `from_piece`, to `to`, in `to_piece`,
    /// through cell centres, keeping only its corners. A straight line when
    /// no route exists.
    pub fn route(
        &self,
        (from, from_piece): (Point, Option<usize>),
        (to, to_piece): (Point, Option<usize>),
    ) -> Route {
        let own = [from_piece, to_piece];
        let mut cells = self
            .search(self.cell(from), self.cell(to), &own)
            .unwrap_or_default();
        if cells.first().is_some_and(|&c| !self.open(c, &own)) {
            cells.remove(0);
        }
        if cells.last().is_some_and(|&c| !self.open(c, &own)) {
            cells.pop();
        }
        let mut all = vec![from];
        all.extend(cells.into_iter().map(|c| self.centre(c)));
        all.push(to);
        all.dedup();
        let mut points = vec![all[0]];
        for i in 1..all.len().saturating_sub(1) {
            let (a, b, c) = (all[i - 1], all[i], all[i + 1]);
            let straight = (a.0 == b.0 && b.0 == c.0) || (a.1 == b.1 && b.1 == c.1);
            if !straight {
                points.push(b);
            }
        }
        if all.len() > 1 {
            points.push(to);
        }
        Route::new(points)
    }

    /// A* over open cells four ways, with a turn costing half a step. The
    /// goal is always open. Ties pop in order of cell, then direction.
    fn search(&self, start: Cell, goal: Cell, own: &[Option<usize>]) -> Option<Vec<Cell>> {
        const STEP: u32 = 4;
        const TURN: u32 = 2;
        const STEPS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let index = |(c, r): Cell, dir: usize| (r * self.columns + c) * 4 + dir;
        let cell_of = |at: usize| (at / 4 % self.columns, at / 4 / self.columns);
        let total = self.columns * self.rows * 4;
        let (mut cost, mut came) = (vec![u32::MAX; total], vec![None; total]);
        let guess = |(c, r): Cell| (c.abs_diff(goal.0) + r.abs_diff(goal.1)) as u32 * STEP;
        let mut open = BinaryHeap::new();
        for dir in 0..4 {
            cost[index(start, dir)] = 0;
            open.push(Reverse((guess(start), index(start, dir))));
        }
        while let Some(Reverse((_, at))) = open.pop() {
            let (c, r) = cell_of(at);
            if (c, r) == goal {
                let mut path = vec![goal];
                let mut back = at;
                while let Some(before) = came[back] {
                    back = before;
                    if path.last() != Some(&cell_of(back)) {
                        path.push(cell_of(back));
                    }
                }
                path.reverse();
                return Some(path);
            }
            for (dir, (dc, dr)) in STEPS.into_iter().enumerate() {
                let (Some(nc), Some(nr)) = (c.checked_add_signed(dc), r.checked_add_signed(dr))
                else {
                    continue;
                };
                let next = (nc, nr);
                if nc >= self.columns || nr >= self.rows || !self.open(next, own) && next != goal {
                    continue;
                }
                let turn = if dir == at % 4 { 0 } else { TURN };
                let new_cost = cost[at] + STEP + turn;
                let to = index(next, dir);
                if new_cost < cost[to] {
                    cost[to] = new_cost;
                    came[to] = Some(at);
                    open.push(Reverse((new_cost + guess(next), to)));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;
    use crate::scene::holiday::{Dressing, fixture};
    use crate::scene::layout::Furniture;
    use crate::scene::walkway::Walkway;

    /// Every `(tier, room, place, piece)` where a route between a door and
    /// a place passes through a piece, other than the chair it ends in, in
    /// rooms dressed for `holiday`.
    fn crossings(holiday: Option<Dressing>) -> Vec<(usize, Room, usize, usize)> {
        let mut found = vec![];
        for room in Room::ALL {
            for tier in [2, 4, 8, 12, 20] {
                let layout = Layout::new(Camera::new(room, tier, 2000, 600).dressed(holiday));
                let way = Walkway::new(&layout);
                for (i, place) in layout.places.iter().enumerate() {
                    let to = ((place.x, place.y), place.piece);
                    let routes = [Side::Left, Side::Right].map(|side| {
                        let ends = way.walk_in(side, to);
                        let back = way.walk_out(to, side, Duration::ZERO).route;
                        [ends, back]
                    });
                    for route in routes.iter().flatten() {
                        for (k, piece) in layout.pieces.iter().enumerate() {
                            let chair = matches!(piece.furniture, Furniture::Chair(_));
                            if (chair && place.piece == Some(k))
                                || found.contains(&(tier, room, i, k))
                            {
                                continue;
                            }
                            if passes_through(route, &piece.foot) {
                                found.push((tier, room, i, k));
                            }
                        }
                    }
                }
            }
        }
        found
    }

    /// Whether `route` goes through the inside of `foot`.
    fn passes_through(route: &Route, foot: &Tiles) -> bool {
        const EDGE: f32 = 0.01;
        route.points().windows(2).any(|w| {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            (0..=200).any(|s| {
                let t = s as f32 / 200.0;
                let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                x > foot.x0 + EDGE && x < foot.x1 - EDGE && y > foot.y0 + EDGE && y < foot.y1 - EDGE
            })
        })
    }

    #[test]
    fn no_route_to_or_from_a_place_passes_through_furniture() {
        assert_eq!(crossings(None), []);
    }

    #[test]
    fn no_route_passes_through_a_decoration_and_decorations_block_the_walk() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 9).unwrap();
        let dressing = Dressing {
            holiday: &fixture::DRESSED,
            date,
        };
        let layout = Layout::new(Camera::new(Room::Idle, 8, 2000, 600).dressed(Some(dressing)));
        let boxed = layout
            .pieces
            .iter()
            .position(|p| p.furniture == Furniture::Decor(fixture::BOX))
            .expect("a box stands in the room");
        let grid = WalkGrid::new(&layout);
        let foot = layout.pieces[boxed].foot;
        let middle = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);

        let (col, row) = grid.cell(middle);
        assert_eq!(grid.owner[row * grid.columns + col], Some(boxed));
        assert_eq!(crossings(Some(dressing)), []);
    }

    #[test]
    fn a_route_to_a_couch_seat_comes_in_from_the_front() {
        let layout = Layout::new(Camera::new(Room::Idle, 8, 2000, 600));
        let grid = WalkGrid::new(&layout);
        let seat = layout.places[6];
        let route = grid.route(((0.825, 8.125), None), ((seat.x, seat.y), seat.piece));

        assert_eq!(
            route.points(),
            [
                (0.825, 8.125),
                (0.8875, 8.1875),
                (0.8875, 3.8125),
                (15.7625, 3.8125),
                (15.7625, 2.8125),
                (seat.x, seat.y)
            ]
        );
    }

    #[test]
    fn a_route_goes_round_furniture_and_into_the_chair_it_ends_in() {
        let layout = Layout::new(Camera::new(Room::Department(Department::Dev), 2, 592, 288));
        let grid = WalkGrid::new(&layout);
        let seat = layout.places[0];
        let route = grid.route(((1.0, 4.5), None), ((seat.x, seat.y), seat.piece));

        assert_eq!(
            route.points(),
            [
                (1.0, 4.5),
                (1.0125, 4.5625),
                (1.0125, 2.3125),
                (6.1375, 2.3125),
                (seat.x, seat.y)
            ]
        );
    }
}
