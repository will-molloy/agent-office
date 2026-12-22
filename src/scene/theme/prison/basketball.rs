//! Half-court basketball: a hoop with a backboard and a net, two players
//! who dribble, shoot over a guard and run for the rebound, and a ball that
//! swishes through the net or bounces off the rim.

mod ball;
mod court;
mod flight;
mod gestures;
mod handover;
mod play;

use std::time::Duration;

use crate::scene::acts::Stay;
use crate::scene::avatar::draw::Sprite;
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::camera::Scale;
use crate::scene::game::{Game, Rules, Turn, Walk};
use crate::scene::layout::{End, Facing, Tiles};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::uses::{Action, Play, Uses, here};

use ball::Scene;
use handover::{Course, Game as Practice};
use play::Who;

/// Basketball, which a theme lists to put a half court in its Idle room.
pub const GAME: Game = Game::new(&Basketball);

struct Basketball;

/// A game's actions say only that its two players stand at their places and
/// play together. The game picks each beat's gesture.
const USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(here(gestures::READY), here(gestures::READY))],
    pair_every: 1,
    play: Play::Always,
};

fn who(first: bool) -> Who {
    match first {
        true => Who::First,
        false => Who::Second,
    }
}

impl Rules for Basketball {
    type Course = Course;
    type Scene = Scene;

    fn name(&self) -> &'static str {
        "prison: basketball"
    }

    fn table(&self) -> (f32, f32) {
        court::SIZE
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        court::draw(r, court::origin(foot));
    }

    fn occludes(&self) -> bool {
        false
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        let o = court::origin(foot);
        [Who::First, Who::Second].map(|me| {
            let (x, y) = me.place();
            (o.0 + x, o.1 + y, Facing::Up, None)
        })
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, r: &mut Raster, facing: Facing, (x, y, _): (f32, f32, f32)) {
        let (dx, dy) = flight::offset(facing, 0.12, 0.3);
        ball::draw(r, (x + dx, y + dy, 0.5), 0);
    }

    fn alone(&self, stay: Stay, first: bool) -> Course {
        Course::new(Practice::Solo {
            me: who(first),
            begins: stay.arrived,
            from: None,
        })
    }

    fn finishing(&self, course: &Course, beat: u64) -> bool {
        course.leading(beat)
    }

    fn part(&self, course: Course, first: bool, beat: u64) -> Course {
        handover::part(course, who(first), beat)
    }

    fn join(
        &self,
        older: (Course, bool),
        newer: (Course, bool),
        shared: u64,
        beat: u64,
    ) -> [Course; 2] {
        let side = |(course, first): (Course, bool)| (course, who(first));
        handover::join(side(older), side(newer), shared, beat)
    }

    fn turn(&self, course: &Course, at: Point, first: bool, now: Duration) -> Option<Turn<Scene>> {
        let me = who(first);
        let t = handover::play(course.at(beat_of(now)), me, now)?;
        let home = me.place();
        let (x, y) = (at.0 - home.0, at.1 - home.1);
        let started = t.origin as i64 + t.player.doing.starts.round() as i64;
        Some(Turn {
            aim: (0.0, 0.0),
            gesture: t.player.doing.gesture,
            phase: (-started).rem_euclid(4) as u8,
            walk: Some(Walk {
                at: (x + t.player.at.0, y + t.player.at.1),
                facing: t.player.facing,
                stride: t.player.stride,
            }),
            scene: Some(Scene::of(t.ball)),
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Scene> {
        players
            .iter()
            .find_map(|a| a.scene.as_ref()?.get::<Scene>().copied())
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: Scene) -> Sprite {
        ball::sprite(theme, scale, scene)
    }
}
