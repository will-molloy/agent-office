//! A light-up dance floor for two.
//!
//! The floor is a slab of coloured tiles that change on every beat, drawn as
//! a glow so the tiles stay under the dancers. Each dancer works through five
//! moves, two loops of each, in an order its seed picks. Two dancers share
//! one seed, so they make the same move on the same beat, mirrored.

use std::time::Duration;

use crate::scene::acts::{LOOP, Stay, mix};
use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::avatar::visit::beat as beat_of;
use crate::scene::camera::Scale;
use crate::scene::game::{Game, Rules, Turn, Walk};
use crate::scene::gesture::Gesture;
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::glow::{self, Glow};
use crate::scene::layout::{End, Facing, Furniture, Layout, Tiles};
use crate::scene::raster::{Raster, Rgb, light};
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::theme::Theme;
use crate::scene::theme::pink::art::{BLUSH, CREAM, PLUM};
use crate::scene::uses::{Action, Play, Uses, here};

/// The floor's size across and deep, in tiles.
const SIZE: (f32, f32) = (3.2, 2.1);

/// How many tiles it has across and deep.
const GRID: (usize, usize) = (4, 3);

/// How wide the floor's trim is, how high the slab stands, and how far each
/// tile keeps in from its cell, in tiles.
const TRIM: f32 = 0.1;
const SLAB: f32 = 0.1;
const GROUT: f32 = 0.025;

/// How many beats one move lasts, and how many moves there are.
const MOVE_BEATS: u64 = 2 * LOOP;
const MOVES: u64 = 5;

/// How far a dancer stands from the floor's middle across, and how far
/// below its middle, in tiles.
const APART: f32 = 0.7;
const DOWN: f32 = 0.2;

/// The floor, which a theme lists to put a dance floor in its Idle room.
pub const GAME: Game = Game::new(&Dance);

struct Dance;

/// What a dancer follows: the seed that orders its moves, and whether it
/// has a partner to mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Course {
    seed: u64,
    duet: bool,
}

/// One of the moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    /// An arm flung up and across, as if pointing at the ceiling.
    Point,

    /// Both fists pumping over the head, bouncing.
    Pump,

    /// A step from side to side, arms swinging out.
    Sway,

    /// A full turn, one arm over the head.
    Spin,

    /// Squatting then reaching up.
    Jump,
}

impl Move {
    const ALL: [Move; MOVES as usize] =
        [Move::Point, Move::Pump, Move::Sway, Move::Spin, Move::Jump];

    fn gesture(self, mirror: bool) -> Gesture {
        match self {
            Move::Point if mirror => POINT_MIRRORED,
            Move::Point => POINT,
            Move::Pump => PUMP,
            Move::Sway => SWAY,
            Move::Spin => SPIN,
            Move::Jump => JUMP,
        }
    }
}

/// The move a dancer with `seed` makes on `beat`. It walks through all five
/// moves in a cycle whose start and step the seed picks.
pub fn move_at(seed: u64, beat: u64) -> Move {
    let roll = mix(seed);
    let (start, step) = (roll % MOVES, 1 + (roll >> 8) % (MOVES - 1));
    let slot = (start + step * (beat / MOVE_BEATS)) % MOVES;
    Move::ALL[slot as usize]
}

/// How far a dancer is from its place on frame `f` of `dance`, across the
/// floor in tiles, for the dancer whose side is `side`, 1 or -1.
fn drift(dance: Move, f: usize, side: f32) -> f32 {
    match dance {
        Move::Sway => [-0.12, 0.0, 0.12, 0.0][f] * side,
        _ => 0.0,
    }
}

/// Which way a dancer faces on frame `f` of `dance`.
fn facing(dance: Move, f: usize) -> Facing {
    match dance {
        Move::Spin => [Facing::Down, Facing::Right, Facing::Up, Facing::Left][f],
        _ => Facing::Down,
    }
}

