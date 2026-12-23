//! Cornhole as a game a theme can list.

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
use crate::scene::theme::wood::cornhole::play::{self, Course, Match, Move, Player, Scene};
use crate::scene::theme::wood::cornhole::{
    BLUE_TEAM, EMPTY, RED_TEAM, Team, USES, picture, ready, table,
};
use crate::scene::uses::Uses;

/// Cornhole, which the wood theme lists to put a court in its Idle room.
pub const GAME: Game = Game::new(&Cornhole);

struct Cornhole;

fn player(first: bool) -> Player {
    match first {
        true => Player::First,
        false => Player::Second,
    }
}

fn team(first: bool) -> Team {
    match first {
        true => RED_TEAM,
        false => BLUE_TEAM,
    }
}

/// The middle of the court whose player at the first or second place stands
/// at `at` when it arrives.
fn centre(at: Point, first: bool) -> Point {
    let (stand, _) = play::stand(player(first), 0);
    (at.0 - stand.0, at.1 - stand.1)
}

impl Rules for Cornhole {
    type Course = Course;
    type Scene = Scene;

    fn name(&self) -> &'static str {
        "wood: cornhole"
    }

    fn table(&self) -> (f32, f32) {
        (3.0, 0.6)
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        table(r, foot);
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        let middle = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
        [true, false].map(|first| {
            let (stand, facing) = play::stand(player(first), 0);
            (middle.0 + stand.0, middle.1 + stand.1, facing, None)
        })
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32)) {
        ready(r, facing, at);
    }

    fn alone(&self, stay: Stay, _: bool) -> Course {
        Course::new(Match::Solo(stay.seed))
    }

    fn finishing(&self, course: &Course, beat: u64) -> bool {
        course.leading(beat)
    }

    fn part(&self, course: Course, _: bool, beat: u64) -> Course {
        play::part(course, beat)
    }

    fn join(
        &self,
        older: (Course, bool),
        newer: (Course, bool),
        shared: u64,
        beat: u64,
    ) -> [Course; 2] {
        play::join(older.0, newer.0, shared, beat)
    }

    fn turn(&self, course: &Course, at: Point, first: bool, now: Duration) -> Option<Turn<Scene>> {
        let beat = beat_of(now);
        let t = play::play(course.at(beat), player(first), centre(at, first), now);
        let gestures = team(first);
        let gesture = match t.moves {
            Move::Ready => gestures.ready,
            Move::Wind => gestures.wind,
            Move::Release => gestures.release,
            Move::Collect { .. } => gestures.collect,
            Move::Empty => EMPTY,
        };
        Some(Turn {
            aim: (0.0, 0.0),
            gesture,
            phase: ((u64::from(t.frame) + LOOP - beat % LOOP) % LOOP) as u8,
            walk: Some(Walk {
                at: t.at,
                facing: t.facing,
                stride: t.stride,
            }),
            scene: Some(t.scene),
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Scene> {
        let mut bags = [None; play::BAGS];
        for scene in players
            .iter()
            .filter_map(|a| a.scene.as_ref()?.get::<Scene>().copied())
        {
            for (slot, bag) in bags.iter_mut().zip(scene.bags) {
                *slot = slot.or(bag);
            }
        }
        Some(Scene { bags })
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: Scene) -> Sprite {
        picture(theme, scale, scene)
    }
}
