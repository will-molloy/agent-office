//! Where a game leaves a player at rest, so the next game carries on from it.

use crate::scene::props::pool::game::{Game, Mode, Player, SETTLE, SHOT, STRIKE};
use crate::scene::props::pool::positions::{Position, Stand};

/// Where a player is standing still, and what the table holds, once a game
/// has run its course.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    /// The beat it comes to rest on.
    pub at: u64,
    pub stand: Stand,

    /// The number of the next shot, and where it is taken from. The cue ball
    /// rests there.
    pub next: u64,
    pub spot: Position,
}

impl Game {
    /// Where `me` is at rest once it has finished what it is doing on the
    /// beat `from`, such as the shot it is taking or the walk to its end of
    /// the table. A shot the other player has not yet struck is left to the
    /// next game, and one it has struck is left to roll out.
    pub fn rest(self, me: Player, from: u64) -> Rest {
        let rest = |at, stand, next| Rest {
            at,
            stand,
            next,
            spot: self.spot(next),
        };
        let first_shot = self.first_shot();
        if from < self.begins {
            return rest(from, self.opening(me), self.first);
        }
        if from < first_shot {
            let stand = match self.shoots(0, me) {
                true => self.opening(me),
                false => me.wing(),
            };
            return rest(first_shot, stand, self.first);
        }
        let since = from - first_shot;
        let (k, b) = (since / SHOT, since % SHOT);
        let began = first_shot + k * SHOT;
        let n = self.first + k;
        let practising = matches!(self.mode, Mode::Practising { .. });
        let at_spot = Stand::Shooting(self.spot(n));
        match (self.shoots(k, me), b) {
            (true, ..SETTLE) => rest(began + SETTLE, at_spot, n + 1),
            (true, _) if practising => rest(from, at_spot, n + 1),
            (true, _) => rest(began + SHOT, me.wing(), n + 1),
            (false, ..STRIKE) => rest(from, me.wing(), n),
            (false, _) => rest(began + SHOT, me.wing(), n + 1),
        }
    }
}
