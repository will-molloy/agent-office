//! A bank of steel lockers, and rummaging in one.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

const DOOR: Rgb = (96, 120, 134);
const TAG: Rgb = (230, 228, 210);

pub static PROP: Prop = Prop {
    name: "prison: lockers",
    size: (1.5, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.5, 0.5),
        draw: side,
    }),
    uses: USES,
};

/// Three tall lockers, each with vents, a number tag and a padlock hasp.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for i in 0..3 {
        let lx = x + i as f32 * 0.5;
        r.cuboid((lx, lx + 0.5), (y, y + 0.5), (0.0, 1.5), DOOR);
        let face = y + 0.5;
        r.on_front(face, (lx, lx + 0.02), (0.0, 1.5), dark(DOOR));
        r.on_front(face, (lx + 0.48, lx + 0.5), (0.0, 1.5), dark(DOOR));
        for slot in 0..3 {
            let z = 1.2 + slot as f32 * 0.06;
            r.on_front(face, (lx + 0.12, lx + 0.38), (z, z + 0.025), dark(DOOR));
        }
        r.on_front(face, (lx + 0.18, lx + 0.32), (1.0, 1.1), TAG);
        r.on_front(face, (lx + 0.2, lx + 0.3), (0.62, 0.78), light(p.metal));
        r.on_front(face, (lx + 0.24, lx + 0.26), (0.6, 0.64), p.dark);
        r.on_front(face, (lx + 0.1, lx + 0.4), (0.06, 0.1), dark(DOOR));
    }
}

fn side(r: &mut Raster, w: Against) {
    let y0 = w.foot.y0;
    w.block(r, (0.0, 0.5), (y0, y0 + 0.5), (0.0, 1.5), DOOR);
    let (e0, e1) = w.out(0.0, 0.5);
    r.on_front(y0 + 0.5, (e0 + 0.03, e1 - 0.03), (0.04, 1.46), dark(DOOR));
    r.on_front(y0 + 0.5, (e0 + 0.12, e1 - 0.12), (0.7, 0.74), light(DOOR));
    w.block(
        r,
        (0.46, 0.5),
        (y0 + 0.04, y0 + 0.46),
        (1.46, 1.5),
        dark(DOOR),
    );
}

const RUMMAGE: gesture::Gesture =
    gesture::Gesture::new("prison: rummage locker", rummage_shape, rummage_draw);

const USES: Uses = prop(
    &[0.25, 0.75, 1.25],
    &[Action::Solo(act(RUMMAGE, 0.0, REACH_BACK + 0.15))],
);

fn rummage_shape(m: &Moment) -> Shape {
    let inside = m.back - 0.04;
    match m.f {
        0 => Shape::other((m.back - 0.1, -0.18, 0.7)),
        1 => Shape::both([(inside, 0.08, 1.0), (0.08, -0.2, 0.7)]),
        2 => Shape::both([(inside, 0.12, 0.9), (0.08, -0.2, 0.7)]).leaning((0.03, 0.0)),
        _ => Shape::both([(0.2, 0.1, 0.78), (0.08, -0.2, 0.7)]),
    }
}

/// The door swung open on the right, held out by the hand on its edge.
fn rummage_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (f, back) = (a.f(), a.back());
    let (open, hinge) = ([0.0, 0.2, 0.34, 0.2][f], 0.24);
    if f == 0 {
        return;
    }
    let p = r.palette;
    a.block(
        r,
        (back, back + open),
        (hinge, hinge + 0.02),
        (0.0, 1.5),
        light(DOOR),
    );
    a.block(
        r,
        (back, back + 0.01),
        (-0.24, hinge),
        (0.06, 1.46),
        dark(p.dark),
    );
    a.block(r, (back, back + 0.02), (-0.18, -0.02), (1.06, 1.24), TAG);
}
