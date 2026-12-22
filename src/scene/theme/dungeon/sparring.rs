//! Sword sparring in a sand ring.
//!
//! Two fighters wait at the ring's ends with their swords at their sides.
//! Once they meet they step in, and in each exchange one swings while the
//! other blocks or takes the hit and reels, dazed. Nobody is hurt. Blades
//! flash where they clash and a star flashes where a blow lands.

mod bout;
mod handover;
mod moves;
mod ring;
mod spark;

use std::time::Duration;

use crate::scene::acts::{LOOP, Stay};
use crate::scene::avatar::draw::Sprite;
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::camera::Scale;
use crate::scene::game::{Game, Rules, Turn, Walk};
use crate::scene::layout::{End, Facing, Tiles};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::theme::dungeon::art::{GOLD, LEATHER, STEEL};
use crate::scene::uses::{Action, Play, Uses, here};
use bout::{Bout, Fighter, Outcome, play};
use handover::Course;
use moves::Move;
use spark::Spark;

/// Sword sparring, which a theme lists to put a ring in its Idle room.
pub const GAME: Game = Game::new(&Sparring);

struct Sparring;

/// How far apart the fighters' places are, in tiles: the ring's width and a
/// step to either side of it.
const APART: f32 = ring::SIZE.0 + 2.0 * STEP_OUT;

/// How far outside the ring each fighter's place is, in tiles.
const STEP_OUT: f32 = 0.3;

/// How far from the attacker the clash is and the blow lands, in tiles.
const CLASH_AT: f32 = 1.0;
const BLOW_AT: f32 = 1.12;

const USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(
        here(Move::Guard.played()),
        here(Move::Guard.played()),
    )],
    pair_every: 1,
    play: Play::Always,
};

fn fighter(first: bool) -> Fighter {
    match first {
        true => Fighter::First,
        false => Fighter::Second,
    }
}

impl Rules for Sparring {
    type Course = Course;
    type Scene = Spark;

    fn name(&self) -> &'static str {
        "dungeon: sparring"
    }

    fn table(&self) -> (f32, f32) {
        ring::SIZE
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        ring::draw(r, foot);
    }

    fn occludes(&self) -> bool {
        false
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        let middle = (foot.y0 + foot.y1) / 2.0;
        [
            (foot.x0 - STEP_OUT, middle, Facing::Right, None),
            (foot.x1 + STEP_OUT, middle, Facing::Left, None),
        ]
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, r: &mut Raster, facing: Facing, (x, y, neck): (f32, f32, f32)) {
        let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
        let (px, py) = (x + 0.22 * toward, y + 0.14);
        r.cuboid(
            (px - 0.015, px + 0.015),
            (py, py + 0.03),
            (neck - 0.2, neck + 0.4),
            STEEL,
        );
        r.cuboid(
            (px - 0.06, px + 0.06),
            (py, py + 0.03),
            (neck - 0.24, neck - 0.2),
            GOLD,
        );
        r.cuboid(
            (px - 0.015, px + 0.015),
            (py, py + 0.03),
            (neck - 0.34, neck - 0.24),
            LEATHER,
        );
    }

    fn alone(&self, _: Stay, _: bool) -> Course {
        Course::new(Bout::Alone)
    }

    fn finishing(&self, course: &Course, beat: u64) -> bool {
        course.leading(beat)
    }

    fn part(&self, course: Course, _: bool, beat: u64) -> Course {
        handover::part(course, beat)
    }

    fn join(&self, _: (Course, bool), _: (Course, bool), shared: u64, beat: u64) -> [Course; 2] {
        [handover::join(shared, beat); 2]
    }

    fn turn(&self, course: &Course, at: Point, first: bool, now: Duration) -> Option<Turn<Spark>> {
        let beat = beat_of(now);
        let step = play(course.at(beat), fighter(first), beat)?;
        let along = (now.as_millis() % 500) as f32 / 500.0;
        let dir = if first { 1.0 } else { -1.0 };
        let stepped = step.from + (step.to - step.from) * along;
        let moving = step.from != step.to;

        // A move whose frames differ shows its frame as the legs walk.
        let stride = moving.then(|| match step.mv.framed() {
            true => step.frame,
            false => (now.as_millis() / 125 % 4) as u8,
        });
        let walk = Walk {
            at: (at.0 + dir * stepped, at.1),
            facing: if first { Facing::Right } else { Facing::Left },
            stride,
        };
        let scene = step.landing.map(|outcome| {
            let reach = match outcome {
                Outcome::Parried => CLASH_AT,
                Outcome::Hit => BLOW_AT,
            };
            let from_middle = step.from + reach - APART / 2.0;
            Spark {
                dx: (dir * from_middle * 100.0).round() as i16,
                hit: outcome == Outcome::Hit,
            }
        });
        Some(Turn {
            aim: (0.0, 0.0),
            gesture: step.mv.played(),
            phase: ((u64::from(step.frame) + LOOP - beat % LOOP) % LOOP) as u8,
            walk: Some(walk),
            scene,
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Spark> {
        players
            .iter()
            .find_map(|a| a.scene.as_ref()?.get::<Spark>().copied())
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: Spark) -> Sprite {
        spark::sprite(theme, scale, scene)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::theme::dungeon::sparring::bout::CLOSE;

    #[test]
    fn the_flash_of_a_clash_or_blow_is_between_the_fighters_when_the_strike_starts() {
        let gap = APART - CLOSE;

        assert!((gap - 1.3).abs() < 1e-6);
        assert!(BLOW_AT < gap);
    }
}
