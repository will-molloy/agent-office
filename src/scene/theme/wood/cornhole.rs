//! A cornhole court, and how its players throw, bend and hold their bags.

mod play;
mod rules;

pub use rules::GAME;

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Fuz, Moment, Shape};
use crate::scene::layout::{Facing, Tiles};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::Theme;
use crate::scene::theme::wood::art::{BARK, BLUE, GREEN, PINE, RED, carried};
use crate::scene::uses::{Action, Play, Uses, here};
use play::{Bag, Lie, Player, Scene};

/// How long a board is, and how high its low and high ends stand, in tiles.
const LENGTH: f32 = 1.0;
const LOW: f32 = 0.1;
const HIGH: f32 = 0.32;

/// How far from the court's middle each board's low end is.
const GAP: f32 = 0.5;

/// How wide a board is, and how far along it the hole is centred.
const WIDTH: f32 = 0.6;
const HOLE: f32 = 0.8;

/// The height of a board's top `along` tiles from its low end.
fn rise(along: f32) -> f32 {
    LOW + (HIGH - LOW) * along / LENGTH
}

/// The court's `x` for the point `along` tiles up a board from its low end.
fn court_x(right: bool, along: f32) -> f32 {
    match right {
        true => GAP + along,
        false => -GAP - along,
    }
}

/// How far up a board its `spot` is, and how far across the court.
fn spot((up, across): play::Spot) -> (f32, f32) {
    (
        0.12 + 0.16 * f32::from(up),
        -0.18 + 0.12 * f32::from(across),
    )
}

fn paint(right: bool) -> Rgb {
    match right {
        true => GREEN,
        false => (226, 212, 176),
    }
}

/// The two boards, standing on `foot`, each slanting up to its outer end.
pub fn table(r: &mut Raster, foot: Tiles) {
    let (cx, cy) = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
    for right in [false, true] {
        board(r, (cx, cy), right);
    }
}

fn board(r: &mut Raster, (cx, cy): (f32, f32), right: bool) {
    let (y0, y1) = (cy - WIDTH / 2.0, cy + WIDTH / 2.0);
    let (xl, xh) = (cx + court_x(right, 0.0), cx + court_x(right, LENGTH));
    let top = |r: &Raster, x: f32, y: f32, z: f32| r.projection.project((x, y, z));
    let leg = |r: &mut Raster, y: f32| {
        let x = xh - 0.07 * (xh - xl).signum();
        r.cuboid(
            (x.min(xh), x.max(xh)),
            (y, y + 0.05),
            (0.0, HIGH - 0.04),
            dark(BARK),
        );
    };
    leg(r, y0 + 0.03);
    let slab = |r: &mut Raster, inset: f32, colour: Rgb| {
        let (a, b) = (inset, LENGTH - inset);
        let (ya, yb) = (y0 + inset, y1 - inset);
        let corners = [
            top(r, cx + court_x(right, a), ya, rise(a)),
            top(r, cx + court_x(right, b), ya, rise(b)),
            top(r, cx + court_x(right, b), yb, rise(b)),
            top(r, cx + court_x(right, a), yb, rise(a)),
        ];
        r.polygon(&corners, colour);
    };
    slab(r, 0.0, PINE);
    slab(r, 0.035, paint(right));
    let ring: Vec<_> = (0..12)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 12.0;
            let along = HOLE + 0.09 * a.cos();
            top(
                r,
                cx + court_x(right, along),
                cy + 0.09 * a.sin(),
                rise(along),
            )
        })
        .collect();
    r.polygon(&ring, (24, 20, 20));
    let front = [
        top(r, xl, y1, LOW - 0.05),
        top(r, xh, y1, HIGH - 0.05),
        top(r, xh, y1, HIGH),
        top(r, xl, y1, LOW),
    ];
    r.polygon(&front, dark(PINE));
    leg(r, y1 - 0.06);
}

const BAG: (f32, f32, f32) = (0.3, 0.22, 0.06);

/// The shadow under a bag, on the floor or on a board.
const SHADOW: Rgb = (76, 50, 34);

fn colour(player: Player) -> Rgb {
    match player {
        Player::First => RED,
        Player::Second => BLUE,
    }
}

/// A bag centred at court `(x, y)` with its base at `z`, casting a shadow
/// on the surface at height `ground`.
fn lay(r: &mut Raster, (x, y): (f32, f32), z: f32, ground: f32, c: Rgb) {
    let (sx, sy) = (BAG.0 * 0.5, BAG.1 * 0.5);
    r.flat((x - sx, x + sx), (y - sy, y + sy), ground, SHADOW);
    r.cuboid(
        (x - BAG.0 / 2.0, x + BAG.0 / 2.0),
        (y - BAG.1 / 2.0, y + BAG.1 / 2.0),
        (z, z + BAG.2),
        c,
    );
}

