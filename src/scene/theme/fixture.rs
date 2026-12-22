//! A theme for tests only. It brings one of each thing a theme can bring - a
//! prop with its own gesture, a floor game, an outfit, a glow and its own
//! drinks machines and couches - so each hook is exercised without a
//! shipped theme that uses it.

use crate::scene::avatar::draw::canvas;
use crate::scene::avatar::outfit::Outfit;
use crate::scene::game::{Game, Rules, Turn, Walk};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::Shape;
use crate::scene::glow::{self, Glow};
use crate::scene::layout::{End, Facing, Tiles};
use crate::scene::palette::Palette;
use crate::scene::props::{Furnishings, Origin, Prop, Rooms, Sided, Walls};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::room_shell::style::{FloorPattern, Openings, Rugs, Style, WallFinish};
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::uses::{Action, Play, Uses, here, prop};

use crate::scene::acts::Stay;
use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use std::time::Duration;

pub const STRIPE: (u8, u8, u8) = (250, 140, 20);
pub const CAP: (u8, u8, u8) = (20, 20, 30);

/// A gesture of the fixture's own, raising a hand.
pub const WAVE: Gesture = Gesture::bare("fixture: wave", |_| Shape::one((0.1, 0.2, 0.9)));

/// A gesture of the fixture's own, reaching for the point its turn aims at.
pub const REACH: Gesture = Gesture::bare("fixture: reach", |m| Shape::one((m.back, m.across, 0.9)));

/// A prop of the fixture's own, which agents wave at.
pub static LAMP: Prop = Prop {
    name: "fixture lamp",
    size: (0.6, 0.4),
    origin: Origin::Corner,
    front: |r, (x, y)| r.cuboid((x, x + 0.6), (y, y + 0.4), (0.0, 1.2), (200, 60, 200)),
    side: Some(crate::scene::props::SideView {
        size: (0.4, 0.6),
        draw: |r, w| {
            w.block(
                r,
                (0.0, 0.4),
                (w.foot.y0, w.foot.y1),
                (0.0, 1.2),
                (200, 60, 200),
            )
        },
    }),
    uses: prop(&[0.3], &[Action::Solo(here(WAVE))]),
};

/// A glow of the fixture's own, which changes colour on each of its frames.
pub static EMBER: glow::Kind = glow::Kind::new("fixture: ember", 4, |theme, scale, frame| {
    canvas(theme, scale, (0.2, 0.4, 0.0), |r| {
        let heat = 60 * frame + 15;
        r.cuboid((-0.05, 0.05), (-0.05, 0.05), (0.0, 0.1), (250, heat, 0));
    })
});

/// A floor game of the fixture's own, which two players share a square for.
struct Skittles;

const SKITTLES_USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(here(WAVE), here(WAVE))],
    pair_every: 1,
    play: Play::Always,
};

impl Rules for Skittles {
    type Course = u8;
    type Scene = u8;

    fn name(&self) -> &'static str {
        "skittles"
    }

    fn table(&self) -> (f32, f32) {
        (1.2, 1.2)
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        let Tiles { x0, x1, y0, y1 } = foot;
        r.cuboid((x0, x1), (y0, y1), (0.0, 0.1), (120, 200, 90));
    }

    fn occludes(&self) -> bool {
        false
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        let middle = (foot.y0 + foot.y1) / 2.0;
        [
            (foot.x0 - 0.3, middle, Facing::Right, None),
            (foot.x1 + 0.3, middle, Facing::Left, None),
        ]
    }

    fn uses(&self) -> &'static Uses {
        &SKITTLES_USES
    }

    fn ready(&self, _: &mut Raster, _: Facing, _: (f32, f32, f32)) {}

    fn alone(&self, _: Stay, _: bool) -> u8 {
        0
    }

    fn finishing(&self, _: &u8, _: u64) -> bool {
        false
    }

    fn part(&self, course: u8, _: bool, _: u64) -> u8 {
        course
    }

    fn join(&self, _: (u8, bool), _: (u8, bool), _: u64, _: u64) -> [u8; 2] {
        [1; 2]
    }

    fn turn(&self, course: &u8, at: Point, _: bool, _: Duration) -> Option<Turn<u8>> {
        Some(Turn {
            gesture: REACH,
            phase: 0,
            walk: Some(Walk {
                at,
                facing: Facing::Right,
                stride: None,
            }),
            scene: Some(*course),
            aim: (0.25, 0.5),
        })
    }

    fn scene(&self, players: &[&Drawn]) -> Option<u8> {
        (!players.is_empty()).then_some(3)
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: u8) -> Sprite {
        canvas(theme, scale, (0.2, 0.4, 0.0), |r| {
            let at = f32::from(scene) * 0.01;
            r.cuboid((at, at + 0.05), (0.0, 0.05), (0.0, 0.2), (240, 240, 240));
        })
    }
}

