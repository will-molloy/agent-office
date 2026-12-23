//! A pastel server tower with cat ears and heart lights, which dev agents reset.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::pink::art::{BLUSH, CHARCOAL, CREAM, HOT, MINT, PLUM, TEAL, WHITE};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const RESET: Gesture = Gesture::new("pink: reset server", reset_shape, reset_draw);

pub static PROP: Prop = Prop {
    name: "pink: server tower",
    size: (0.8, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.6),
        draw: side,
    }),
    uses: prop(&[0.4], &[Action::Solo(act(RESET, 0.0, REACH_BACK))]),
};

/// How high the button an agent presses is.
const BUTTON_Z: f32 = 1.0;

fn ears(r: &mut Raster, x0: f32, x1: f32, y: (f32, f32), top: f32) {
    for (a, b) in [(x0 + 0.06, x0 + 0.24), (x1 - 0.24, x1 - 0.06)] {
        r.cuboid((a, b), y, (top, top + 0.1), CHARCOAL);
        r.cuboid((a + 0.04, b - 0.04), y, (top + 0.1, top + 0.18), CHARCOAL);
    }
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.6;
    r.cuboid((x, x + 0.8), (y, face), (0.0, 1.4), MINT);
    ears(r, x, x + 0.8, (y + 0.1, face - 0.1), 1.4);
    r.on_front(face, (x + 0.05, x + 0.75), (0.08, 1.34), dark(MINT));
    for k in 0..4usize {
        let z = 0.14 + k as f32 * 0.19;
        r.on_front(face, (x + 0.09, x + 0.71), (z, z + 0.15), CREAM);
        r.on_front(face, (x + 0.13, x + 0.45), (z + 0.05, z + 0.1), light(MINT));
        let lamp = if k.is_multiple_of(2) { HOT } else { BLUSH };
        r.on_front(face, (x + 0.56, x + 0.6), (z + 0.05, z + 0.1), lamp);
        r.on_front(face, (x + 0.62, x + 0.66), (z + 0.05, z + 0.1), TEAL);
    }
    r.on_front(
        face,
        (x + 0.34, x + 0.46),
        (BUTTON_Z - 0.06, BUTTON_Z + 0.06),
        PLUM,
    );
    r.on_front(
        face,
        (x + 0.37, x + 0.43),
        (BUTTON_Z - 0.03, BUTTON_Z + 0.03),
        HOT,
    );
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.8), (y0, y1), (0.0, 1.4), MINT);
    let (x0, x1) = w.out(0.1, 0.7);
    r.on_front(y1, (x0, x1), (0.08, 1.34), dark(MINT));
    for k in 0..4usize {
        let z = 0.14 + k as f32 * 0.19;
        let (a, b) = w.out(0.14, 0.66);
        r.on_front(y1, (a, b), (z, z + 0.15), CREAM);
    }
    let (a, b) = w.out(0.0, 0.8);
    ears(r, a, b, (y0 + 0.12, y1 - 0.12), 1.4);
}

fn reset_shape(m: &Moment) -> Shape {
    let z = [BUTTON_Z + 0.1, BUTTON_Z, BUTTON_Z, BUTTON_Z + 0.1][m.f];
    let push = if m.f == 1 || m.f == 2 { 0.02 } else { 0.0 };
    Shape::one((m.back + 0.03 - push, 0.0, z))
}

/// The lamps flashing after the press.
fn reset_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let face = a.back() + 0.0;
    for k in 0..4usize {
        let z = 0.14 + k as f32 * 0.19;
        let lit = (a.f() + k).is_multiple_of(2);
        let colour = if lit { WHITE } else { HOT };
        a.block(
            r,
            (face - 0.01, face),
            (0.16, 0.2),
            (z + 0.05, z + 0.1),
            colour,
        );
    }
}
