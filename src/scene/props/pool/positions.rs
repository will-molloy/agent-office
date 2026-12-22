//! Where pool players stand round the table, and the walks between.
//!
//! Every spot is on a rectangular ring round the table. Offsets are in tiles
//! from the table's middle, with `y` growing towards the viewer.

use crate::scene::layout::Facing;
use crate::scene::route::{Point, Route};

/// The pool table's width and depth, in tiles.
pub const TABLE: (f32, f32) = (2.2, 1.2);

/// How far outside a long edge a shooter stands, and beyond an end a waiter.
const SHOOTER_GAP: f32 = 0.35;
const WAITER_GAP: f32 = 0.45;

/// How far in from an end a corner shooter stands.
const CORNER_INSET: f32 = 0.3;

/// How far a cue ball rests from a shooter standing at its position.
const CUE_REACH: f32 = 0.9;

/// The ring's half width and depth.
const RING: (f32, f32) = (TABLE.0 / 2.0 + WAITER_GAP, TABLE.1 / 2.0 + SHOOTER_GAP);

/// The ring's length, and the arc length of each corner clockwise from the
/// back-left one.
const PERIMETER: f32 = 4.0 * RING.0 + 4.0 * RING.1;
const CORNERS: [(Point, f32); 4] = [
    ((-RING.0, -RING.1), 0.0),
    ((RING.0, -RING.1), 2.0 * RING.0),
    ((RING.0, RING.1), 2.0 * RING.0 + 2.0 * RING.1),
    ((-RING.0, RING.1), 4.0 * RING.0 + 2.0 * RING.1),
];

/// A long side of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    Front,
    Back,
}

/// How far along a long side a shooter stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Along {
    Left,
    Middle,
    Right,
}

/// A place to take a shot from: one of the table's four corners or the
/// middle of a long side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    pub edge: Edge,
    pub along: Along,
}

/// The six places to shoot from.
pub const POSITIONS: [Position; 6] = [
    Position::new(Edge::Back, Along::Left),
    Position::new(Edge::Back, Along::Middle),
    Position::new(Edge::Back, Along::Right),
    Position::new(Edge::Front, Along::Left),
    Position::new(Edge::Front, Along::Middle),
    Position::new(Edge::Front, Along::Right),
];

impl Position {
    pub const fn new(edge: Edge, along: Along) -> Position {
        Position { edge, along }
    }

    fn offset(self) -> Point {
        let x = match self.along {
            Along::Left => CORNER_INSET - TABLE.0 / 2.0,
            Along::Middle => 0.0,
            Along::Right => TABLE.0 / 2.0 - CORNER_INSET,
        };
        (x, self.edge_y())
    }

    fn edge_y(self) -> f32 {
        match self.edge {
            Edge::Front => RING.1,
            Edge::Back => -RING.1,
        }
    }

    /// The way a shooter here faces: across the table.
    pub fn facing(self) -> Facing {
        match self.edge {
            Edge::Front => Facing::Up,
            Edge::Back => Facing::Down,
        }
    }

    /// Where the cue ball rests for a shot from here, in front of the cue.
    pub fn cue_ball(self) -> Point {
        let (x, y) = self.offset();
        let towards_middle = if self.edge == Edge::Front { -1.0 } else { 1.0 };
        (x, y + towards_middle * CUE_REACH)
    }
}

/// An end of the table, where a waiting player stands to one side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wing {
    Left,
    Right,
}

/// Where a player stands round the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stand {
    Shooting(Position),
    Waiting(Wing),
}

impl Stand {
    /// Where it is, in tiles from the table's middle.
    pub fn offset(self) -> Point {
        match self {
            Stand::Shooting(p) => p.offset(),
            Stand::Waiting(Wing::Left) => (-RING.0, 0.0),
            Stand::Waiting(Wing::Right) => (RING.0, 0.0),
        }
    }

    /// The way a player standing here faces: across the table.
    pub fn facing(self) -> Facing {
        match self {
            Stand::Shooting(p) => p.facing(),
            Stand::Waiting(Wing::Left) => Facing::Right,
            Stand::Waiting(Wing::Right) => Facing::Left,
        }
    }

