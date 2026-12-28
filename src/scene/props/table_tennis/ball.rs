//! A table tennis ball over the net.

use crate::scene::avatar::draw::{Sprite, Window, canvas};
use crate::scene::camera::Scale;
use crate::scene::gesture::Gesture;
use crate::scene::layout::Facing;
use crate::scene::props::table_tennis::{self, BALL};
use crate::scene::room_frame::Drawn;

/// How far from the middle of the net, and how high, the ball in flight is
/// anchored, in tiles.
const FLIGHT: (f32, f32) = (0.45, 1.6);

/// How high the ball flies over the net, and how far past the net it is at
/// the top of its arc, so the net never hides it, in tiles.
const ARC_TOP: f32 = 1.3;
const PAST_NET: f32 = 0.3;

/// A ball at the top of its flight, on the side of the player facing
/// `receiver` that it flies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Flight {
    pub receiver: Facing,
}

/// The flight the table's `players` show: the ball is over the net on the
/// beat after a hit, while the hitter follows through.
pub fn in_flight<'a>(mut players: impl Iterator<Item = &'a Drawn<'a>>) -> Option<Flight> {
    players
        .find(|a| {
            let gesture = a.look.act.map(|act| act.gesture);
            matches!(
                (gesture, a.look.frame % 4),
                (Some(Gesture::TableTennis(table_tennis::Gesture::Hit)), 1)
            )
        })
        .map(|a| Flight {
            receiver: match a.look.facing {
                Facing::Left => Facing::Right,
                Facing::Right => Facing::Left,
                Facing::Up | Facing::Down => a.look.facing,
            },
        })
}

/// The ball at the top of `flight`, anchored at the middle of the net, as
/// far as `window` shows it.
pub fn sprite(scale: Scale, flight: Flight, window: Window) -> Sprite {
    canvas(scale, (FLIGHT.0, FLIGHT.1, 0.0), window, |r| {
        let x = match flight.receiver {
            Facing::Right => -PAST_NET,
            Facing::Left => PAST_NET,
            Facing::Up | Facing::Down => 0.0,
        };
        let zs = (ARC_TOP - 0.04, ARC_TOP + 0.04);
        r.cuboid((x - 0.04, x + 0.04), (-0.04, 0.04), zs, BALL);
    })
}
