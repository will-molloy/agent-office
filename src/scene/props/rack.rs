//! A Dev room server rack, from the front and side on, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{P3, Raster, Rgb};
use crate::scene::uses::{Action, Uses, act, prop};

const AMBER: Rgb = (250, 180, 60);
const UNIT: Rgb = (70, 74, 90);

/// A rack unit's status light: every third amber, the rest `on`.
fn led(unit: usize, on: Rgb) -> Rgb {
    if unit.is_multiple_of(3) { AMBER } else { on }
}

/// A server rack of six units, each with a status light.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.8), (y, y + 0.7), (0.0, SHARED_Z), p.dark);
    for unit in 0..6 {
        let z = 0.2 + unit as f32 * 0.22;
        r.on_front(y + 0.7, (x + 0.08, x + 0.72), (z, z + 0.14), UNIT);
        r.on_front(
            y + 0.7,
            (x + 0.56, x + 0.64),
            (z + 0.03, z + 0.1),
            led(unit, p.on),
        );
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.7), (y0, y1), (0.0, SHARED_Z), p.dark);
    let (v0, v1) = w.out(0.1, 0.6);
    for unit in 0..6 {
        let z = 0.25 + unit as f32 * 0.22;
        r.on_front(y1, (v0, v1), (z, z + 0.05), UNIT);
    }
    let (t0, t1) = w.out(0.15, 0.55);
    r.flat((t0, t1), (y0 + 0.1, y1 - 0.1), SHARED_Z, UNIT);
    for unit in 0..6 {
        let z = 0.2 + unit as f32 * 0.22;
        w.block(
            r,
            (0.7, 0.75),
            (y1 - 0.2, y1 - 0.14),
            (z, z + 0.08),
            led(unit, p.on),
        );
    }
}

const CABLE: Rgb = (236, 196, 52);

/// A gesture at the server rack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    CheckLights,
    Cable,
}

pub static PROP: Prop = Prop {
    name: "rack",
    size: (0.8, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.7),
        draw: side,
    }),
    uses: USES,
};

const CHECK_LIGHTS: gesture::Gesture = gesture::Gesture::new(
    "rack: check lights",
    |m| shape(Gesture::CheckLights, m),
    |a, r, layer| draw(Gesture::CheckLights, a, r, layer),
);

const TIDY_CABLE: gesture::Gesture = gesture::Gesture::new(
    "rack: cable",
    |m| shape(Gesture::Cable, m),
    |a, r, layer| draw(Gesture::Cable, a, r, layer),
);

pub const USES: Uses = prop(
    &[0.4],
    &[
        Action::Solo(act(CHECK_LIGHTS, -0.1, 0.4)),
        Action::Solo(act(TIDY_CABLE, -0.1, 0.4)),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let f = m.f;
    match g {
        Gesture::CheckLights => Shape::one((0.34, 0.3, [0.9, 1.12, 1.34, 1.12][f])),
        Gesture::Cable => Shape::one([(0.32, 0.2, 0.9), (0.2, 0.22, 0.86)][f / 2]),
    }
}

/// Draws what `g` holds or uses that belongs in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand, back) = (a.f(), a.hand(), a.back());
    let p = r.palette;
    match (g, layer) {
        (Gesture::CheckLights, Layer::Behind) if !a.side() => door(a, r, back),
        (Gesture::CheckLights, Layer::Front) if matches!(f, 1 | 3) => {
            let zs = (hand.2 + 0.04, hand.2 + 0.09);
            a.card(r, (hand.0 + 0.04, hand.1), (0.05, 0.05), zs, p.on);
        }
        (Gesture::Cable, Layer::Body) => {
            let plug = (hand.0 + 0.05, hand.1, hand.2);
            let zs = (plug.2 - 0.03, plug.2 + 0.03);
            a.card(r, (plug.0, plug.1), (0.06, 0.06), zs, CABLE);
            let low = (back - 0.2, 0.33, 0.4);
            a.rod(r, (hand.0 - 0.02, hand.1, hand.2 - 0.03), low, 0.02, CABLE);
            a.rod(r, low, (back - 0.26, 0.31, 0.02), 0.02, CABLE);
            if f >= 2 {
                let zs = (plug.2 - 0.01, plug.2 + 0.01);
                a.card(r, (plug.0 + 0.04, plug.1), (0.03, 0.03), zs, p.metal);
            }
        }
        _ => {}
    }
}

/// The rack's door, swung open on its left hinge, `back` tiles in front of `a`.
fn door(a: &Actor, r: &mut Raster, back: f32) {
    let metal = r.palette.metal;
    let hinge = (back, a.across() - 0.4);
    let free = (back - 0.65, hinge.1 - 0.46);
    let corner = |(f, u): (f32, f32), z: f32| a.at(f, u, z);
    let quad = |r: &mut Raster, (p, q): ((f32, f32), (f32, f32)), (z0, z1), c| {
        let corners = [corner(p, z1), corner(q, z1), corner(q, z0), corner(p, z0)];
        r.quad(corners, c);
    };
    quad(r, (hinge, free), (0.05, 1.55), (60, 64, 80));
    let lerp = |t: f32| {
        (
            hinge.0 + (free.0 - hinge.0) * t,
            hinge.1 + (free.1 - hinge.1) * t,
        )
    };
    quad(r, (lerp(0.12), lerp(0.88)), (0.15, 1.45), (84, 88, 108));
    for t in [0.3, 0.5, 0.7] {
        let (p, q) = (corner(lerp(t), 0.0), corner(lerp(t + 0.06), 0.0));
        let at = |(x, y, _): P3, z| (x, y, z);
        let slot = [at(p, 1.35), at(q, 1.35), at(q, 0.25), at(p, 0.25)];
        r.quad(slot, (70, 74, 92));
    }
    let handle = ((lerp(0.86).0, lerp(0.9).0), (lerp(0.9).1, lerp(0.86).1));
    a.block(r, handle.0, handle.1, (0.7, 0.9), metal);
}
