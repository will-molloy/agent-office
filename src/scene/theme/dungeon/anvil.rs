//! An anvil on an oak stump, with a glowing bar and a hammer.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::dungeon::art::{EMBER, IRON, SPARK, STEEL, glint};
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "dungeon: anvil",
    size: (1.0, 0.6),
    origin: Origin::Centre,
    front: draw,
    side: Some(SideView {
        size: (0.6, 1.0),
        draw: side,
    }),
    uses: USES,
};

fn side(r: &mut Raster, w: Against) {
    let t = w.foot;
    draw(r, ((t.x0 + t.x1) / 2.0, (t.y0 + t.y1) / 2.0));
}

/// An anvil with its middle at `(cx, cy)`, its horn to the right.
fn draw(r: &mut Raster, (cx, cy): (f32, f32)) {
    let wood = r.palette.wood;
    let k = 1.3;
    let mut bx = |xs: (f32, f32), ys: (f32, f32), zs: (f32, f32), c| {
        let at = |v: (f32, f32), o: f32| (o + v.0 * k, o + v.1 * k);
        r.cuboid(at(xs, cx), at(ys, cy), (zs.0 * k, zs.1 * k), c);
    };
    bx((-0.27, 0.27), (-0.22, 0.22), (0.0, 0.04), dark(wood));
    bx((-0.25, 0.25), (-0.2, 0.2), (0.04, 0.4), wood);
    bx((-0.22, 0.22), (-0.15, 0.15), (0.4, 0.48), dark(IRON));
    bx((-0.12, 0.12), (-0.12, 0.12), (0.48, 0.56), IRON);
    bx((-0.3, 0.2), (-0.16, 0.16), (0.56, 0.7), IRON);
    bx((0.2, 0.3), (-0.1, 0.1), (0.62, 0.7), IRON);
    bx((0.3, 0.36), (-0.05, 0.05), (0.66, 0.7), IRON);
    bx((-0.3, 0.2), (0.15, 0.16), (0.66, 0.7), light(STEEL));
    bx((-0.2, 0.1), (-0.03, 0.03), (0.7, 0.73), EMBER);
    bx((-0.14, 0.02), (-0.02, 0.02), (0.72, 0.73), SPARK);
}

const HAMMER: Gesture = Gesture::new("dungeon: hammer", hammer_shape, hammer_draw);
const INSPECT: Gesture = Gesture::new("dungeon: inspect bar", inspect_shape, inspect_draw);

const USES: Uses = prop(
    &[0.45],
    &[
        Action::Solo(act(HAMMER, 0.0, 0.55)),
        Action::Solo(act(INSPECT, 0.0, 0.55)),
    ],
);

/// The hammer is raised, held, brought down on the bar, and bounces up.
fn hammer_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.2, 1.2), (0.2, 1.3), (0.42, 0.76), (0.3, 0.98)][m.f];
    Shape::one((m.back - 0.2 + f, 0.1, z)).leaning(if m.f == 2 { (0.1, 0.1) } else { (0.02, 0.0) })
}

fn hammer_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let h = a.hand();
    a.rod(
        r,
        (h.0 - 0.05, h.1, h.2 - 0.04),
        (h.0 + 0.1, h.1, h.2 + 0.12),
        0.018,
        r.palette.wood,
    );
    a.card(
        r,
        (h.0 + 0.12, h.1),
        (0.12, 0.06),
        (h.2 + 0.1, h.2 + 0.19),
        IRON,
    );
    if a.f() == 2 {
        let (sf, sz) = (h.0 + 0.06, h.2 - 0.05);
        glint(r, a.at(sf, h.1, sz + 0.1), 0.03, SPARK);
        for (df, dz) in [(-0.1, 0.08), (0.1, 0.1), (0.0, 0.16)] {
            a.card(
                r,
                (sf + df, h.1),
                (0.03, 0.03),
                (sz + dz, sz + dz + 0.03),
                EMBER,
            );
        }
    }
}

fn inspect_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.3, 0.9), (0.2, 1.1), (0.15, 1.25), (0.2, 1.1)][m.f];
    Shape::one((m.back - 0.2 + f, 0.1, z)).leaning((0.04, 0.0))
}

fn inspect_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.card(r, (h.0 + 0.1, h.1), (0.2, 0.025), (h.2, h.2 + 0.03), EMBER);
    }
}
