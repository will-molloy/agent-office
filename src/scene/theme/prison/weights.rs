//! A weight bench with a loaded barbell on uprights, big round plates and a
//! few dumbbells, and lifting from it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Uses, act, prop};

const IRON: Rgb = (44, 46, 52);
const PLATE: Rgb = (58, 62, 72);
const RED: Rgb = (176, 52, 44);
const BAR: Rgb = (170, 174, 180);

/// The bar's height, and how far out from the wall its front is.
const BAR_Z: f32 = 0.98;
const BAR_FRONT: f32 = 0.46;

pub static PROP: Prop = Prop {
    name: "prison: weight bench",
    size: (2.4, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.55),
        draw: side,
    }),
    uses: USES,
};

/// A disc facing the viewer, `rz` tall and as wide on screen, on the plane `y`.
fn disc(r: &mut Raster, (cx, y, cz): (f32, f32, f32), rz: f32, c: Rgb) {
    let rx = rz * 0.75;
    let points: Vec<(f32, f32)> = (0..20)
        .map(|i| {
            let a = i as f32 / 20.0 * std::f32::consts::TAU;
            r.projection
                .project((cx + rx * a.cos(), y, cz + rz * a.sin()))
        })
        .collect();
    r.polygon(&points, c);
}

/// Uprights holding a barbell with a plate at each end, a padded bench beside
/// them, and two big round plates leaning on the wall with dumbbells below.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for px in [x + 0.2, x + 0.9] {
        r.cuboid((px, px + 0.06), (y + 0.3, y + 0.5), (0.0, 1.1), p.metal);
        r.cuboid(
            (px - 0.04, px + 0.1),
            (y + 0.3, y + 0.5),
            (0.0, 0.04),
            p.dark,
        );
    }
    let bar = (BAR_Z - 0.05, BAR_Z + 0.05);
    r.cuboid((x, x + 1.1), (y + 0.37, y + BAR_FRONT), bar, light(BAR));
    r.on_front(
        y + BAR_FRONT,
        (x, x + 1.1),
        (BAR_Z - 0.05, BAR_Z),
        dark(BAR),
    );
    for (a, b) in [(0.0, 0.1), (0.1, 0.18), (0.92, 1.0), (1.0, 1.1)] {
        let big = if b - a > 0.09 { 0.52 } else { 0.4 };
        let zs = (BAR_Z - big, BAR_Z + big);
        r.cuboid((x + a, x + b), (y + 0.3, y + BAR_FRONT + 0.02), zs, PLATE);
    }

    // The bench, a red pad on a steel frame.
    for lx in [x + 1.2, x + 1.82] {
        r.cuboid((lx, lx + 0.08), (y + 0.2, y + 0.4), (0.0, 0.3), p.metal);
    }
    r.cuboid((x + 1.15, x + 1.95), (y + 0.16, y + 0.46), (0.3, 0.42), RED);
    r.on_front(y + 0.46, (x + 1.15, x + 1.95), (0.3, 0.34), dark(RED));

    // Round plates leaning on the wall and dumbbells on the floor below.
    let wall = y + 0.06;
    for (cx, cz, rad) in [(x + 2.06, 0.62, 0.46), (x + 2.3, 0.42, 0.38)] {
        disc(r, (cx, wall, cz), rad, dark(PLATE));
        disc(r, (cx, wall + 0.01, cz), rad * 0.9, PLATE);
        disc(r, (cx, wall + 0.02, cz), rad * 0.28, light(BAR));
        disc(r, (cx, wall + 0.03, cz), rad * 0.12, IRON);
    }
    for i in 0..3 {
        let dx = x + 2.0 + i as f32 * 0.14;
        let dy = y + 0.3 + i as f32 * 0.04;
        r.cuboid((dx, dx + 0.12), (dy, dy + 0.05), (0.0, 0.1), PLATE);
        r.cuboid((dx, dx + 0.12), (dy + 0.1, dy + 0.15), (0.0, 0.1), PLATE);
        r.cuboid(
            (dx + 0.04, dx + 0.08),
            (dy + 0.05, dy + 0.1),
            (0.04, 0.06),
            IRON,
        );
    }
}

/// The uprights, bar and plate from the end, with the bench pad in front.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let y0 = w.foot.y0;
    for y in [y0 + 0.04, y0 + 0.5] {
        w.block(r, (0.1, 0.16), (y, y + 0.06), (0.0, 1.1), p.metal);
    }
    w.block(
        r,
        (0.0, 0.34),
        (y0 + 0.1, y0 + 0.5),
        (BAR_Z - 0.02, BAR_Z + 0.02),
        BAR,
    );
    let (e0, e1) = w.out(0.06, 0.2);
    r.on_front(y0 + 0.5, (e0, e1), (BAR_Z - 0.5, BAR_Z + 0.5), PLATE);
    w.block(r, (0.3, 0.55), (y0 + 0.58, y0 + 0.98), (0.0, 0.3), p.metal);
    w.block(r, (0.26, 0.55), (y0 + 0.54, y0 + 1.0), (0.3, 0.42), RED);
}

const LIFT: gesture::Gesture = gesture::Gesture::bare("prison: lift barbell", lift_shape);

const CURL: gesture::Gesture =
    gesture::Gesture::new("prison: curl dumbbell", curl_shape, curl_draw);

const USES: Uses = prop(
    &[0.55],
    &[
        Action::Solo(act(LIFT, 0.0, 0.3)),
        Action::Solo(act(CURL, 0.0, 0.5)),
    ],
);

/// A crouch to the bar and a pull up, both hands on it.
fn lift_shape(m: &Moment) -> Shape {
    let at = m.back - 0.08;
    let (crouch, up) = [(0.12, 0.0), (0.2, 0.0), (0.06, 0.0), (0.0, 0.0)][m.f];
    Shape {
        crouch,
        ..Shape::both([(at, 0.17, BAR_Z + up), (at, -0.17, BAR_Z + up)])
    }
}

/// The dumbbell hand rises from the hip to the shoulder and back.
fn curl_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.12, 0.58), (0.2, 0.84), (0.2, m.neck - 0.1), (0.18, 0.84)][m.f];
    Shape::one((f, 0.22, z))
}

fn curl_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, u, z) = a.hand();
    a.block(
        r,
        (f - 0.03, f + 0.03),
        (u - 0.1, u + 0.1),
        (z - 0.02, z + 0.02),
        IRON,
    );
    for end in [u - 0.12, u + 0.08] {
        a.block(
            r,
            (f - 0.06, f + 0.06),
            (end, end + 0.04),
            (z - 0.06, z + 0.06),
            PLATE,
        );
    }
}
