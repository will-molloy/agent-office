//! A route of straight segments across the floor.

use crate::scene::layout::Facing;

/// A point on the floor, in tiles.
pub type Point = (f32, f32);

/// A walk along straight segments.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    points: Vec<Point>,

    /// The distance walked at each point.
    reached: Vec<f32>,
}

impl Route {
    pub fn new(points: Vec<Point>) -> Route {
        let mut total = 0.0;
        let reached = (0..points.len())
            .map(|i| {
                if i > 0 {
                    let (p, q) = (points[i], points[i - 1]);
                    total += (p.0 - q.0).hypot(p.1 - q.1);
                }
                total
            })
            .collect();
        Route { points, reached }
    }

    pub fn length(&self) -> f32 {
        self.reached.last().copied().unwrap_or(0.0)
    }

    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// Where a walker is after `distance` tiles, and which way it faces.
    pub fn at(&self, distance: f32) -> (Point, Facing) {
        if self.points.len() < 2 {
            return (self.points[0], Facing::Down);
        }
        let d = distance.clamp(0.0, self.length());
        let i = self.reached.iter().rposition(|&r| r <= d).unwrap_or(0);
        let i = i.min(self.points.len() - 2);
        let (a, b) = (self.points[i], self.points[i + 1]);
        let span = self.reached[i + 1] - self.reached[i];
        let t = if span > 0.0 {
            (d - self.reached[i]) / span
        } else {
            1.0
        };
        let at = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        (at, facing(b.0 - a.0, b.1 - a.1))
    }
}

/// The way a walker faces when it moves by `(dx, dy)`.
fn facing(dx: f32, dy: f32) -> Facing {
    match (dx.abs() > dy.abs(), dx < 0.0, dy < 0.0) {
        (true, true, _) => Facing::Left,
        (true, false, _) => Facing::Right,
        (false, _, true) => Facing::Up,
        (false, _, false) => Facing::Down,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_is_walked_at_the_distance_asked() {
        let route = Route::new(vec![(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)]);

        assert_eq!(route.length(), 7.0);
        assert_eq!(route.at(1.5), ((1.5, 0.0), Facing::Right));
        assert_eq!(route.at(5.0), ((3.0, 2.0), Facing::Down));
        assert_eq!(route.at(100.0), ((3.0, 4.0), Facing::Down));
    }
}
