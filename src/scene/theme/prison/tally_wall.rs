//! A wall of chalked tally marks, and scratching another.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Uses, act, prop};

const SLATE: Rgb = (56, 64, 66);
const CHALK: Rgb = (226, 226, 214);

pub static PROP: Prop = Prop {
    name: "prison: tally wall",
    size: (1.8, 0.2),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.3),
        draw: side,
    }),
    uses: USES,
};

/// A slate panel scored with groups of five, four strokes and a slash.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 1.8), (y, y + 0.08), (0.45, 1.55), p.frame);
    let face = y + 0.08;
    r.on_front(face, (x + 0.05, x + 1.75), (0.5, 1.5), SLATE);
    for row in 0..3 {
        let z = 0.62 + row as f32 * 0.3;
        for group in 0..4 {
            if row == 2 && group > 1 {
                break;
            }
            let gx = x + 0.12 + group as f32 * 0.42;
            for bar in 0..4 {
                let bx = gx + bar as f32 * 0.07;
                r.on_front(face, (bx, bx + 0.02), (z, z + 0.2), CHALK);
            }
            let slash = r.projection.project((gx - 0.02, face, z + 0.04));
            let end = r.projection.project((gx + 0.3, face, z + 0.17));
            let width = (r.projection.scale.px() * 0.5).round().max(1.0) as i64;
            r.line(slash, end, width, CHALK);
        }
    }
    r.cuboid(
        (x + 0.05, x + 1.75),
        (y, y + 0.12),
        (0.42, 0.45),
        dark(p.frame),
    );
}

/// The slab from its end, a ledge of chalk under it.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y0 + 0.8);
    w.block(r, (0.0, 0.1), (y0, y1), (0.45, 1.55), p.frame);
    w.block(r, (0.0, 0.3), (y0, y1), (0.42, 0.47), dark(p.frame));
    w.block(r, (0.1, 0.16), (y0 + 0.1, y0 + 0.4), (0.47, 0.5), CHALK);
    let (e0, e1) = w.out(0.0, 0.1);
    for bar in 0..4 {
        let z = 0.62 + bar as f32 * 0.22;
        r.on_front(y1, (e0, e1), (z, z + 0.12), SLATE);
    }
}

const SCRATCH: gesture::Gesture =
    gesture::Gesture::new("prison: scratch tally", scratch_shape, scratch_draw);

const USES: Uses = prop(&[0.45, 1.3], &[Action::Solo(act(SCRATCH, 0.0, 0.3))]);

fn scratch_shape(m: &Moment) -> Shape {
    let stroke = [0.0, 0.05, 0.09, 0.0][m.f];
    let lift = [1.0, 0.94, 0.88, 0.96][m.f];
    let reach = [m.back - 0.08, m.back, m.back, m.back - 0.1][m.f];
    Shape::one((reach, 0.1 + stroke, lift)).leaning((0.02, 0.0))
}

/// The marks chalked so far, one more on each frame.
fn scratch_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (back, f) = (a.back(), a.f());
    let face = back + 0.03;
    for bar in 0..=f.min(3) {
        let u = 0.0 + bar as f32 * 0.05;
        a.block(r, (face - 0.01, face), (u, u + 0.015), (0.84, 1.0), CHALK);
    }
}