/// A shape with both hands, for the hand on the `u` side then the other,
/// swapped across when `mirror`.
fn arms(mirror: bool, right: Fuz, left: Fuz) -> Shape {
    let flip = |(f, u, z): Fuz| (f, -u, z);
    match mirror {
        false => Shape::both([right, left]),
        true => Shape::both([flip(left), flip(right)]),
    }
}

/// The first dancer's point, and the second's when two dance, which flings
/// the arms the other way so the pair mirror each other.
fn point_shape(m: &Moment, mirror: bool) -> Shape {
    let up = (0.04, 0.34, 1.46);
    let hip = (0.0, -0.3, 0.62);
    let low = (0.1, -0.12, 0.5);
    match m.f {
        0 => arms(mirror, up, hip),
        1 => arms(mirror, low, hip),
        2 => arms(mirror, (0.0, 0.3, 0.62), (0.04, -0.34, 1.46)),
        _ => arms(mirror, (0.1, 0.12, 0.5), hip),
    }
}

fn pump_shape(m: &Moment) -> Shape {
    let (high, low) = ((0.08, 0.2, 1.38), (0.08, 0.2, 1.08));
    let flip = |(f, u, z): Fuz| (f, -u, z);
    let bounce = if m.f.is_multiple_of(2) { 0.0 } else { 0.07 };
    let shape = match m.f % 2 {
        0 => Shape::both([high, flip(low)]),
        _ => Shape::both([low, flip(high)]),
    };
    Shape {
        crouch: bounce,
        ..shape
    }
}

fn sway_shape(m: &Moment) -> Shape {
    let (out, wave) = ((0.0, 0.46, 1.02), [1.2, 1.02, 0.84, 1.02][m.f]);
    let right = (0.0, out.1, wave);
    let left = (0.0, -out.1, 2.04 - wave);
    Shape::both([right, left])
}

fn spin_shape(m: &Moment) -> Shape {
    Shape {
        head: [0.0, 0.03, 0.0, -0.03][m.f],
        ..Shape::both([(0.0, 0.14, 1.5), (0.1, -0.3, 0.9)])
    }
}

fn jump_shape(m: &Moment) -> Shape {
    match m.f {
        0 => Shape {
            crouch: 0.2,
            ..Shape::both([(-0.04, 0.28, 0.5), (-0.04, -0.28, 0.5)])
        },
        2 => Shape {
            crouch: 0.1,
            ..Shape::both([(0.04, 0.3, 0.9), (0.04, -0.3, 0.9)])
        },
        _ => Shape::both([(0.02, 0.28, 1.5), (0.02, -0.28, 1.5)]),
    }
}

const POINT: Gesture = Gesture::bare("pink: dance point", |m| point_shape(m, false));
const POINT_MIRRORED: Gesture =
    Gesture::bare("pink: dance point mirrored", |m| point_shape(m, true));
const PUMP: Gesture = Gesture::bare("pink: dance pump", pump_shape);
const SWAY: Gesture = Gesture::bare("pink: dance sway", sway_shape);
const SPIN: Gesture = Gesture::bare("pink: dance spin", spin_shape);
const JUMP: Gesture = Gesture::bare("pink: dance jump", jump_shape);

const USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(here(POINT), here(POINT))],
    pair_every: 1,
    play: Play::Always,
};

impl Rules for Dance {
    type Course = Course;
    type Scene = ();

