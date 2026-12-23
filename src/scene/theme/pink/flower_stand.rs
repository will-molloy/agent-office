//! A tiered stand of flowers, which agents stop to smell.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::pink::art::{BLUSH, HOT, LAVENDER, LEAF, SKY, WHITE, bloom};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

/// The wooden steps.
const STEP: (u8, u8, u8) = (178, 118, 84);

const SMELL: Gesture = Gesture::new("pink: smell flowers", smell_shape, smell_draw);

pub static PROP: Prop = Prop {
    name: "pink: flower stand",
    size: (0.95, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.55),
        draw: side,
    }),
    uses: prop(&[0.45], &[Action::Solo(act(SMELL, 0.0, REACH_BACK))]),
};

const PETALS: [(u8, u8, u8); 4] = [HOT, WHITE, LAVENDER, BLUSH];

/// A tin bucket of leaves and flowers, `lift` tall, standing on `z`, its
/// middle at `(x, y)`.
fn bucket(r: &mut Raster, (x, y): (f32, f32), z: f32, lift: f32, k: usize) {
    r.cuboid((x - 0.1, x + 0.1), (y - 0.08, y + 0.08), (z, z + 0.18), SKY);
    r.cuboid(
        (x - 0.11, x + 0.11),
        (y - 0.09, y + 0.09),
        (z + 0.15, z + 0.19),
        light(SKY),
    );
    r.on_front(y + 0.09, (x - 0.08, x - 0.05), (z + 0.03, z + 0.14), WHITE);
    r.cuboid(
        (x - 0.08, x + 0.08),
        (y - 0.07, y + 0.07),
        (z + 0.19, z + 0.3 + lift),
        LEAF,
    );
    for (i, dx) in [-0.06, 0.0, 0.06].into_iter().enumerate() {
        let up = z + 0.36 + lift + if i == 1 { 0.07 } else { 0.0 };
        bloom(r, y + 0.08, (x + dx, up), PETALS[(k + i) % PETALS.len()]);
    }
}

/// How high each step stands and how deep it reaches, from the wall out, and
/// how tall its flowers grow.
const STEPS: [(f32, f32, f32); 3] = [(0.8, 0.18, 0.2), (0.52, 0.36, 0.1), (0.24, 0.54, 0.0)];

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    for (k, &(z, reach, lift)) in STEPS.iter().enumerate() {
        r.cuboid((x, x + 0.95), (y, y + reach), (0.0, z), STEP);
        r.on_front(y + reach, (x + 0.02, x + 0.93), (z - 0.03, z), dark(STEP));
        for (i, px) in [0.2, 0.48, 0.76].into_iter().enumerate() {
            bucket(r, (x + px, y + reach - 0.1), z, lift, k + i);
        }
    }
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let mid = (y0 + y1) / 2.0;
    for (k, &(z, reach, lift)) in STEPS.iter().enumerate().rev() {
        w.block(
            r,
            (reach - 0.18, reach),
            (mid - 0.45, mid + 0.45),
            (0.0, z),
            STEP,
        );
        let (a, b) = w.out(reach - 0.18, reach);
        let u = (a + b) / 2.0;
        for (i, dy) in [-0.28, 0.0, 0.28].into_iter().enumerate() {
            bucket(r, (u, mid + dy), z, lift, k + i);
        }
    }
}

fn smell_shape(m: &Moment) -> Shape {
    let up = [0.0, 0.1, 0.1, 0.04][m.f];
    Shape::one((m.back + 0.02, 0.06, 1.0 + up)).leaning((0.08, 0.04))
}

/// The flower the agent holds to its nose.
fn smell_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let (f, u, z) = a.hand();
    let (x, y, _) = a.at(f, u, 0.0);
    r.cuboid(
        (x - 0.01, x + 0.01),
        (y - 0.01, y + 0.01),
        (z - 0.12, z),
        LEAF,
    );
    bloom(r, y + 0.02, (x, z + 0.02), HOT);
}
