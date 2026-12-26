//! A pool table's balls: where they rest and how a shot moves them.

use crate::scene::avatar::draw::{Sprite, Window, canvas};
use crate::scene::camera::Scale;
use crate::scene::desk::DESK_TOP;
use crate::scene::props::pool::positions::{Along, Edge, Position, TABLE};
use crate::scene::raster::{Raster, Rgb};

/// How far across, up and down from the table's middle its balls reach, in tiles.
const RACK: (f32, f32, f32) = (TABLE.0 / 2.0, 1.5, 0.7);

/// How far through a shot the balls are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Roll {
    /// The cue ball rests where the shot is taken from.
    Before,

    /// The cue ball meets the object ball nearest it.
    Contact,

    /// The cue ball rests where the next shot is taken from, and the
    /// object balls are in their next layout.
    After,
}

/// The balls over one shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Balls {
    /// Which of the object balls' layouts they rest in before the shot.
    pub layout: u8,

    /// The position the shot is taken from.
    pub from: Position,

    /// The position the next shot is taken from, where the cue ball comes to rest.
    pub to: Position,

    pub roll: Roll,
}

/// The balls as a game leaves them before its first shot.
pub const RESTING: Balls = Balls {
    layout: 0,
    from: Position::new(Edge::Front, Along::Right),
    to: Position::new(Edge::Front, Along::Right),
    roll: Roll::Before,
};

/// Where the three object balls rest in each layout, in tiles from the
/// table's middle.
const OBJECT_BALLS: [[(f32, f32); 3]; 4] = [
    [(-0.45, -0.28), (0.25, 0.32), (0.5, -0.22)],
    [(-0.5, 0.3), (0.15, -0.32), (0.55, 0.2)],
    [(-0.3, -0.35), (0.4, 0.3), (-0.55, 0.15)],
    [(0.3, -0.3), (-0.25, 0.33), (0.6, 0.12)],
];

/// How many layouts the object balls cycle through.
pub const LAYOUTS: u8 = OBJECT_BALLS.len() as u8;

const COLOURS: [Rgb; 4] = [
    (230, 70, 60),
    (240, 200, 60),
    (70, 110, 220),
    (240, 240, 240),
];

/// A pool table's balls as a sprite anchored at the table's middle, as far
/// as `window` shows it.
pub fn sprite(scale: Scale, balls: Balls, window: Window) -> Sprite {
    canvas(scale, RACK, window, |r| rack(r, balls))
}

/// A pool table's balls. The cue ball meets the object ball nearest it
/// with the others on their way to their next layout.
fn rack(r: &mut Raster, balls: Balls) {
    let now = OBJECT_BALLS[usize::from(balls.layout)];
    let next = OBJECT_BALLS[usize::from((balls.layout + 1) % LAYOUTS)];
    let start = balls.from.cue_ball();
    let lerp =
        |p: (f32, f32), q: (f32, f32), t: f32| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
    let distance = |p: (f32, f32)| (p.0 - start.0).hypot(p.1 - start.1);
    let hit = (0..3)
        .min_by(|&i, &j| distance(now[i]).total_cmp(&distance(now[j])))
        .expect("three object balls");
    let (cue, objects) = match balls.roll {
        Roll::Before => (start, now),
        Roll::Contact => {
            let d = distance(now[hit]);
            let contact = lerp(start, now[hit], (d - 0.1) / d);
            let moved = |i: usize| lerp(now[i], next[i], if i == hit { 0.5 } else { 0.2 });
            (contact, [moved(0), moved(1), moved(2)])
        }
        Roll::After => (balls.to.cue_ball(), next),
    };
    let all = objects.into_iter().chain([cue]).zip(COLOURS);
    for ((x, y), colour) in all {
        let zs = (DESK_TOP, DESK_TOP + 0.08);
        r.cuboid((x - 0.05, x + 0.05), (y - 0.05, y + 0.05), zs, colour);
    }
}
