//! A gumball machine, which idle agents crank for a sweet.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::pink::art::{
    BUTTER, CHARCOAL, GLASS, GOLD, HOT, LAVENDER, MINT, PLUM, SKY, WHITE,
};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const CRANK: Gesture = Gesture::new("pink: crank gumball machine", crank_shape, crank_draw);

pub static PROP: Prop = Prop {
    name: "pink: gumball machine",
    size: (1.1, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.1, 0.5),
        draw: side,
    }),
    uses: prop(&[0.8], &[Action::Solo(act(CRANK, 0.0, REACH_BACK))]),
};

const GUM: [Rgb; 5] = [HOT, BUTTER, MINT, LAVENDER, SKY];

/// A jar of sweets on a stool, from its back-left corner on `u` and `v` axes
/// given as the box it fills.
fn jar(r: &mut Raster, (x0, x1): (f32, f32), (y0, y1): (f32, f32)) {
    r.cuboid((x0, x1), (y0, y1), (0.0, 0.46), GOLD);
    r.cuboid(
        (x0 + 0.02, x1 - 0.02),
        (y0 + 0.02, y1 - 0.02),
        (0.46, 0.76),
        GLASS,
    );
    let face = y1 - 0.02;
    for k in 0..6 {
        let gx = x0 + 0.04 + 0.05 * (k % 3) as f32;
        let gz = 0.5 + 0.08 * (k / 3) as f32;
        r.on_front(face, (gx, gx + 0.045), (gz, gz + 0.06), GUM[(k + 2) % 5]);
    }
    r.cuboid(
        (x0 + 0.04, x1 - 0.04),
        (y0 + 0.04, y1 - 0.04),
        (0.76, 0.8),
        HOT,
    );
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    jar(r, (x + 0.88, x + 1.06), (y + 0.15, y + 0.35));
    let x = x + 0.05;
    let (mx, face) = (x + 0.3, y + 0.5);
    r.cuboid((x + 0.1, x + 0.5), (y + 0.1, y + 0.4), (0.0, 0.1), PLUM);
    r.cuboid((x + 0.16, x + 0.44), (y + 0.16, y + 0.34), (0.1, 0.62), HOT);
    r.on_front(y + 0.34, (x + 0.2, x + 0.4), (0.4, 0.5), dark(HOT));
    r.cuboid(
        (x + 0.24, x + 0.36),
        (y + 0.34, y + 0.38),
        (0.45, 0.48),
        GOLD,
    );
    r.cuboid((x + 0.2, x + 0.4), (y + 0.2, y + 0.32), (0.62, 0.7), PLUM);
    r.cuboid(
        (x + 0.06, x + 0.54),
        (y + 0.06, y + 0.44),
        (0.7, 1.2),
        GLASS,
    );
    r.cuboid(
        (x + 0.16, x + 0.44),
        (y + 0.12, y + 0.38),
        (1.2, 1.28),
        GLASS,
    );
    for k in 0..14 {
        let (gx, gz) = (
            x + 0.12 + 0.07 * (k % 6) as f32,
            0.74 + 0.08 * (k / 6) as f32,
        );
        r.on_front(y + 0.44, (gx, gx + 0.06), (gz, gz + 0.07), GUM[k % 5]);
    }
    r.cuboid((x + 0.2, x + 0.4), (y + 0.16, y + 0.34), (1.28, 1.33), HOT);
    r.cuboid(
        (x + 0.26, x + 0.34),
        (y + 0.2, y + 0.3),
        (1.33, 1.38),
        light(HOT),
    );
    r.on_front(face - 0.1, (mx - 0.07, mx + 0.07), (0.2, 0.34), CHARCOAL);
    r.on_front(face - 0.1, (mx - 0.05, mx + 0.05), (0.22, 0.32), WHITE);
}

fn side(r: &mut Raster, w: Against) {
    let y0 = w.foot.y0;
    let mid = y0 + 0.3;
    let (a, b) = w.out(0.15, 0.35);
    jar(r, (a.min(b), a.max(b)), (y0 + 0.82, y0 + 1.0));
    w.block(r, (0.05, 0.45), (mid - 0.2, mid + 0.2), (0.0, 0.1), PLUM);
    w.block(r, (0.1, 0.4), (mid - 0.14, mid + 0.14), (0.1, 0.62), HOT);
    w.block(r, (0.13, 0.37), (mid - 0.14, mid + 0.14), (0.62, 0.7), PLUM);
    w.block(r, (0.05, 0.45), (mid - 0.24, mid + 0.24), (0.7, 1.2), GLASS);
    w.block(
        r,
        (0.12, 0.38),
        (mid - 0.14, mid + 0.14),
        (1.2, 1.28),
        GLASS,
    );
    for k in 0..8 {
        let (u, gz) = (0.1 + 0.07 * (k % 4) as f32, 0.74 + 0.1 * (k / 4) as f32);
        let (a, b) = w.out(u, u + 0.06);
        r.on_front(
            mid + 0.24,
            (a.min(b), a.max(b)),
            (gz, gz + 0.07),
            GUM[k % 5],
        );
    }
    w.block(r, (0.14, 0.36), (mid - 0.12, mid + 0.12), (1.28, 1.38), HOT);
}

fn crank_shape(m: &Moment) -> Shape {
    let (u, z) = [(-0.35, 0.4), (-0.42, 0.34), (-0.49, 0.4), (-0.42, 0.46)][m.f];
    Shape::one((m.back + 0.02, u, z)).leaning((0.04, 0.04))
}

/// The gumball dropping to the chute, and in the agent's hand at the end.
fn crank_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, u, z) = a.hand();
    if a.f() == 3 {
        a.card(r, (f + 0.02, u), (0.06, 0.06), (z, z + 0.06), HOT);
    }
}
