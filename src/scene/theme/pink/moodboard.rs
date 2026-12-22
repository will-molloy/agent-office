//! A string of polaroids pegged to the wall, which design agents pin to.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::Raster;
use crate::scene::theme::pink::art::{
    BLUSH, BUTTER, CREAM, GOLD, HOT, LAVENDER, LEAF, MINT, SKY, WHITE, coloured,
};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

const PIN: Gesture = Gesture::new("pink: pin polaroid", pin_shape, pin_draw);

pub static PROP: Prop = Prop {
    name: "pink: polaroid wall",
    size: (1.6, 0.1),
    origin: Origin::Corner,
    front,
    side: None,
    uses: prop(&[0.8], &[Action::Solo(act(PIN, 0.0, REACH_BACK))]),
};

/// Pictures: a sunny field, a heart, a sky with a cloud.
const SCENES: [&[&str]; 3] = [
    &["SSSSS", "SSYSS", "GGGGG", "GGGGG"],
    &["PPPPP", "PHPHP", "PHHHP", "PPHPP"],
    &["BBBBB", "BWWBB", "BBBBB", "LLLLL"],
];

fn picture(r: &mut Raster, y: f32, (x, z): (f32, f32), k: usize) {
    r.on_front(y, (x, x + 0.34), (z - 0.4, z), WHITE);
    let key = [
        ('S', SKY),
        ('Y', BUTTER),
        ('G', LEAF),
        ('P', BLUSH),
        ('H', HOT),
        ('B', LAVENDER),
        ('W', WHITE),
        ('L', MINT),
    ];
    coloured(r, y, (x + 0.045, z - 0.04), SCENES[k % 3], &key);
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.1;
    r.cuboid((x, x + 1.6), (y, face), (0.78, 1.5), CREAM);
    r.on_front(face, (x + 0.05, x + 1.55), (0.83, 1.45), BLUSH);
    r.on_front(face, (x + 0.05, x + 1.55), (1.3, 1.32), GOLD);
    for k in 0..4usize {
        let px = x + 0.1 + k as f32 * 0.38;
        let lift = if k.is_multiple_of(2) { 0.0 } else { 0.08 };
        picture(r, face, (px, 1.28 - lift), k);
        r.on_front(
            face,
            (px + 0.15, px + 0.19),
            (1.28 - lift, 1.34 - lift),
            GOLD,
        );
    }
}

fn pin_shape(m: &Moment) -> Shape {
    let z = [1.1, 1.2, 1.1, 1.0][m.f];
    Shape::one((m.back + 0.04, [0.0, 0.05, 0.1, 0.05][m.f], z))
}

/// The polaroid held up against the board.
fn pin_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (f, u, z) = a.hand();
    let (x, y, _) = a.at(f + 0.03, u, 0.0);
    picture(r, y, (x - 0.17, z + 0.3), 1);
}