/// The bags `scene` puts on the court, which has its middle at the origin.
fn bags(r: &mut Raster, scene: Scene) {
    for bag in scene.bags.iter().flatten() {
        let Bag {
            thrower,
            front,
            right,
            lie,
        } = *bag;
        let c = colour(thrower);
        let on_board = |up: f32, across: f32| ((court_x(right, up), across), rise(up));
        match lie {
            Lie::Air => {
                let dir = if right { 1.0 } else { -1.0 };
                let lane = if front { play::LANE } else { -play::LANE };
                lay(r, (-dir * 0.65, lane * 0.4), 1.15, 0.0, c);
            }
            Lie::Landed(s) | Lie::Rest(s) => {
                let (up, across) = spot(s);
                let (at, z) = on_board(up, across);
                lay(r, at, z, z, c);
            }
            Lie::Rim => {
                let (at, z) = on_board(HOLE, 0.0);
                lay(r, at, z - 0.03, z, dark(c));
            }
            Lie::Floor(a) => {
                let dir = if right { -1.0 } else { 1.0 };
                let at = (court_x(right, 0.0) + dir * 0.2, spot((0, a)).1);
                lay(r, at, 0.0, 0.0, c);
            }
        }
    }
}

/// What the court shows, anchored at its middle.
pub fn picture(theme: &Theme, scale: Scale, scene: Scene) -> Sprite {
    canvas(theme, scale, (1.7, 1.6, 0.5), |r| bags(r, scene))
}

/// What a bag in hand looks like, and its colour.
fn held(a: &Actor, r: &mut Raster, (f, u, z): Fuz, c: Rgb) {
    a.block(
        r,
        (f - 0.08, f + 0.08),
        (u - 0.06, u + 0.06),
        (z - 0.03, z + 0.05),
        c,
    );
}

/// The bag a player holds ready while it waits for a partner.
pub fn ready(r: &mut Raster, facing: Facing, (x, y, neck): (f32, f32, f32)) {
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
    let (px, py) = (x + 0.24 * toward, y + 0.12);
    r.cuboid(
        (px - 0.09, px + 0.09),
        (py, py + 0.12),
        (neck - 0.34, neck - 0.26),
        RED,
    );
}

#[derive(Clone, Copy)]
enum Kind {
    Ready,
    Wind,
    Release,
    Collect,
}

const READY: Fuz = (0.2, 0.12, 0.8);
const WIND: Fuz = (-0.14, 0.1, 0.7);
const RELEASE: Fuz = (0.3, 0.1, 0.98);
const BENT: Fuz = (0.1, 0.22, 0.12);
const RISING: Fuz = (0.08, 0.16, 0.46);

fn shape(kind: Kind, m: &Moment) -> Shape {
    match kind {
        Kind::Ready => Shape::one(READY),
        Kind::Wind => Shape::one(WIND).leaning((-0.03, 0.0)),
        Kind::Release => Shape::one(RELEASE).leaning((0.08, 0.04)),
        Kind::Collect => match m.f {
            0 => Shape {
                crouch: 0.25,
                ..Shape::one(BENT)
            },
            _ => Shape {
                crouch: 0.1,
                ..Shape::one(RISING)
            },
        },
    }
}

fn draw(kind: Kind, c: Rgb, a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != carried(a) {
        return;
    }
    let hand = a.hand();
    match kind {
        Kind::Ready => held(a, r, hand, c),
        Kind::Wind => held(a, r, hand, c),
        Kind::Collect if a.f() == 1 => {
            for k in 0..3 {
                held(a, r, (hand.0, hand.1, hand.2 + 0.07 * k as f32), light(c));
            }
        }
        Kind::Release | Kind::Collect => {}
    }
}

/// The gestures of the player throwing bags of one colour.
#[derive(Clone, Copy)]
pub struct Team {
    pub ready: gesture::Gesture,
    pub wind: gesture::Gesture,
    pub release: gesture::Gesture,
    pub collect: gesture::Gesture,
}

macro_rules! team {
    ($name:ident, $label:literal, $colour:expr) => {
        pub const $name: Team = Team {
            ready: gesture::Gesture::new(
                concat!("wood cornhole: ready ", $label),
                |m| shape(Kind::Ready, m),
                |a, r, l| draw(Kind::Ready, $colour, a, r, l),
            ),
            wind: gesture::Gesture::new(
                concat!("wood cornhole: wind up ", $label),
                |m| shape(Kind::Wind, m),
                |a, r, l| draw(Kind::Wind, $colour, a, r, l),
            ),
            release: gesture::Gesture::new(
                concat!("wood cornhole: release ", $label),
                |m| shape(Kind::Release, m),
                |a, r, l| draw(Kind::Release, $colour, a, r, l),
            ),
            collect: gesture::Gesture::new(
                concat!("wood cornhole: collect ", $label),
                |m| shape(Kind::Collect, m),
                |a, r, l| draw(Kind::Collect, $colour, a, r, l),
            ),
        };
    };
}

team!(RED_TEAM, "red", RED);
team!(BLUE_TEAM, "blue", BLUE);

/// Walks, or stands with empty hands.
pub const EMPTY: gesture::Gesture =
    gesture::Gesture::bare("wood cornhole: empty", |_| Shape::default());

/// A game's actions say only that its two players stand at their places and
/// play together. The game picks each beat's gesture.
pub const USES: Uses = Uses {
    stops: &[],
    actions: &[Action::Paired(here(RED_TEAM.ready), here(BLUE_TEAM.ready))],
    pair_every: 1,
    play: Play::Always,
};
