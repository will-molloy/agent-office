//! A walk along a route, at one speed for everyone.

use std::time::Duration;

use crate::scene::layout::Facing;
use crate::scene::route::{Point, Route};

/// Walking speed in tiles per second.
const WALK_SPEED: f32 = 2.5;

/// Tiles per step of the four-frame walk cycle.
const STRIDE: f32 = 0.25;

/// A walk along `route` setting off at `start`. Before then the walker
/// waits at the route's start.
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    pub route: Route,
    pub start: Duration,
}

impl Walk {
    fn distance(&self, now: Duration) -> f32 {
        now.saturating_sub(self.start).as_secs_f32() * WALK_SPEED
    }

    pub fn done(&self, now: Duration) -> bool {
        now >= self.start && self.distance(now) >= self.route.length()
    }

    pub fn end(&self) -> Duration {
        self.start + Duration::from_secs_f32(self.route.length() / WALK_SPEED)
    }

    pub fn last(&self) -> Point {
        self.route.points().last().copied().unwrap_or((0.0, 0.0))
    }

    /// Where the walker is at `now`, and which way it faces.
    pub fn at(&self, now: Duration) -> (Point, Facing) {
        self.route.at(self.distance(now))
    }

    /// The frame of the walk cycle at `now`.
    pub fn frame(&self, now: Duration) -> u8 {
        ((self.distance(now) / STRIDE) as u64 % 4) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_waits_until_it_sets_off_then_steps_through_its_frames() {
        let route = Route::new(vec![(0.0, 0.0), (0.0, -5.0)]);
        let walk = Walk {
            route,
            start: Duration::from_secs(1),
        };
        let at = |ms| Duration::from_millis(ms);

        assert_eq!(walk.at(at(500)), ((0.0, 0.0), Facing::Up));
        assert_eq!([0, 1100, 1200].map(|ms| walk.frame(at(ms))), [0, 1, 2]);
        assert_eq!((walk.done(at(2999)), walk.done(at(3000))), (false, true));
        assert_eq!(walk.end(), at(3000));
    }
}
