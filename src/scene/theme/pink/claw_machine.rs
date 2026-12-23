//! A claw machine full of plush toys, which idle agents play.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::pink::art::{
    BLUSH, BUTTER, CHARCOAL, CREAM, GLASS, HOT, LAVENDER, MINT, TEAL, WHITE,
};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act};

const PLAY: Gesture = Gesture::new("pink: play claw machine", play_shape, play_draw);

pub static PROP: Prop = Prop {
    name: "pink: claw machine",
    size: (0.9, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.6),
        draw: side,
    }),
    uses: Uses {
        stops: &[0.35],
        actions: &[Action::Solo(act(PLAY, 0.0, REACH_BACK))],
        pair_every: 1,
        play: Play::Always,
    },
};

const CONSOLE_Z: f32 = 0.82;

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.6;
    r.cuboid((x, x + 0.9), (y, face), (0.0, CONSOLE_Z), TEAL);
    r.on_front(face, (x + 0.06, x + 0.84), (0.08, 0.7), dark(TEAL));
    r.cuboid((x, x + 0.9), (y, face - 0.14), (CONSOLE_Z, SHARED_Z), TEAL);
    let glass = face - 0.14;
    r.on_front(
        glass,
        (x + 0.07, x + 0.83),
        (CONSOLE_Z + 0.07, SHARED_Z - 0.1),
        GLASS,
    );
    r.on_front(glass, (x + 0.07, x + 0.83), (SHARED_Z - 0.1, SHARED_Z), HOT);
    r.on_front(
        glass,
        (x + 0.07, x + 0.83),
        (CONSOLE_Z + 0.07, CONSOLE_Z + 0.3),
        dark(BLUSH),
    );
    for (k, px) in [0.15, 0.32, 0.5, 0.67].into_iter().enumerate() {
        plush(r, glass, x + px, CONSOLE_Z + 0.07, k);
    }
    r.cuboid(
        (x + 0.4, x + 0.5),
        (y + 0.2, y + 0.3),
        (1.38, 1.42),
        CHARCOAL,
    );
    r.on_front(glass, (x + 0.44, x + 0.46), (1.18, 1.4), CHARCOAL);
    r.on_front(glass, (x + 0.4, x + 0.5), (1.1, 1.18), WHITE);
    r.cuboid(
        (x + 0.08, x + 0.82),
        (face - 0.14, face),
        (CONSOLE_Z - 0.06, CONSOLE_Z),
        BUTTER,
    );
    r.cuboid(
        (x + 0.2, x + 0.26),
        (face - 0.1, face - 0.04),
        (CONSOLE_Z, CONSOLE_Z + 0.12),
        CHARCOAL,
    );
    r.cuboid(
        (x + 0.18, x + 0.28),
        (face - 0.12, face - 0.02),
        (CONSOLE_Z + 0.12, CONSOLE_Z + 0.18),
        HOT,
    );
    r.cuboid(
        (x + 0.5, x + 0.58),
        (face - 0.1, face - 0.02),
        (CONSOLE_Z, CONSOLE_Z + 0.04),
        LAVENDER,
    );
    r.cuboid(
        (x + 0.62, x + 0.7),
        (face - 0.1, face - 0.02),
        (CONSOLE_Z, CONSOLE_Z + 0.04),
        MINT,
    );
    r.on_front(face, (x + 0.3, x + 0.6), (0.18, 0.3), BUTTER);
}

/// A plush toy standing on `z` at `x` on the plane `y`.
fn plush(r: &mut Raster, y: f32, x: f32, z: f32, k: usize) {
    let colour = [HOT, CREAM, LAVENDER, BUTTER][k % 4];
    r.on_front(y, (x - 0.07, x + 0.07), (z, z + 0.14), colour);
    r.on_front(y, (x - 0.05, x + 0.05), (z + 0.14, z + 0.24), light(colour));
    r.on_front(y, (x - 0.06, x - 0.03), (z + 0.24, z + 0.29), colour);
    r.on_front(y, (x + 0.03, x + 0.06), (z + 0.24, z + 0.29), colour);
    r.on_front(y, (x - 0.03, x - 0.02), (z + 0.17, z + 0.19), CHARCOAL);
    r.on_front(y, (x + 0.02, x + 0.03), (z + 0.17, z + 0.19), CHARCOAL);
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.6), (y0, y1), (0.0, CONSOLE_Z), TEAL);
    w.block(r, (0.0, 0.46), (y0, y1), (CONSOLE_Z, SHARED_Z), TEAL);
    let (g0, g1) = w.out(0.06, 0.4);
    r.on_front(
        y1,
        (g0.min(g1), g0.max(g1)),
        (CONSOLE_Z + 0.08, SHARED_Z - 0.1),
        GLASS,
    );
    w.block(
        r,
        (0.46, 0.6),
        (y0 + 0.06, y1 - 0.06),
        (CONSOLE_Z - 0.06, CONSOLE_Z),
        BUTTER,
    );
    w.block(r, (0.0, 0.46), (y0, y1), (SHARED_Z - 0.1, SHARED_Z), HOT);
}

fn play_shape(m: &Moment) -> Shape {
    let (u, z) = [(0.1, 0.9), (0.14, 0.9), (0.1, 0.9), (0.06, 0.9)][m.f];
    let button = (m.back - 0.04, -0.12, 0.92 - 0.04 * (m.f == 3) as u8 as f32);
    Shape::both([(m.back - 0.06, u, z), button])
}

/// Claw dropping into the box: the cable lengthens over the loop.
fn play_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let drop = [0.0, 0.1, 0.2, 0.1][a.f()];
    let (x, y, _) = a.at(a.back() + 0.14, -0.1, 0.0);
    r.on_front(y - 0.14, (x - 0.01, x + 0.01), (1.3 - drop, 1.4), CHARCOAL);
    r.on_front(
        y - 0.14,
        (x - 0.05, x + 0.05),
        (1.26 - drop, 1.3 - drop),
        WHITE,
    );
}
