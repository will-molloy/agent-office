//! A wall of camera monitors, and checking the feeds.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, ONLOOKER_BACK, Uses, act, prop};

const FEEDS: [Rgb; 4] = [
    (70, 132, 104),
    (84, 116, 134),
    (112, 128, 88),
    (98, 104, 120),
];

pub static PROP: Prop = Prop {
    name: "prison: camera wall",
    size: (1.8, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.4),
        draw: side,
    }),
    uses: USES,
};

/// A steel rack of six monitors, each showing a grey corridor or a yard, with
/// a figure crossing in some.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 1.8), (y, y + 0.4), (0.0, 0.5), p.metal);
    r.on_front(y + 0.4, (x + 0.06, x + 1.74), (0.08, 0.44), dark(p.metal));
    for k in 0..6 {
        let x0 = x + 0.12 + (k % 3) as f32 * 0.56;
        let z0 = if k < 3 { 0.5 } else { 1.04 };
        r.cuboid((x0, x0 + 0.52), (y + 0.06, y + 0.3), (z0, z0 + 0.5), p.dark);
        let feed = FEEDS[k % 4];
        r.on_front(
            y + 0.3,
            (x0 + 0.04, x0 + 0.48),
            (z0 + 0.04, z0 + 0.46),
            feed,
        );
        r.on_front(
            y + 0.3,
            (x0 + 0.04, x0 + 0.48),
            (z0 + 0.04, z0 + 0.14),
            dark(feed),
        );
        if k % 2 == 0 {
            let fx = x0 + 0.14 + (k as f32 * 0.05) % 0.2;
            r.on_front(y + 0.3, (fx, fx + 0.05), (z0 + 0.14, z0 + 0.3), p.dark);
        }
        r.on_front(
            y + 0.3,
            (x0 + 0.46, x0 + 0.48),
            (z0 + 0.42, z0 + 0.44),
            p.on,
        );
    }
}

fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y0 + 0.8);
    w.block(r, (0.0, 0.4), (y0, y1), (0.0, 0.5), p.metal);
    for z0 in [0.5, 1.04] {
        w.block(
            r,
            (0.06, 0.3),
            (y0 + 0.06, y1 - 0.06),
            (z0, z0 + 0.5),
            p.dark,
        );
    }
    let (e0, e1) = w.out(0.0, 0.4);
    r.on_front(y1, (e0 + 0.03, e1 - 0.03), (0.08, 0.44), dark(p.metal));
    let (f0, f1) = w.out(0.06, 0.3);
    r.on_front(y1 - 0.06, (f0, f1), (0.54, 1.0), dark(p.dark));
}

const CHECK: gesture::Gesture =
    gesture::Gesture::new("prison: check cameras", check_shape, check_draw);

const USES: Uses = prop(
    &[0.5, 1.3],
    &[
        Action::Solo(act(CHECK, 0.0, ONLOOKER_BACK - 0.5)),
        Action::Solo(act(gesture::WATCH, 0.0, ONLOOKER_BACK)),
    ],
);

/// A finger taps through the channels while the head follows the monitors.
fn check_shape(m: &Moment) -> Shape {
    let (tap, across) = ([0.0, 0.05, 0.0, 0.0][m.f], [0.0, 0.0, 0.06, 0.06][m.f]);
    Shape {
        head: [0.0, 0.03, -0.03, 0.0][m.f],
        ..Shape::one((m.back - 0.1 + tap, 0.18 + across, 0.62))
    }
}

/// A lit key under the finger.
fn check_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let p = r.palette;
    let (_, u, _) = a.hand();
    a.block(
        r,
        (a.back() - 0.05, a.back()),
        (u - 0.04, u + 0.04),
        (0.5, 0.54),
        p.lit,
    );
}
