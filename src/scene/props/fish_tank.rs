//! An Idle room fish tank, from the front and side on, and what agents do at it.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

const WATER: Rgb = (70, 150, 210);

/// How high the water reaches, in tiles.
const TANK_TOP: f32 = 1.45;
const WEED: Rgb = (70, 170, 80);
const GRAVEL: Rgb = (220, 196, 140);

/// A fish tank on a cabinet: the water at desk height and above, with gravel,
/// weed and fish.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.5;
    r.cuboid((x, x + 1.4), (y, face), (0.0, DESK_TOP), dark(p.wood));
    for door in 0..2 {
        let dx = x + 0.08 + door as f32 * 0.64;
        r.on_front(face, (dx, dx + 0.6), (0.08, 0.7), p.wood);
        r.on_front(face, (dx + 0.26, dx + 0.34), (0.6, 0.64), p.dark);
    }
    let glass = face - 0.04;
    r.cuboid(
        (x + 0.04, x + 1.36),
        (y + 0.04, glass),
        (DESK_TOP, TANK_TOP),
        WATER,
    );
    r.on_front(glass, (x + 0.04, x + 1.36), (DESK_TOP, 0.88), GRAVEL);
    for (wx, height) in [
        (0.12, 1.3),
        (0.2, 1.2),
        (0.62, 1.26),
        (1.2, 1.32),
        (1.28, 1.18),
    ] {
        r.on_front(glass, (x + wx, x + wx + 0.05), (0.86, height), WEED);
    }
    for (fx, fz, colour) in [
        (0.3, 1.3, (250, 140, 50)),
        (0.8, 1.36, (250, 220, 80)),
        (1.0, 1.24, (250, 110, 120)),
    ] {
        r.on_front(glass, (x + fx, x + fx + 0.14), (fz, fz + 0.06), colour);
        let tail = (x + fx + 0.14, x + fx + 0.18);
        r.on_front(glass, tail, (fz - 0.01, fz + 0.07), dark(colour));
    }
    for (bx, bz) in [(0.5, 1.2), (0.52, 1.3), (0.49, 1.38)] {
        r.on_front(
            glass,
            (x + bx, x + bx + 0.04),
            (bz, bz + 0.04),
            light(WATER),
        );
    }
    r.on_front(
        glass,
        (x + 0.04, x + 1.36),
        (TANK_TOP - 0.03, TANK_TOP),
        p.frame,
    );
    for ex in [x, x + 1.36] {
        r.on_front(face, (ex, ex + 0.04), (DESK_TOP, TANK_TOP), p.frame);
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.5), (y0, y1), (0.0, DESK_TOP), dark(p.wood));
    let (d0, d1) = w.out(0.06, 0.44);
    r.on_front(y1, (d0, d1), (0.08, 0.7), p.wood);
    let glass = y1 - 0.04;
    w.block(
        r,
        (0.04, 0.46),
        (y0 + 0.04, glass),
        (DESK_TOP, TANK_TOP),
        WATER,
    );

    // Gravel, weed and a fish behind the near glass, and fish seen from above.
    let (w0, w1) = w.out(0.04, 0.46);
    r.on_front(glass, (w0, w1), (DESK_TOP, 0.88), GRAVEL);
    for (u, height) in [(0.08, 1.3), (0.34, 1.2)] {
        let (g0, g1) = w.out(u, u + 0.05);
        r.on_front(glass, (g0, g1), (0.86, height), WEED);
    }
    let (f0, f1) = w.out(0.16, 0.3);
    r.on_front(glass, (f0, f1), (1.2, 1.28), (250, 140, 50));
    for (fy, colour) in [(0.3, (250, 220, 80)), (0.85, (250, 110, 120))] {
        let (t0, t1) = w.out(0.18, 0.26);
        r.flat((t0, t1), (y0 + fy, y0 + fy + 0.16), TANK_TOP, colour);
    }
    r.on_front(glass, (w0, w1), (TANK_TOP - 0.03, TANK_TOP), p.frame);
}

const FISH: Rgb = (250, 140, 50);

/// Where the tank's watcher taps the glass, across and up, in tiles.
const TAP_U: f32 = -0.2;
const TAP_Z: f32 = 1.12;

/// A gesture at the fish tank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    TapGlass,
}

pub static PROP: Prop = Prop {
    name: "fish tank",
    size: (1.4, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.4, 0.5),
        draw: side,
    }),
    uses: USES,
};

const TAP_GLASS: gesture::Gesture = gesture::Gesture::new(
    "fish tank: tap glass",
    |m| shape(Gesture::TapGlass, m),
    |a, r, layer| draw(Gesture::TapGlass, a, r, layer),
);

pub const USES: Uses = prop(
    &[0.35, 1.05],
    &[
        Action::Solo(act(gesture::WATCH, 0.0, REACH_BACK)),
        Action::Solo(act(TAP_GLASS, 0.0, REACH_BACK)),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::TapGlass => Shape::other((m.back - [0.06, 0.01][m.f % 2], TAP_U, TAP_Z)),
    }
}

/// Draws a fish swimming up to the glass where it is tapped, behind the body.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    match (g, layer) {
        (Gesture::TapGlass, Layer::Behind) => {
            let u = TAP_U - [0.2, 0.12, 0.07, 0.05][a.f()];
            let z = TAP_Z - 0.03;
            let glass = (a.back() - 0.01, a.back());
            a.block(r, glass, (u - 0.07, u + 0.07), (z - 0.03, z + 0.03), FISH);
            let tail = (u - 0.11, u - 0.07);
            a.block(r, glass, tail, (z - 0.04, z + 0.04), dark(FISH));
        }
        (Gesture::TapGlass, Layer::Body | Layer::Front) => {}
    }
}