    /// How far round the ring it is, clockwise from the back-left corner.
    fn arc(self) -> f32 {
        let (x, y) = self.offset();
        match self {
            Stand::Shooting(p) if p.edge == Edge::Back => x + RING.0,
            Stand::Waiting(Wing::Right) => 2.0 * RING.0 + y + RING.1,
            Stand::Shooting(_) => 2.0 * RING.0 + 2.0 * RING.1 + RING.0 - x,
            Stand::Waiting(Wing::Left) => 4.0 * RING.0 + 2.0 * RING.1 + RING.1 - y,
        }
    }
}

/// The walk from `from` to `to` round the ring for a table whose middle is
/// `centre`. It goes the short way, unless a player stands at `occupied`
/// on that way, and then the other.
pub fn route(from: Stand, to: Stand, occupied: Option<Stand>, centre: Point) -> Route {
    let a = from.arc();

    // How far round the ring from `from` to `arc`, going `clockwise` or not.
    let travel = |clockwise: bool, arc: f32| {
        let d = if clockwise { arc - a } else { a - arc };
        d.rem_euclid(PERIMETER)
    };
    let span = |clockwise| travel(clockwise, to.arc());
    let blocked = |clockwise| {
        let d = occupied.map(|stand| travel(clockwise, stand.arc()));
        d.is_some_and(|d| d > 0.0 && d < span(clockwise))
    };
    let shorter = span(true) <= PERIMETER / 2.0;
    let clockwise = if blocked(shorter) && !blocked(!shorter) {
        !shorter
    } else {
        shorter
    };
    let mut corners: Vec<(f32, Point)> = CORNERS
        .iter()
        .map(|&(at, arc)| (travel(clockwise, arc), at))
        .filter(|&(d, _)| d > 0.0 && d < span(clockwise))
        .collect();
    corners.sort_by(|p, q| p.0.total_cmp(&q.0));
    let ring = [from.offset()]
        .into_iter()
        .chain(corners.into_iter().map(|(_, at)| at))
        .chain([to.offset()]);
    Route::new(ring.map(|(x, y)| (centre.0 + x, centre.1 + y)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT_RIGHT: Stand = Stand::Shooting(Position::new(Edge::Front, Along::Right));
    const FRONT_LEFT: Stand = Stand::Shooting(Position::new(Edge::Front, Along::Left));
    const BACK_LEFT: Stand = Stand::Shooting(Position::new(Edge::Back, Along::Left));

    const BACK_RIGHT: Stand = Stand::Shooting(Position::new(Edge::Back, Along::Right));

    /// `route`'s points rounded to a hundredth of a tile.
    fn points(route: &Route) -> Vec<(i32, i32)> {
        let hundredths = |v: f32| (v * 100.0).round() as i32;
        let round = |&(x, y): &Point| (hundredths(x), hundredths(y));
        route.points().iter().map(round).collect()
    }

    #[test]
    fn a_walk_along_one_side_is_straight() {
        let route = route(FRONT_RIGHT, FRONT_LEFT, None, (10.0, 20.0));

        assert_eq!(points(&route), [(1080, 2095), (920, 2095)]);
    }

    #[test]
    fn a_walk_to_the_other_side_goes_round_the_nearer_end() {
        let to_wing = route(FRONT_RIGHT, Stand::Waiting(Wing::Right), None, (0.0, 0.0));
        let across = route(FRONT_RIGHT, BACK_RIGHT, None, (0.0, 0.0));

        assert_eq!(points(&to_wing), [(80, 95), (155, 95), (155, 0)]);
        assert_eq!(
            points(&across),
            [(80, 95), (155, 95), (155, -95), (80, -95)]
        );
    }

    #[test]
    fn a_walk_to_the_opposite_corner_goes_clockwise_round_the_left_end() {
        let route = route(FRONT_RIGHT, BACK_LEFT, None, (0.0, 0.0));

        assert_eq!(
            points(&route),
            [(80, 95), (-155, 95), (-155, -95), (-80, -95)]
        );
    }

    #[test]
    fn a_walk_goes_the_long_way_round_a_player_in_the_way() {
        let right_wing = Some(Stand::Waiting(Wing::Right));
        let route = route(FRONT_RIGHT, BACK_RIGHT, right_wing, (0.0, 0.0));

        assert_eq!(
            points(&route),
            [(80, 95), (-155, 95), (-155, -95), (80, -95)]
        );
    }
}
