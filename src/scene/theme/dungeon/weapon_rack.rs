//! A rack of swords, a spear, an axe and a round shield.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, LEATHER, STEEL};
use crate::scene::theme::dungeon::sword;
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "dungeon: weapon rack",
    size: (1.5, 0.35),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.5, 0.35),
        draw: side,
    }),
    uses: USES,
};

/// A sword hanging point up with its hilt in a rail.
fn hanging(r: &mut Raster, x: f32, y: f32) {
    r.cuboid((x - 0.015, x + 0.015), (y, y + 0.02), (0.74, 1.4), STEEL);
    r.on_front(y + 0.02, (x - 0.004, x + 0.004), (0.8, 1.38), light(STEEL));
    r.cuboid((x - 0.07, x + 0.07), (y, y + 0.025), (0.68, 0.74), GOLD);
    r.cuboid((x - 0.02, x + 0.02), (y, y + 0.025), (0.5, 0.68), LEATHER);
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    for px in [x + 0.04, x + 1.38] {
        r.cuboid((px, px + 0.08), (y + 0.1, y + 0.25), (0.0, 1.5), dark(wood));
    }
    for z in [0.46, 1.1] {
        r.cuboid((x, x + 1.5), (y + 0.15, y + 0.3), (z, z + 0.08), wood);
        r.on_front(y + 0.3, (x, x + 1.5), (z + 0.06, z + 0.08), light(wood));
    }
    r.cuboid((x, x + 1.5), (y + 0.1, y + 0.3), (0.0, 0.05), dark(wood));
    for dx in [0.25, 0.4, 0.55] {
        hanging(r, x + dx, y + 0.3);
    }
    // A spear leaning at the back, with its leaf tip.
    r.cuboid((x + 0.78, x + 0.81), (y + 0.2, y + 0.23), (0.0, 1.45), wood);
    r.cuboid(
        (x + 0.77, x + 0.82),
        (y + 0.2, y + 0.23),
        (1.45, 1.6),
        STEEL,
    );
    // A battle axe.
    r.cuboid(
        (x + 0.98, x + 1.0),
        (y + 0.3, y + 0.33),
        (0.2, 1.3),
        dark(wood),
    );
    r.cuboid((x + 0.9, x + 1.0), (y + 0.3, y + 0.34), (1.0, 1.28), STEEL);
    r.cuboid(
        (x + 0.86, x + 0.9),
        (y + 0.3, y + 0.34),
        (0.96, 1.3),
        light(STEEL),
    );
    // A round shield with a boss and a painted stripe.
    let (sx, sz) = (x + 1.2, 0.8);
    r.cuboid(
        (sx - 0.17, sx + 0.17),
        (y + 0.3, y + 0.34),
        (sz - 0.2, sz + 0.2),
        wood,
    );
    r.cuboid(
        (sx - 0.2, sx + 0.2),
        (y + 0.3, y + 0.34),
        (sz - 0.14, sz + 0.14),
        wood,
    );
    r.on_front(
        y + 0.34,
        (sx - 0.2, sx + 0.2),
        (sz - 0.04, sz + 0.04),
        CLOTH,
    );
    r.cuboid(
        (sx - 0.05, sx + 0.05),
        (y + 0.34, y + 0.37),
        (sz - 0.05, sz + 0.05),
        STEEL,
    );
}

fn side(r: &mut Raster, w: Against) {
    let wood = r.palette.wood;
    let t = w.foot;
    let along = |a: f32, b: f32| (t.y0 + a, t.y0 + b);
    w.block(r, (0.0, 0.35), along(0.0, 1.5), (0.0, 0.05), dark(wood));
    for py in [0.04, 1.38] {
        w.block(r, (0.1, 0.25), along(py, py + 0.08), (0.0, 1.5), dark(wood));
    }
    for z in [0.46, 1.1] {
        w.block(r, (0.15, 0.3), along(0.0, 1.5), (z, z + 0.08), wood);
    }
    for dy in [0.25, 0.4, 0.55] {
        w.block(
            r,
            (0.2, 0.24),
            along(dy - 0.07, dy + 0.07),
            (0.68, 0.74),
            GOLD,
        );
        w.block(
            r,
            (0.2, 0.24),
            along(dy - 0.015, dy + 0.015),
            (0.74, 1.4),
            STEEL,
        );
    }
    w.block(r, (0.18, 0.22), along(0.78, 0.81), (0.0, 1.6), wood);
    w.block(r, (0.1, 0.14), along(1.1, 1.3), (0.62, 1.02), wood);
    w.block(r, (0.08, 0.14), along(1.17, 1.23), (0.78, 0.84), STEEL);
}

const PRACTISE: Gesture = Gesture::new("dungeon: practise swing", practise_shape, practise_draw);
const TEST_EDGE: Gesture = Gesture::new("dungeon: test edge", edge_shape, edge_draw);

const USES: Uses = prop(
    &[0.4, 1.0],
    &[
        Action::Solo(act(PRACTISE, 0.0, 0.7)),
        Action::Solo(act(TEST_EDGE, 0.0, 0.6)),
    ],
);

/// The sword to swing: hand and the angle its blade points at, per frame.
fn practise_stance(f: usize) -> ((f32, f32, f32), f32, (f32, f32)) {
    [
        ((0.0, 0.16, 1.1), 150.0, (-0.04, 0.0)),
        ((0.38, 0.12, 0.98), -10.0, (0.08, 0.03)),
        ((0.3, 0.12, 0.7), -60.0, (0.08, 0.05)),
        ((0.2, 0.14, 0.8), 60.0, (0.0, 0.0)),
    ][f]
}

fn practise_shape(m: &Moment) -> Shape {
    let (hand, _, lean) = practise_stance(m.f);
    Shape::one(hand).leaning(lean)
}

fn practise_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let (hand, angle, _) = practise_stance(a.f());
        let (sin, cos) = f32::to_radians(angle).sin_cos();
        sword::draw(a, r, hand, (hand.0 + 0.7 * cos, hand.1, hand.2 + 0.7 * sin));
    }
}

/// A blade held up flat before the eye, tilted to catch the light.
fn edge_shape(m: &Moment) -> Shape {
    let z = [1.05, 1.1, 1.12, 1.08][m.f];
    Shape::one((0.2, 0.12, z)).leaning((0.03, 0.0))
}

fn edge_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        let lift = [0.0, 0.04, 0.08, 0.04][a.f()];
        sword::draw(a, r, h, (h.0 + 0.1, h.1, h.2 + 0.68 + lift));
    }
}
