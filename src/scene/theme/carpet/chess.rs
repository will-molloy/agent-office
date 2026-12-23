//! Chess as a game a theme can list: two players at the ends of a small
//! table replay a famous game move by move.

mod board;
mod draw;
mod gestures;
mod timeline;

use std::time::Duration;

use self::board::Side;
use self::timeline::{Course, Scene, Spot, join, part, turn};
use crate::scene::acts::Stay;
use crate::scene::avatar::draw::Sprite;
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::camera::Scale;
use crate::scene::game::{Game, Rules, Turn, Walk};
use crate::scene::layout::{End as Place, Facing, Tiles};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::uses::{Action, Play, Uses, here};

/// Chess, which the carpet theme lists to put a chess table in its Idle room.
pub const GAME: Game = Game::new(&Chess);

struct Chess;

/// A game's actions say only that its two players stand at their places and
/// play together. The game picks each beat's gesture.
const USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(
        here(gestures::WATCHING),
        here(gestures::WATCHING),
    )],
    pair_every: 1,
    play: Play::Always,
};

fn side(first: bool) -> Side {
    match first {
        true => Side::White,
        false => Side::Black,
    }
}

impl Rules for Chess {
    type Course = Course;
    type Scene = Scene;

    fn name(&self) -> &'static str {
        "chess"
    }

    fn table(&self) -> (f32, f32) {
        draw::FOOT
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        draw::table(r, foot);
    }

    fn occludes(&self) -> bool {
        false
    }

    fn ends(&self, foot: Tiles) -> [Place; 2] {
        let middle = foot.y1 - draw::TABLE_D / 2.0;
        [
            (foot.x0 - draw::GAP, middle, Facing::Right, None),
            (foot.x1 + draw::GAP, middle, Facing::Left, None),
        ]
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32)) {
        draw::ready(r, facing, at);
    }

    fn alone(&self, _: Stay, _: bool) -> Course {
        Course::new(timeline::Match::Alone)
    }

    fn finishing(&self, course: &Course, beat: u64) -> bool {
        course.leading(beat)
    }

    fn part(&self, course: Course, _: bool, beat: u64) -> Course {
        part(course, beat)
    }

    fn join(&self, _: (Course, bool), _: (Course, bool), _: u64, beat: u64) -> [Course; 2] {
        [join(beat); 2]
    }

    fn turn(&self, course: &Course, at: Point, first: bool, now: Duration) -> Option<Turn<Scene>> {
        let beat = beat_of(now);
        let me = side(first);
        let t = turn(course.at(beat), me, beat)?;
        let (gesture, spot) = gestures::of(t.act);
        let aim = spot.map_or((0.0, 0.0), |s: Spot| draw::reach(me, s));
        Some(Turn {
            gesture,
            phase: 0,
            walk: Some(Walk {
                at,
                facing: match first {
                    true => Facing::Right,
                    false => Facing::Left,
                },
                stride: None,
            }),
            scene: Some(t.scene),
            aim,
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Scene> {
        let shown = players
            .iter()
            .find_map(|a| a.scene.as_ref()?.get::<Scene>().copied());
        Some(shown.unwrap_or(Scene::START))
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: Scene) -> Sprite {
        draw::sprite(theme, scale, scene)
    }
}