    fn name(&self) -> &'static str {
        "pink: dance floor"
    }

    fn table(&self) -> (f32, f32) {
        SIZE
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        draw_floor(r, foot);
    }

    fn occludes(&self) -> bool {
        false
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        let (x, y) = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0 + DOWN);
        [
            (x - APART, y, Facing::Down, None),
            (x + APART, y, Facing::Down, None),
        ]
    }

    fn uses(&self) -> &'static Uses {
        &USES
    }

    fn ready(&self, _: &mut Raster, _: Facing, _: (f32, f32, f32)) {}

    fn alone(&self, stay: Stay, _: bool) -> Course {
        Course {
            seed: mix(stay.seed),
            duet: false,
        }
    }

    fn finishing(&self, _: &Course, _: u64) -> bool {
        false
    }

    fn part(&self, course: Course, _: bool, _: u64) -> Course {
        Course {
            duet: false,
            ..course
        }
    }

    fn join(&self, _: (Course, bool), _: (Course, bool), shared: u64, _: u64) -> [Course; 2] {
        [Course {
            seed: shared,
            duet: true,
        }; 2]
    }

    fn turn(&self, course: &Course, at: Point, first: bool, now: Duration) -> Option<Turn<()>> {
        let beat = beat_of(now);
        let dance = move_at(course.seed, beat);
        let f = (beat % LOOP) as usize;
        let mirror = course.duet && !first;
        let side = if mirror { -1.0 } else { 1.0 };
        Some(Turn {
            aim: (0.0, 0.0),
            gesture: dance.gesture(mirror),
            phase: 0,
            walk: Some(Walk {
                at: (at.0 + drift(dance, f, side), at.1),
                facing: facing(dance, f),
                stride: None,
            }),
            scene: None,
        })
    }

    fn scene(&self, _: &[&Drawn]) -> Option<()> {
        None
    }

    fn picture(&self, theme: &Theme, scale: Scale, _: ()) -> Sprite {
        canvas(theme, scale, (0.1, 0.1, 0.1), |_| {})
    }
}

/// The floor's slab and trim. Its tiles are the glow's.
fn draw_floor(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y0, y1 } = foot;
    r.cuboid((x0, x1), (y0, y1), (0.0, SLAB), BLUSH);
    r.cuboid(
        (x0 + 0.03, x1 - 0.03),
        (y0 + 0.03, y1 - 0.03),
        (SLAB, SLAB + 0.02),
        CREAM,
    );
    let inner = ((x0 + TRIM, x1 - TRIM), (y0 + TRIM, y1 - TRIM));
    r.flat(inner.0, inner.1, SLAB + 0.02, PLUM);
}

/// The floor's tile colours.
const LIT: [Rgb; 5] = [
    (255, 80, 160),
    (60, 224, 230),
    (255, 226, 80),
    (176, 124, 255),
    (110, 238, 140),
];

/// Each lit colour as it looks with its light turned down.
const DEEP: [Rgb; 5] = [
    (150, 24, 96),
    (22, 112, 156),
    (196, 132, 24),
    (96, 56, 176),
    (24, 134, 86),
];

/// The colour of the tile in column `c` and row `r` on frame `f` of the
/// floor's cycle. The cycle runs a checkerboard, a sweeping row, then
/// rings out from the middle, four beats each.
pub fn tile(f: u8, (c, r): (usize, usize)) -> Rgb {
    let (phase, s) = (usize::from(f / 4), usize::from(f % 4));
    let bright = |i: usize| LIT[i % LIT.len()];
    let dim = |i: usize| DEEP[i % DEEP.len()];
    match phase {
        0 => {
            let i = c + r + s;
            if i.is_multiple_of(2) {
                bright(i)
            } else {
                dim(i)
            }
        }
        1 => {
            let i = c + 2 * s;
            if r == s % GRID.1 {
                light(bright(i))
            } else {
                dim(i)
            }
        }
        _ => {
            let ring = (2 * c)
                .abs_diff(GRID.0 - 1)
                .max((2 * r).abs_diff(GRID.1 - 1));
            let i = ring + s;
            if i.is_multiple_of(2) {
                bright(i)
            } else {
                dim(i)
            }
        }
    }
}

