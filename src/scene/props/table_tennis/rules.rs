//! Table tennis as a game a theme can list.

use std::time::Duration;

use crate::scene::acts::{LOOP, Stay};
use crate::scene::avatar::draw::Sprite;
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::camera::Scale;
use crate::scene::game::{Game, Rules, Turn};
use crate::scene::layout::{End as Place, Facing, Tiles};
use crate::scene::props::table_tennis::ball::{self, Flight};
use crate::scene::props::table_tennis::game::{End, Game as Match, play};
use crate::scene::props::table_tennis::handover::{self, Course};
use crate::scene::props::table_tennis::{self, USES};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::uses::Uses;

/// Table tennis, which a theme lists to put a table tennis table in its
/// Idle room.
pub const GAME: Game = Game::new(&TableTennis);

struct TableTennis;

fn end(first: bool) -> End {
    match first {
        true => End::First,
        false => End::Second,
    }
}

impl Rules for TableTennis {
    type Course = Course;
    type Scene = Flight;

    fn name(&self) -> &'static str {
        "table tennis"
    }

    fn table(&self) -> (f32, f32) {
        (2.5, 1.3)
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        table_tennis::table(r, foot);
    }

    fn ends(&self, foot: Tiles) -> [Place; 2] {
        let middle = (foot.y0 + foot.y1) / 2.0;
        [
            (foot.x0 - 0.3, middle, Facing::Right, None),
            (foot.x1 + 0.3, middle, Facing::Left, None),
        ]
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32)) {
        table_tennis::ready(r, facing, at);
    }

    fn alone(&self, _: Stay, _: bool) -> Course {
        Course::new(Match::Alone)
    }

    fn finishing(&self, course: &Course, beat: u64) -> bool {
        course.leading(beat)
    }

    fn part(&self, course: Course, first: bool, beat: u64) -> Course {
        handover::part(course, end(first), beat)
    }

    fn join(&self, _: (Course, bool), _: (Course, bool), shared: u64, beat: u64) -> [Course; 2] {
        [handover::join(shared, beat); 2]
    }

    fn turn(&self, course: &Course, _: Point, first: bool, now: Duration) -> Option<Turn<Flight>> {
        let beat = beat_of(now);
        let t = play(course.at(beat), end(first), beat)?;
        Some(Turn {
            gesture: t.gesture.played(),
            phase: ((u64::from(t.frame) + LOOP - beat % LOOP) % LOOP) as u8,
            walk: None,
            scene: None,
            aim: (0.0, 0.0),
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Flight> {
        ball::in_flight(players.iter().copied())
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: Flight) -> Sprite {
        ball::sprite(theme, scale, scene)
    }
}