pub const SKITTLES: Game = Game::new(&Skittles);

const WALLS: Walls = Walls {
    back: &[&LAMP],
    sides: &[Sided::new(&LAMP)],
};

pub static THEME: Theme = Theme {
    name: "fixture",
    about: "A theme for tests",
    palette: Palette::STANDARD,
    style: Style {
        floor: FloorPattern::Checker,
        wall: WallFinish::Plain,
        openings: Openings::Windows,
        rugs: Rugs::None,
    },
    rooms: Rooms {
        research: WALLS,
        design: WALLS,
        dev: WALLS,
        test: WALLS,
        review: WALLS,
        idle: WALLS,
    },
    glows: |_| {
        vec![Glow {
            kind: &EMBER,
            at: (3.0, 0.0, 1.5),
            front: 0.0,
        }]
    },
    outfit: Outfit {
        shirts: &[(10, 200, 10)],
        trousers: (200, 10, 10),
        over: Some(|r, b| {
            let (x, y) = b.at;
            let zs = (b.chest + 0.1, b.chest + 0.2);
            let (hx, hy) = (b.half.0 + 0.01, b.half.1 + 0.01);
            r.cuboid((x - hx, x + hx), (y - hy, y + hy), zs, STRIPE);
        }),
        headwear: Some(|r, h| {
            let (x, y, neck) = h.at;
            r.cuboid(
                (x - 0.17, x + 0.17),
                (y - 0.15, y + 0.15),
                (neck + 0.3, neck + 0.4),
                CAP,
            );
        }),
    },
    furnishings: Furnishings {
        cooler: |r, (x, y)| r.cuboid((x, x + 0.5), (y, y + 0.5), (0.0, 1.0), (10, 10, 250)),
        coffee: |r, (x, y)| r.cuboid((x, x + 0.5), (y, y + 0.5), (0.0, 1.0), (10, 250, 250)),
        couch: |r, (x, y), _| r.cuboid((x, x + 1.0), (y, y + 1.0), (0.0, 0.5), (250, 10, 250)),
        arm: |r, (x, y)| r.cuboid((x, x + 0.2), (y, y + 1.0), (0.0, 0.7), (250, 250, 10)),
        coffee_table: |r, (x, y)| r.cuboid((x, x + 0.5), (y, y + 0.5), (0.0, 0.3), (10, 10, 10)),
    },
    games: &[SKITTLES],
};

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use image::RgbaImage;

    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::acts::Stay;
    use crate::scene::avatar::draw::{Colours, Look, Pose, sprite};
    use crate::scene::camera::Camera;
    use crate::scene::floor::{Floor, Wanted};
    use crate::scene::gesture::shape;
    use crate::scene::layout::{Fixture, Furniture, Layout, Piece};
    use crate::scene::props::draw;
    use crate::scene::render::{compose, layers};
    use crate::scene::theme::{DEFAULT, THEMES};
    use crate::scene::view::View;

    fn camera(room: Room, theme: &'static Theme) -> Camera {
        Camera::new(room, 2, 900, 600).themed(theme)
    }

    fn dressed(theme: &'static Theme, robot: bool) -> RgbaImage {
        let camera = camera(Room::Idle, theme);
        let look = Look {
            colours: Colours::of(&theme.outfit, 1, robot),
            pose: Pose::Stand,
            facing: Facing::Down,
            frame: 0,
            selected: false,
            drink: None,
            act: None,
        };
        sprite(theme, camera.scale, &look).image
    }

    #[test]
    fn two_different_props_never_share_a_name() {
        let themes = THEMES.iter().copied().chain([&THEME]);
        let rooms = themes.flat_map(|t| {
            let r = &t.rooms;
            [&r.research, &r.design, &r.dev, &r.test, &r.review, &r.idle]
        });
        let listed = rooms.flat_map(|w| {
            let sides = w.sides.iter().map(|s| s.prop());
            w.back.iter().copied().chain(sides)
        });
        let props: Vec<&Prop> = listed.collect();

        for a in &props {
            for b in &props {
                assert!(std::ptr::eq(*a, *b) || a.name != b.name, "{}", a.name);
            }
        }
    }

    #[test]
    fn a_theme_lists_the_props_of_each_room_and_agents_use_them_with_the_props_own_gesture() {
        let room = Room::Department(Department::Dev);
        let layout = Layout::new(Camera::new(room, 2, 1600, 800).themed(&THEME));
        let stops: Vec<_> = layout.props.iter().map(|p| p.fixture).collect();
        let actions = crate::scene::uses::uses(Fixture::Prop(&LAMP)).actions;

        assert!(!stops.is_empty());
        assert!(stops.iter().all(|&f| f == Fixture::Prop(&LAMP)));
        assert!(matches!(actions, [Action::Solo(m)] if m.gesture == WAVE));
    }

    #[test]
    fn a_theme_lists_the_games_its_tables_play() {
        let layout = Layout::new(camera(Room::Idle, &THEME));
        let tables: Vec<Game> = layout
            .pieces
            .iter()
            .filter_map(|p| match p.furniture {
                Furniture::Table(game) => Some(game),
                _ => None,
            })
            .collect();

        assert!(!tables.is_empty());
        assert!(tables.iter().all(|&g| g == SKITTLES));
    }

    #[test]
    fn a_game_says_whether_its_table_hides_the_agents_behind_it() {
        let occludes = |theme: &'static Theme| {
            let layout = Layout::new(camera(Room::Idle, theme));
            let tables = layout
                .pieces
                .iter()
                .filter(|p| matches!(p.furniture, Furniture::Table(_)));
            tables.map(|p| p.occludes).collect::<Vec<_>>()
        };

        assert!(occludes(&THEME).iter().all(|&o| !o));
        assert!(occludes(DEFAULT).iter().all(|&o| o));
    }

    #[test]
    fn a_game_turn_aims_its_gesture_at_a_point_the_gesture_reads() {
        let stay = Stay {
            seed: 1,
            arrived: 0,
        };
        let shown = SKITTLES
            .shown((0.0, 0.0), stay, true, None, Duration::ZERO)
            .expect("a turn");
        let act = shown.act.expect("a gesture");

        let hand = shape(act, Facing::Right, 0, false).hands[0];

        assert_eq!(hand, Some((0.5, 0.25, 0.9)));
    }

    #[test]
    fn players_at_a_themes_own_game_make_its_table_show_what_the_game_says() {
        let ids: Vec<PathBuf> = (0..8)
            .map(|i| PathBuf::from(format!("/t/{i}.jsonl")))
            .collect();
        let wanted: Vec<Wanted> = ids
            .iter()
            .map(|id| Wanted {
                id,
                room: Room::Idle,
                home: false,
                working: false,
                robot: false,
                selected: false,
            })
            .collect();
        let mut floor = Floor::new(&THEME);
        let mut shown = 0;
        for ms in (0..60_000).step_by(500) {
            let now = Duration::from_millis(ms);
            let rooms = floor
                .frame(&wanted, [(1600, 800); 6], View::FIT, ms / 500, now)
                .expect("fits");
            let idle = &rooms[Room::Idle.index()];
            shown += idle.tables.iter().filter(|(_, on)| on.is_some()).count();
        }

        assert!(shown > 0);
    }

    #[test]
    fn a_theme_draws_its_own_drinks_machines_and_couches() {
        let draw_piece = |theme: &'static Theme, furniture| {
            let camera = camera(Room::Idle, theme);
            let mut image = RgbaImage::new(camera.width, camera.height);
            let piece = Piece::new(furniture, (4.0, 2.0), Tiles::new((4.0, 5.0), (2.0, 3.0)));
            draw(&mut camera.raster(&mut image), Room::Idle, &piece);
            image
        };
        for furniture in [
            Furniture::Cooler,
            Furniture::Coffee,
            Furniture::CouchArm,
            Furniture::CoffeeTable,
        ] {
            assert_ne!(
                draw_piece(&THEME, furniture),
                draw_piece(DEFAULT, furniture),
                "{furniture:?}"
            );
        }
    }

    #[test]
    fn a_theme_dresses_people_and_robots_alike_and_a_robot_stays_a_robot() {
        let person = dressed(&THEME, false);
        let robot = dressed(&THEME, true);

        assert_ne!(person, dressed(DEFAULT, false));
        assert_ne!(robot, dressed(DEFAULT, true));
        assert_ne!(person, robot);
    }

    #[test]
    fn a_glow_changes_each_beat_of_its_cycle_and_nothing_around_it() {
        let layout = Layout::new(camera(Room::Idle, &THEME));
        let camera = &layout.camera;
        let layers = layers(&layout, None);
        let ember = layout.glows[0];
        let composed = |glows: &[Glow], beat| compose(&layers, camera, &[], &[], (glows, beat));
        let bare = composed(&[], 0);
        let frames: Vec<RgbaImage> = (0..glow::BEATS).map(|b| composed(&[ember], b)).collect();

        assert_eq!(composed(&[ember], glow::BEATS), frames[0]);
        assert_eq!(frames[4], frames[0]);
        for (i, frame) in frames[..4].iter().enumerate() {
            assert!(frames[..i].iter().all(|earlier| earlier != frame));
        }
        let (x, y) = camera.pixel_at(ember.at);
        let reach = 8 * i64::from(camera.scale.px().ceil() as u32);
        for frame in &frames {
            for (px, py, pixel) in frame.enumerate_pixels() {
                let (dx, dy) = (i64::from(px) - x, y - i64::from(py));
                let near = dx.abs() <= reach && (0..=reach).contains(&dy);
                assert!(near || pixel == bare.get_pixel(px, py), "({px}, {py})");
            }
        }
    }
}
