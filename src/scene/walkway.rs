//! How agents come into a room and leave it: through a door near each end of
//! its front edge, from and to a point below the edge where the panel's edge
//! hides them.

use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::camera::Camera;
use crate::scene::layout::Layout;
use crate::scene::props::Side;
use crate::scene::route::{Point, Route};
use crate::scene::walk::Walk;
use crate::scene::walk_grid::WalkGrid;
use crate::ui::office::ROOM_COLUMNS;

/// How far in from each side of the walkable floor the doors are, in tiles.
const DOOR_IN: f32 = 0.5;

/// The longest an agent between rooms is off both pictures.
const BETWEEN: Duration = Duration::from_millis(800);

/// One room's walk grid and doors.
#[derive(Clone, Debug, PartialEq)]
pub struct Walkway {
    camera: Camera,
    grid: WalkGrid,

    /// The left door, then the right, on the row walkers come in and leave by.
    doors: [Point; 2],
}

impl Walkway {
    pub fn new(layout: &Layout) -> Walkway {
        let grid = WalkGrid::new(layout);
        let bounds = layout.bounds();
        let y = layout.camera.door_depth();
        let doors = [
            grid.open_along(bounds.x0 + DOOR_IN, y, Side::Left),
            grid.open_along(bounds.x1 - DOOR_IN, y, Side::Right),
        ];
        Walkway {
            camera: layout.camera,
            grid,
            doors,
        }
    }

    fn door(&self, side: Side) -> Point {
        match side {
            Side::Left => self.doors[0],
            Side::Right => self.doors[1],
        }
    }

    /// Straight below the door on `side`, out of the picture.
    pub fn offstage(&self, side: Side) -> Point {
        (self.door(side).0, self.camera.offstage())
    }

    /// The side whose door is nearer `x`.
    pub fn nearer(&self, x: f32) -> Side {
        match x < self.camera.floor_w / 2.0 {
            true => Side::Left,
            false => Side::Right,
        }
    }

    /// A route from `from` to `to`, each in its piece, if any. One from below
    /// the floor first walks straight up to the doors.
    pub fn route(&self, from: (Point, Option<usize>), to: (Point, Option<usize>)) -> Route {
        let ((x, y), _) = from;
        match y > self.camera.depth {
            true => {
                let up = self.grid.route(((x, self.doors[0].1), None), to);
                Route::new([&[(x, y)], up.points()].concat())
            }
            false => self.grid.route(from, to),
        }
    }

    /// A walk from `from` out of the door on `side` and off the picture,
    /// setting off at `now`. One below the floor walks straight down.
    pub fn walk_out(&self, from: (Point, Option<usize>), side: Side, now: Duration) -> Walk {
        let ((x, y), _) = from;
        let points = match y > self.camera.depth {
            true => vec![(x, y), (x, self.camera.offstage())],
            false => {
                let route = self.route(from, (self.door(side), None));
                [route.points(), &[self.offstage(side)]].concat()
            }
        };
        let route = Route::new(points);
        Walk { route, start: now }
    }

    /// A route from below the door on `side`, in through it, to `to`.
    pub fn walk_in(&self, side: Side, to: (Point, Option<usize>)) -> Route {
        let inside = self.grid.route((self.door(side), None), to);
        Route::new([&[self.offstage(side)], inside.points()].concat())
    }
}

/// The side of `from`'s front edge facing `to`'s panel. Panels in one column use the right.
pub fn side_toward(from: Room, to: Room) -> Side {
    let column = |room: Room| room.index() % ROOM_COLUMNS;
    match column(to) < column(from) {
        true => Side::Left,
        false => Side::Right,
    }
}

/// How long an agent between rooms is off both pictures: the share of
/// `BETWEEN` that the screen distance, across plus down, from where it
/// leaves `from`'s picture to where it comes into `to`'s is of the office's
/// width plus height. Each picture sits after those before it in its row
/// and column, with each room's camera in `cameras`.
pub fn gap(
    cameras: &[Camera; Room::ALL.len()],
    (from, left): (Room, Point),
    (to, enters): (Room, Point),
) -> Duration {
    let corner = |i: usize| {
        let (col, row) = (i % ROOM_COLUMNS, i / ROOM_COLUMNS);
        let width: u32 = (0..col)
            .map(|c| cameras[row * ROOM_COLUMNS + c].width)
            .sum();
        let height: u32 = (0..row)
            .map(|r| cameras[r * ROOM_COLUMNS + col].height)
            .sum();
        (i64::from(width), i64::from(height))
    };
    let on_screen = |room: Room, (x, y): Point| {
        let (px, py) = cameras[room.index()].pixel(x, y);
        let (cx, cy) = corner(room.index());
        (px + cx, py + cy)
    };
    let ((x0, y0), (x1, y1)) = (on_screen(from, left), on_screen(to, enters));
    let last = Room::ALL.len() - 1;
    let (right, bottom) = corner(last);
    let office = right + i64::from(cameras[last].width) + bottom + i64::from(cameras[last].height);
    let pixels = (x1 - x0).abs() + (y1 - y0).abs();
    BETWEEN.mul_f32((pixels as f32 / office.max(1) as f32).min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;

    #[test]
    fn walkers_leave_by_the_door_on_the_side_facing_the_next_panel() {
        let (research, dev, test) = (Department::Research, Department::Dev, Department::Test);
        let sides = [(dev, test), (test, dev), (research, test)]
            .map(|(a, b)| side_toward(Room::Department(a), Room::Department(b)));

        assert_eq!(sides, [Side::Left, Side::Right, Side::Right]);
    }

    #[test]
    fn the_gap_is_a_share_of_between_by_screen_distance() {
        let cameras = Room::ALL.map(|room| Camera::new(room, 2, 592, 288));
        let dev = Room::Department(Department::Dev);
        let research = Room::Department(Department::Research);
        let gap = gap(&cameras, (research, (0.0, 0.0)), (dev, (0.0, 0.0)));

        assert_eq!(gap, BETWEEN.mul_f32(1184.0 / 2352.0));
    }
}
