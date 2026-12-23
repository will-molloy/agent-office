//! Pool as a game a theme can list.

use std::time::Duration;

use crate::scene::acts::Stay;
use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::game::{Game, Rules, Turn, Walk};
use crate::scene::layout::{End, Facing, Tiles};
use crate::scene::props::pool::balls::{self, Balls, RESTING};
use crate::scene::props::pool::game::{Game as Practice, Player};
use crate::scene::props::pool::handover::{self, Course};
use crate::scene::props::pool::positions::{Stand, TABLE};
use crate::scene::props::pool::{self, USES};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::uses::Uses;

/// Pool, which a theme lists to put a pool table in its Idle room.
pub const GAME: Game = Game::new(&Pool);

struct Pool;

fn player(first: bool) -> Player {
    match first {
        true => Player::First,
        false => Player::Second,
    }
}

/// The middle of the table whose player at the first or second place
/// arrives at `at`.
fn centre(at: Point, first: bool) -> Point {
    let (x, y) = Stand::Shooting(player(first).place()).offset();
    (at.0 - x, at.1 - y)
}

impl Rules for Pool {
    type Course = Course;
    type Scene = Balls;

    fn name(&self) -> &'static str {
        "pool"
    }

    fn table(&self) -> (f32, f32) {
        TABLE
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        pool::table(r, foot);
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        let middle = (foot.y0 + foot.y1) / 2.0;
        [Player::First, Player::Second].map(|player| {
            let stand = Stand::Shooting(player.place());
            let (x, y) = stand.offset();
            (
                (foot.x0 + foot.x1) / 2.0 + x,
                middle + y,
                stand.facing(),
                None,
            )
        })
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32)) {
        pool::ready(r, facing, at);
    }

    fn alone(&self, stay: Stay, first: bool) -> Course {
        Course::new(Practice::practising(stay.seed, stay.arrived, player(first)))
    }

    fn finishing(&self, course: &Course, beat: u64) -> bool {
        course.leading(beat)
    }

    fn part(&self, course: Course, first: bool, beat: u64) -> Course {
        handover::part(course, player(first), beat)
    }

    fn join(
        &self,
        older: (Course, bool),
        newer: (Course, bool),
        shared: u64,
        beat: u64,
    ) -> [Course; 2] {
        let players = |(course, first): (Course, bool)| (course, player(first));
        handover::join(players(older), players(newer), shared, beat)
    }

    fn turn(&self, course: &Course, at: Point, first: bool, now: Duration) -> Option<Turn<Balls>> {
        let t = handover::play(course, player(first), centre(at, first), now);
        Some(Turn {
            gesture: t.gesture.played(),
            phase: t.phase,
            walk: Some(Walk {
                at: t.at,
                facing: t.facing,
                stride: t.stride,
            }),
            scene: t.balls,
            aim: (0.0, 0.0),
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Balls> {
        let held = players
            .iter()
            .find_map(|a| a.scene.as_ref()?.get::<Balls>().copied());
        Some(held.unwrap_or(RESTING))
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: Balls) -> Sprite {
        balls::sprite(theme, scale, scene)
    }
}
