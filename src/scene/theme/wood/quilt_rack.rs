//! A rack of plaid blankets and patchwork quilts on log rails, and what
//! agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::Facing;
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::theme::wood::art::{
    BARK, BLUE, BRASS, CREAM, GREEN, PINE, RED, carried, plaid_front,
};
use crate::scene::uses::{Action, Uses, act, prop};

const MUSTARD: Rgb = (226, 164, 50);

pub static PROP: Prop = Prop {
    name: "wood: quilt rack",
    size: (1.4, 0.42),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.3, 0.42),
        draw: side,
    }),
    uses: USES,
};

/// The rails' heights.
const RAILS: [f32; 3] = [0.5, 1.0, 1.5];

/// Two log posts with three rails, and a plaid blanket, a patchwork quilt
/// and a blue blanket draped over them.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let (y0, y1) = (y + 0.12, y + 0.3);
    for px in [x, x + 1.32] {
        r.cuboid((px, px + 0.08), (y0, y1), (0.0, 1.62), BARK);
    }
    for z in RAILS {
        r.cuboid((x, x + 1.4), (y0 + 0.02, y1 - 0.02), (z, z + 0.06), PINE);
    }

    // The top blanket hangs over the top rail, the middle one over the middle rail.
    drape(r, y1 + 0.04, (x + 0.1, x + 0.66), (1.04, 1.52), RED);
    drape(r, y1 + 0.04, (x + 0.7, x + 1.3), (1.04, 1.52), GREEN);
    patchwork(r, y1 + 0.05, (x + 0.1, x + 0.7), (0.56, 1.0));
    drape(r, y1 + 0.04, (x + 0.74, x + 1.3), (0.56, 1.0), BLUE);

    // A basket of yarn on the floor.
    r.cuboid(
        (x + 0.2, x + 0.6),
        (y + 0.1, y + 0.36),
        (0.0, 0.34),
        (190, 140, 72),
    );
    for (i, c) in [RED, MUSTARD, CREAM].into_iter().enumerate() {
        let bx = x + 0.26 + i as f32 * 0.11;
        r.cuboid((bx, bx + 0.09), (y + 0.16, y + 0.28), (0.34, 0.43), c);
    }
}

/// A blanket in flannel hanging in front of its rail.
fn drape(r: &mut Raster, y: f32, (x0, x1): (f32, f32), zs: (f32, f32), colour: Rgb) {
    r.cuboid((x0, x1), (y - 0.04, y), (zs.0, zs.1), dark(colour));
    plaid_front(r, y + 0.001, (x0, x1), zs, 0.14, colour);
    r.on_front(y + 0.002, (x0, x1), (zs.0, zs.0 + 0.03), CREAM);
}

/// A quilt of nine patches in four colours.
fn patchwork(r: &mut Raster, y: f32, (x0, x1): (f32, f32), (z0, z1): (f32, f32)) {
    let colours = [RED, CREAM, BLUE, MUSTARD, GREEN];
    r.cuboid((x0, x1), (y - 0.04, y), (z0, z1), CREAM);
    let (w, h) = ((x1 - x0) / 4.0, (z1 - z0) / 3.0);
    for i in 0..4 {
        for j in 0..3 {
            let colour = colours[(i * 2 + j * 3) % colours.len()];
            let (px, pz) = (x0 + w * i as f32, z0 + h * j as f32);
            r.on_front(
                y + 0.001,
                (px + 0.01, px + w - 0.01),
                (pz + 0.01, pz + h - 0.01),
                colour,
            );
        }
    }
}

/// The rack end on, with its posts, the rails' ends and a quilt's edge.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for py in [y0 + 0.04, y1 - 0.12] {
        w.block(r, (0.12, 0.28), (py, py + 0.08), (0.0, 1.62), BARK);
    }
    for z in RAILS {
        w.block(r, (0.14, 0.26), (y0 + 0.04, y1 - 0.04), (z, z + 0.06), PINE);
    }
    for (z, c) in [(1.04, RED), (0.56, BLUE)] {
        w.block(r, (0.12, 0.3), (y0 + 0.1, y1 - 0.2), (z, z + 0.46), dark(c));
        let (a, b) = w.out(0.3, 0.3);
        r.on_front(y1 - 0.2, (a - 0.18, b), (z, z + 0.46), c);
    }
    w.block(
        r,
        (0.4, 0.64),
        (y0 + 0.2, y0 + 0.5),
        (0.0, 0.34),
        (190, 140, 72),
    );
    w.block(
        r,
        (0.46, 0.58),
        (y0 + 0.26, y0 + 0.44),
        (0.34, 0.43),
        MUSTARD,
    );
    let (a, b) = w.out(0.1, 0.3);
    r.on_front(y1 - 0.12, (a, b), (1.5, 1.52), BRASS);
}

const HOLD_UP: gesture::Gesture =
    gesture::Gesture::new("wood quilt rack: hold up", shape_hold, draw_cloth);

/// How far the rack's users stand from it, in tiles.
const BACK: f32 = 0.4;

pub const USES: Uses = prop(
    &[0.4, 1.0],
    &[
        Action::Solo(act(HOLD_UP, 0.0, BACK)),
        Action::Solo(act(gesture::WATCH, 0.0, BACK)),
    ],
);

/// A quilt held out by its top corners: at the rack, then lifted, shaken
/// out and lowered.
fn shape_hold(m: &Moment) -> Shape {
    let (f, z) = [(m.back - 0.1, 1.0), (0.2, 1.25), (0.22, 1.3), (0.2, 1.1)][m.f];
    Shape::both([(f, 0.17, z), (f, -0.17, z)])
}

fn draw_cloth(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != carried(a) {
        return;
    }
    let hand = a.hand();
    let (z1, z0) = (hand.2 + 0.02, hand.2 - 0.34 - 0.03 * (a.f() % 2) as f32);
    let colour = [RED, GREEN, BLUE, MUSTARD][a.f()];
    a.block(
        r,
        (hand.0, hand.0 + 0.04),
        (-0.2, 0.2),
        (z0, z1),
        dark(colour),
    );
    if matches!(a.facing, Facing::Up | Facing::Down) {
        let (x0, _, _) = a.at(hand.0, -0.2, 0.0);
        let (x1, _, _) = a.at(hand.0, 0.2, 0.0);
        let near = a
            .at(hand.0, 0.0, 0.0)
            .1
            .max(a.at(hand.0 + 0.04, 0.0, 0.0).1);
        plaid_front(
            r,
            near + 0.001,
            (x0.min(x1), x0.max(x1)),
            (z0, z1),
            0.1,
            colour,
        );
    }
}