/// What the floor's tiles show over its cycle. It is the glow kind for every
/// dance floor in a room.
pub static TILES: glow::Kind = glow::Kind::new("pink: dance floor", 12, |theme, scale, frame| {
    let (w, d) = SIZE;
    canvas(
        theme,
        scale,
        (w / 2.0 + 0.1, d / 2.0 + 0.3, d / 2.0 + 0.1),
        |r| {
            let (cw, cd) = (
                (w - 2.0 * TRIM) / GRID.0 as f32,
                (d - 2.0 * TRIM) / GRID.1 as f32,
            );
            for row in 0..GRID.1 {
                for col in 0..GRID.0 {
                    let x = -w / 2.0 + TRIM + col as f32 * cw;
                    let y = -d / 2.0 + TRIM + row as f32 * cd;
                    let colour = tile(frame, (col, row));
                    r.flat(
                        (x + GROUT, x + cw - GROUT),
                        (y + GROUT, y + cd - GROUT),
                        SLAB + 0.02,
                        colour,
                    );
                }
            }
        },
    )
});

/// The glows of every dance floor in `layout`, each behind the agents on it.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    layout
        .pieces
        .iter()
        .filter(|piece| piece.furniture == Furniture::Table(GAME))
        .map(|piece| {
            let foot = piece.foot;
            Glow {
                kind: &TILES,
                at: ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0, 0.0),
                front: foot.y0,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moves(seed: u64) -> Vec<Move> {
        (0..MOVES).map(|k| move_at(seed, k * MOVE_BEATS)).collect()
    }

    #[test]
    fn a_dancer_makes_every_move_once_before_it_repeats_one() {
        for seed in 0..50 {
            let mut seen = moves(seed);
            seen.sort_by_key(|m| *m as u8);
            seen.dedup();

            assert_eq!(seen.len(), Move::ALL.len(), "seed {seed}");
        }
    }

    #[test]
    fn a_move_lasts_two_whole_loops() {
        for beat in 0..MOVE_BEATS * 3 {
            let block = beat - beat % MOVE_BEATS;

            assert_eq!(move_at(7, beat), move_at(7, block));
        }
    }

    #[test]
    fn two_dancers_who_meet_share_a_seed_and_so_every_move() {
        let [older, newer] = Dance.join(
            (
                Dance.alone(
                    Stay {
                        seed: 1,
                        arrived: 0,
                    },
                    true,
                ),
                true,
            ),
            (
                Dance.alone(
                    Stay {
                        seed: 2,
                        arrived: 5,
                    },
                    false,
                ),
                false,
            ),
            99,
            10,
        );

        assert_eq!(older, newer);
        assert!(older.duet);
        assert!((0..100).all(|b| move_at(older.seed, b) == move_at(newer.seed, b)));
    }

    #[test]
    fn a_dancer_whose_partner_leaves_carries_on_with_the_same_moves() {
        let duet = Course {
            seed: 99,
            duet: true,
        };
        let alone = Dance.part(duet, true, 10);

        assert_eq!(
            alone,
            Course {
                seed: 99,
                duet: false
            }
        );
    }

    #[test]
    fn the_second_dancer_of_a_duet_mirrors_the_first() {
        let course = Course {
            seed: 3,
            duet: true,
        };
        let at = (5.0, 5.0);
        let now = Duration::from_millis(500 * MOVE_BEATS * 7);
        let walk = |first| {
            let turn = Dance.turn(&course, at, first, now).expect("always dancing");
            (turn.gesture, turn.walk.expect("walks on the spot").at)
        };
        let ((_, first_at), (_, second_at)) = (walk(true), walk(false));

        assert!(first_at.0 - at.0 == -(second_at.0 - at.0));
    }

    #[test]
    fn the_floor_never_shows_the_same_tiles_on_two_beats_in_a_row() {
        for f in 0..12u8 {
            let tiles = |f: u8| -> Vec<Rgb> {
                (0..GRID.1)
                    .flat_map(|r| (0..GRID.0).map(move |c| tile(f, (c, r))))
                    .collect()
            };

            assert_ne!(tiles(f), tiles((f + 1) % 12), "frame {f}");
        }
    }
}
