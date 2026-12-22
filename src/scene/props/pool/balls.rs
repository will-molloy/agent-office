//! A pool table's balls: where they rest and how a shot moves them.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::desk::DESK_TOP;
use crate::scene::props::pool::game::End;
use crate::scene::raster::{Raster, Rgb};

/// How far across and up from a pool table's front player its balls reach, in tiles.
const RACK: (f32, f32) = (1.45, 2.35);

/// Where the balls are over one loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Balls {
    /// Which of the object balls' layouts they rest in at the loop's start.
    pub layout: u8,

    /// The player whose cue the cue ball rests in front of at the loop's start.
    pub from: End,

    /// For a loop with a shot, the player the cue ball comes to rest in front
    /// of. The shot knocks the object balls on to the next layout.
    pub shot: Option<End>,
}

/// The balls as a game leaves them before its first shot.
pub const RESTING: Balls = Balls {
    layout: 0,
    from: End::Front,
    shot: None,
};

/// Where the three object balls rest in each layout, and the cue ball in
/// front of each player's cue, about the table's front player, in tiles.
const OBJECT_BALLS: [[(f32, f32); 3]; 4] = [
    [(-0.42, -0.95), (-0.52, -1.05), (-0.55, -0.86)],
    [(-0.72, -0.7), (-0.28, -1.25), (-1.0, -1.1)],
    [(-1.1, -1.15), (-0.35, -0.72), (-0.8, -1.3)],
    [(-0.95, -0.8), (-0.55, -1.25), (-0.25, -0.62)],
];

/// How many layouts the object balls cycle through.
pub const LAYOUTS: u8 = OBJECT_BALLS.len() as u8;

const COLOURS: [Rgb; 4] = [
    (230, 70, 60),
    (240, 200, 60),
    (70, 110, 220),
    (240, 240, 240),
];

fn cue_ball(end: End) -> (f32, f32) {
    match end {
        End::Front => (-0.06, -0.92),
        End::Back => (-0.74, -0.98),
    }
}

/// A pool table's balls on `frame` of a loop, as a sprite anchored at the
/// table's front player.
pub fn sprite(scale: Scale, balls: Balls, frame: u8) -> Sprite {
    canvas(scale, (RACK.0, RACK.1, 0.0), |r| rack(r, balls, frame))
}

/// A pool table's balls on `frame` of a loop. In a shot the cue ball rests
/// on the first two frames, meets the object ball nearest it on the third,
/// and rests in front of the next player's cue on the fourth, with the
/// object balls in their next layout.
fn rack(r: &mut Raster, balls: Balls, frame: u8) {
    let now = OBJECT_BALLS[usize::from(balls.layout)];
    let next = OBJECT_BALLS[usize::from((balls.layout + 1) % LAYOUTS)];
    let start = cue_ball(balls.from);
    let lerp =
        |p: (f32, f32), q: (f32, f32), t: f32| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
    let distance = |p: (f32, f32)| (p.0 - start.0).hypot(p.1 - start.1);
    let hit = (0..3)
        .min_by(|&i, &j| distance(now[i]).total_cmp(&distance(now[j])))
        .expect("three object balls");
    let (cue, objects) = match (balls.shot, frame) {
        (Some(_), 2) => {
            let d = distance(now[hit]);
            let contact = lerp(start, now[hit], (d - 0.1) / d);
            let moved = |i: usize| lerp(now[i], next[i], if i == hit { 0.5 } else { 0.2 });
            (contact, [moved(0), moved(1), moved(2)])
        }
        (Some(end), 3) => (cue_ball(end), next),
        _ => (start, now),
    };
    let all = objects.into_iter().chain([cue]).zip(COLOURS);
    for ((x, y), colour) in all {
        let zs = (DESK_TOP, DESK_TOP + 0.08);
        r.cuboid((x - 0.05, x + 0.05), (y - 0.05, y + 0.05), zs, colour);
    }
}
