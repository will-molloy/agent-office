//! How the ball moves once it leaves a player's hands: the arc to the rim,
//! the swish through the net or the bounce off the rim, and the hops that
//! end with it at rest.

use super::court::{NET_LENGTH, Pt, RIM, RIM_Z};
use crate::scene::layout::Facing;

/// How fast the ball falls, in tiles per second squared.
const GRAVITY: f32 = 9.0;

/// How high the ball's middle is when it lies on the floor.
pub const FLOOR: f32 = 0.08;

/// How long the ball takes to fall through the net, in seconds.
const NET_TIME: f32 = 0.24;

/// How high the ball rises off the rim when it misses, as a speed in tiles per second.
const RIM_KICK: f32 = 2.2;

/// The hops after a ball lands, as how high each reaches, for a ball that
/// went in and one that bounced off.
const HOPS_IN: [f32; 3] = [0.42, 0.18, 0.06];
const HOPS_OFF: [f32; 2] = [0.28, 0.1];

/// How far the ball's arc rises over the straight line from hand to rim.
const ARC: f32 = 0.75;

/// A point in tiles from the court's back-middle, with the height.
pub type Point3 = (f32, f32, f32);

/// Where the ball is, and whether it is among the net's strands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub at: Point3,
    pub in_net: bool,

    /// Which way its seams turn, while it flies or rolls.
    pub spin: u8,
}

/// A shot, from the moment it leaves the hands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub from: Point3,

    /// Where the ball comes to rest on the floor.
    pub rest: Pt,
    pub made: bool,

    /// Where a missed shot meets the rim, from the rim's middle.
    pub off: Pt,
}

/// How long the ball takes from a hand at `from` to the rim, in seconds.
fn flying(from: Pt) -> f32 {
    0.5 + 0.28 * (RIM.0 - from.0).hypot(RIM.1 - from.1)
}

/// How long a ball falling from `z` with downward speed `v` takes to reach the floor.
fn fall(z: f32, v: f32) -> f32 {
    let drop = z - FLOOR;
    (-v + (v * v + 2.0 * GRAVITY * drop).sqrt()) / GRAVITY
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn hop_time(height: f32) -> f32 {
    2.0 * (2.0 * height / GRAVITY).sqrt()
}

/// The ball `t` seconds after the shot leaves the hands.
pub fn ball(shot: Shot, t: f32) -> Ball {
    let spin = ((t * 10.0) as u32 % 4) as u8;
    let flies = flying((shot.from.0, shot.from.1));
    let aim = if shot.made {
        RIM
    } else {
        (RIM.0 + shot.off.0, RIM.1 + shot.off.1)
    };
    if t < flies {
        let s = t / flies;
        let z = lerp(shot.from.2, RIM_Z, s) + 4.0 * ARC * s * (1.0 - s);
        let at = (lerp(shot.from.0, aim.0, s), lerp(shot.from.1, aim.1, s), z);
        return Ball {
            at,
            in_net: false,
            spin,
        };
    }
    let u = t - flies;
    let (landing, landed, hops): (Pt, f32, &[f32]) = if shot.made {
        let bottom = RIM_Z - NET_LENGTH - 0.02;
        if u < NET_TIME {
            let s = u / NET_TIME;
            let z = lerp(RIM_Z, bottom, s * (2.0 - s));
            return Ball {
                at: (RIM.0, RIM.1, z),
                in_net: true,
                spin: 0,
            };
        }
        let speed = (RIM_Z - bottom) / NET_TIME;
        let w = u - NET_TIME;
        let land = fall(bottom, speed);
        if w < land {
            let z = bottom - speed * w - 0.5 * GRAVITY * w * w;
            return Ball {
                at: (RIM.0, RIM.1, z),
                in_net: z > bottom - 0.12,
                spin,
            };
        }
        (RIM, w - land, &HOPS_IN)
    } else {
        let land =
            (RIM_KICK + (RIM_KICK * RIM_KICK + 2.0 * GRAVITY * (RIM_Z - FLOOR)).sqrt()) / GRAVITY;
        let to = (lerp(aim.0, shot.rest.0, 0.7), lerp(aim.1, shot.rest.1, 0.7));
        if u < land {
            let s = u / land;
            let z = RIM_Z + RIM_KICK * u - 0.5 * GRAVITY * u * u;
            return Ball {
                at: (lerp(aim.0, to.0, s), lerp(aim.1, to.1, s), z),
                in_net: false,
                spin,
            };
        }
        (to, u - land, &HOPS_OFF)
    };
    rolling(landing, shot.rest, hops, landed)
}

/// The ball `since` seconds after it lands at `landing`, hopping and rolling to rest at `rest`.
fn rolling(landing: Pt, rest: Pt, hops: &[f32], since: f32) -> Ball {
    let total: f32 = hops.iter().map(|&h| hop_time(h)).sum();
    let progress = (since / total).min(1.0);
    let eased = progress * (2.0 - progress);
    let at = (
        lerp(landing.0, rest.0, eased),
        lerp(landing.1, rest.1, eased),
    );
    let mut left = since;
    for &h in hops {
        let span = hop_time(h);
        if left < span {
            let s = left / span;
            let z = FLOOR + h * 4.0 * s * (1.0 - s);
            return Ball {
                at: (at.0, at.1, z),
                in_net: false,
                spin: ((since * 10.0) as u32 % 4) as u8,
            };
        }
        left -= span;
    }
    Ball {
        at: (rest.0, rest.1, FLOOR),
        in_net: false,
        spin: 0,
    }
}

/// How long after the shot leaves the hands the ball lies still.
#[cfg(test)]
pub fn settles(shot: Shot) -> f32 {
    let flies = flying((shot.from.0, shot.from.1));
    let hops: &[f32] = if shot.made { &HOPS_IN } else { &HOPS_OFF };
    let total: f32 = hops.iter().map(|&h| hop_time(h)).sum();
    if shot.made {
        let bottom = RIM_Z - NET_LENGTH - 0.02;
        let speed = (RIM_Z - bottom) / NET_TIME;
        flies + NET_TIME + fall(bottom, speed) + total
    } else {
        let land =
            (RIM_KICK + (RIM_KICK * RIM_KICK + 2.0 * GRAVITY * (RIM_Z - FLOOR)).sqrt()) / GRAVITY;
        flies + land + total
    }
}

/// How far across the ball sits from a player facing `facing`, `forward` ahead and `across` to its
/// right-hand side as the viewer sees it, in tiles.
pub fn offset(facing: Facing, forward: f32, across: f32) -> Pt {
    match facing {
        Facing::Up => (across, -forward),
        Facing::Down => (across, forward),
        Facing::Left => (-forward, across),
        Facing::Right => (forward, across),
    }
}
