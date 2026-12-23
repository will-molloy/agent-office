//! A straw training dummy on a post, in a bucket helm.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, IRON, LEATHER, SPARK, STEEL, STRAW, glint};
use crate::scene::theme::dungeon::sword;
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "dungeon: training dummy",
    size: (0.8, 0.6),
    origin: Origin::Centre,
    front: draw,
    side: Some(SideView {
        size: (0.6, 0.8),
        draw: side,
    }),
    uses: USES,
};

fn side(r: &mut Raster, w: Against) {
    let t = w.foot;
    draw(r, ((t.x0 + t.x1) / 2.0, (t.y0 + t.y1) / 2.0));
}

fn draw(r: &mut Raster, (cx, cy): (f32, f32)) {
    let wood = r.palette.wood;
    r.cuboid(
        (cx - 0.3, cx + 0.3),
        (cy - 0.06, cy + 0.06),
        (0.0, 0.06),
        dark(wood),
    );
    r.cuboid(
        (cx - 0.06, cx + 0.06),
        (cy - 0.2, cy + 0.2),
        (0.0, 0.06),
        dark(wood),
    );
    r.cuboid(
        (cx - 0.04, cx + 0.04),
        (cy - 0.04, cy + 0.04),
        (0.06, 1.1),
        wood,
    );
    // The sacking trunk with a rope belt, and the arm bar.
    r.cuboid(
        (cx - 0.2, cx + 0.2),
        (cy - 0.12, cy + 0.12),
        (0.5, 1.08),
        STRAW,
    );
    r.on_front(cy + 0.12, (cx - 0.2, cx - 0.14), (0.5, 1.08), light(STRAW));
    r.on_front(cy + 0.12, (cx - 0.2, cx + 0.2), (0.62, 0.68), LEATHER);
    r.cuboid(
        (cx - 0.4, cx + 0.4),
        (cy - 0.05, cy + 0.05),
        (0.88, 0.98),
        dark(STRAW),
    );
    for sx in [cx - 0.4, cx + 0.34] {
        r.cuboid((sx, sx + 0.06), (cy - 0.06, cy + 0.06), (0.84, 1.02), STRAW);
    }
    r.cuboid(
        (cx - 0.13, cx + 0.13),
        (cy - 0.1, cy + 0.1),
        (1.08, 1.3),
        STRAW,
    );
    // A bucket helm and a painted target on the chest.
    r.cuboid(
        (cx - 0.15, cx + 0.15),
        (cy - 0.12, cy + 0.12),
        (1.2, 1.38),
        STEEL,
    );
    r.on_front(cy + 0.12, (cx - 0.1, cx + 0.1), (1.24, 1.27), dark(IRON));
    r.on_front(
        cy + 0.13,
        (cx - 0.1, cx + 0.1),
        (0.7, 0.96),
        (240, 236, 220),
    );
    r.on_front(cy + 0.135, (cx - 0.065, cx + 0.065), (0.75, 0.91), CLOTH);
    r.on_front(
        cy + 0.14,
        (cx - 0.025, cx + 0.025),
        (0.8, 0.86),
        (240, 236, 220),
    );
}

const STRIKE: Gesture = Gesture::new("dungeon: strike dummy", strike_shape, strike_draw);
const THRUST: Gesture = Gesture::new("dungeon: thrust at dummy", thrust_shape, thrust_draw);

const USES: Uses = prop(
    &[0.4],
    &[
        Action::Solo(act(STRIKE, 0.0, 0.6)),
        Action::Solo(act(THRUST, 0.0, 0.6)),
    ],
);

fn strike_stance(m: &Moment) -> ((f32, f32, f32), f32) {
    let b = m.back;
    [
        ((b - 0.5, 0.14, 1.15), 130.0),
        ((b - 0.3, 0.12, 1.1), 40.0),
        ((b - 0.1, 0.12, 0.9), -20.0),
        ((b - 0.3, 0.14, 0.9), 50.0),
    ][m.f]
}

fn strike_shape(m: &Moment) -> Shape {
    Shape::one(strike_stance(m).0).leaning(if m.f == 2 { (0.1, 0.06) } else { (0.0, 0.0) })
}

fn strike_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let m = Moment {
        f: a.f(),
        facing: a.facing,
        neck: a.neck,
        back: a.back(),
        across: a.across(),
    };
    let (hand, angle) = strike_stance(&m);
    let (sin, cos) = angle.to_radians().sin_cos();
    sword::draw(a, r, hand, (hand.0 + 0.7 * cos, hand.1, hand.2 + 0.7 * sin));
    if a.f() == 2 {
        glint(r, a.at(hand.0 + 0.55, hand.1, 0.78), 0.03, SPARK);
    }
}

fn thrust_stance(m: &Moment) -> ((f32, f32, f32), f32) {
    let b = m.back;
    [
        ((b - 0.5, 0.14, 0.95), 5.0),
        ((b - 0.45, 0.14, 0.95), 5.0),
        ((b - 0.2, 0.12, 0.95), 0.0),
        ((b - 0.4, 0.14, 0.95), 5.0),
    ][m.f]
}

fn thrust_shape(m: &Moment) -> Shape {
    Shape::one(thrust_stance(m).0).leaning(if m.f == 2 { (0.1, 0.03) } else { (0.0, 0.0) })
}

fn thrust_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let m = Moment {
            f: a.f(),
            facing: a.facing,
            neck: a.neck,
            back: a.back(),
            across: a.across(),
        };
        let (hand, angle) = thrust_stance(&m);
        let (sin, cos) = angle.to_radians().sin_cos();
        sword::draw(a, r, hand, (hand.0 + 0.7 * cos, hand.1, hand.2 + 0.7 * sin));
    }
}
