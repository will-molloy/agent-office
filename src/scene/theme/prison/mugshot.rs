//! A height chart to stand against, and measuring up against it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Uses, act, prop};

const CHART: Rgb = (214, 216, 204);
const TICK: Rgb = (46, 52, 60);
const BOARD: Rgb = (236, 234, 222);

pub static PROP: Prop = Prop {
    name: "prison: mugshot wall",
    size: (1.1, 0.25),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.6, 0.35),
        draw: side,
    }),
    uses: USES,
};

/// A chart with a ruler down it, a camera on a post to one side.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.7), (y, y + 0.06), (0.0, 1.55), dark(CHART));
    let face = y + 0.06;
    r.on_front(face, (x + 0.04, x + 0.66), (0.04, 1.51), CHART);
    for i in 0..15 {
        let z = 0.1 + i as f32 * 0.095;
        let long = if i % 5 == 0 { 0.26 } else { 0.12 };
        r.on_front(face, (x + 0.08, x + 0.08 + long), (z, z + 0.015), TICK);
    }
    r.on_front(face, (x + 0.5, x + 0.62), (0.04, 1.51), TICK);

    // The camera on its post, with a flash.
    r.cuboid(
        (x + 0.9, x + 0.96),
        (y + 0.1, y + 0.16),
        (0.0, 1.0),
        p.metal,
    );
    r.cuboid(
        (x + 0.8, x + 1.08),
        (y + 0.06, y + 0.22),
        (1.0, 1.22),
        p.dark,
    );
    r.on_front(y + 0.22, (x + 0.88, x + 1.0), (1.05, 1.17), p.screen);
    r.on_front(y + 0.22, (x + 0.82, x + 0.86), (1.16, 1.2), p.lit);
}

/// The chart from its end with the camera post in front of it.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let y0 = w.foot.y0;
    w.block(r, (0.0, 0.06), (y0, y0 + 0.4), (0.0, 1.55), dark(CHART));
    w.block(r, (0.18, 0.24), (y0 + 0.46, y0 + 0.52), (0.0, 1.0), p.metal);
    w.block(r, (0.1, 0.32), (y0 + 0.38, y0 + 0.6), (1.0, 1.22), p.dark);
    let (e0, e1) = w.out(0.1, 0.32);
    r.on_front(y0 + 0.6, (e0 + 0.03, e1 - 0.03), (1.05, 1.17), p.screen);
    let (c0, c1) = w.out(0.0, 0.06);
    for i in 0..8 {
        let z = 0.1 + i as f32 * 0.18;
        r.on_front(y0 + 0.4, (c0, c1), (z, z + 0.04), TICK);
    }
}

const MEASURE: gesture::Gesture =
    gesture::Gesture::new("prison: measure height", measure_shape, measure_draw);

const USES: Uses = prop(&[0.35], &[Action::Solo(act(MEASURE, 0.0, 0.35))]);

/// A flat hand on the head, sliding the bar down to meet it.
fn measure_shape(m: &Moment) -> Shape {
    let (rise, slide) = ([0.0, 0.02, 0.0, 0.03][m.f], [0.0, 0.02, 0.04, 0.02][m.f]);
    Shape {
        head: [0.0, 0.0, 0.03, 0.0][m.f],
        ..Shape::one((0.04 + slide, 0.12, m.neck + 0.22 + rise))
    }
}

/// The bar between the head and the chart.
fn measure_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, u, z) = a.hand();
    a.block(
        r,
        (f, a.back() + 0.04),
        (u - 0.1, u + 0.1),
        (z, z + 0.025),
        BOARD,
    );
}
