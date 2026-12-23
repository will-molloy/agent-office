//! An Idle room vending machine, from the front and side on, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

const VENDING_GLASS: Rgb = (36, 44, 64);
const VENDING: Rgb = (60, 100, 180);

/// A vending machine: snacks on shelves behind its glass, a keypad at its
/// right, and the tray along the bottom.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.6;
    r.cuboid((x, x + 0.9), (y, face), (0.0, SHARED_Z), VENDING);
    r.on_front(face, (x + 0.06, x + 0.64), (0.45, 1.52), VENDING_GLASS);
    let snacks = [
        (240, 190, 60),
        (230, 80, 70),
        (120, 210, 110),
        (250, 140, 60),
        (150, 110, 220),
    ];
    for row in 0..4 {
        let z = 0.52 + row as f32 * 0.25;
        r.on_front(face, (x + 0.08, x + 0.62), (z - 0.03, z), p.metal);
        for col in 0..3 {
            let sx = x + 0.11 + col as f32 * 0.17;
            let colour = snacks[(row * 3 + col) % snacks.len()];
            r.on_front(face, (sx, sx + 0.12), (z, z + 0.15), colour);
        }
    }
    r.on_front(face, (x + 0.08, x + 0.2), (0.6, 1.5), light(VENDING_GLASS));
    r.on_front(face, (x + 0.68, x + 0.84), (0.95, 1.3), dark(VENDING));
    r.on_front(face, (x + 0.7, x + 0.82), (1.22, 1.28), p.on);
    for row in 0..3 {
        for col in 0..2 {
            let (bx, bz) = (x + 0.71 + col as f32 * 0.06, 1.0 + row as f32 * 0.07);
            r.on_front(face, (bx, bx + 0.04), (bz, bz + 0.04), light(p.metal));
        }
    }
    r.on_front(face, (x + 0.08, x + 0.82), (0.1, 0.32), p.dark);
    r.on_front(face, (x + 0.1, x + 0.8), (0.27, 0.32), dark(VENDING));
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.6), (y0, y1), (0.0, SHARED_Z), VENDING);
    let (e0, e1) = w.out(0.06, 0.54);
    r.on_front(y1, (e0, e1), (0.1, 1.5), light(VENDING));
    r.on_front(y1, (e0, e1), (1.2, 1.36), (230, 80, 70));
    r.on_front(y1, (e0, e1), (1.26, 1.3), p.paper);
    let glass = (y0 + 0.06, y0 + 0.64);
    w.block(r, (0.6, 0.62), glass, (0.45, 1.52), VENDING_GLASS);
    let keypad = (y0 + 0.68, y0 + 0.84);
    w.block(r, (0.6, 0.65), keypad, (0.95, 1.3), dark(VENDING));
    w.block(r, (0.65, 0.66), (y0 + 0.7, y0 + 0.82), (1.22, 1.28), p.on);
    w.block(r, (0.6, 0.67), (y0 + 0.08, y0 + 0.82), (0.1, 0.32), p.dark);
}

const SNACK: Rgb = (240, 190, 60);
const WRAPPER: Rgb = (210, 60, 60);

/// Where the keypad and tray are across from the machine's user, in tiles.
const KEYPAD_U: f32 = 0.15;
const TRAY_U: f32 = -0.24;

/// How far the machine's user kneels and leans in to take its snack, in tiles.
const SNACK_CROUCH: f32 = 0.22;
const SNACK_LEAN: f32 = 0.04;

/// A gesture at the vending machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    BuySnack,
}

pub static PROP: Prop = Prop {
    name: "vending machine",
    size: (0.9, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.6),
        draw: side,
    }),
    uses: USES,
};

const BUY_SNACK: gesture::Gesture = gesture::Gesture::new(
    "vending machine: buy snack",
    |m| shape(Gesture::BuySnack, m),
    |a, r, layer| draw(Gesture::BuySnack, a, r, layer),
);

pub const USES: Uses = prop(&[0.6], &[Action::Solo(act(BUY_SNACK, 0.0, REACH_BACK))]);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match (g, m.f) {
        (Gesture::BuySnack, f @ (0 | 1)) => Shape::one((m.back - [0.04, 0.01][f], KEYPAD_U, 1.1)),
        (Gesture::BuySnack, f) => {
            let reach = m.back - SNACK_LEAN;
            let tray = [
                (reach - 0.03, TRAY_U, 0.24),
                (reach - 0.16, TRAY_U + 0.02, 0.36),
            ];
            Shape {
                crouch: SNACK_CROUCH,
                ..Shape::other(tray[f - 2]).leaning((SNACK_LEAN, 0.0))
            }
        }
    }
}

/// Draws the lit key `g` presses and the snack it takes that belong in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand, back) = (a.f(), a.hand(), a.back());
    let p = r.palette;
    match (g, layer) {
        (Gesture::BuySnack, Layer::Behind) if f == 1 => {
            let keys = (KEYPAD_U - 0.03, KEYPAD_U + 0.03);
            a.block(r, (back - 0.01, back), keys, (1.08, 1.13), p.lit);
        }
        (Gesture::BuySnack, Layer::Body) if f == 3 => {
            let (sf, su, sz) = a.shape.hands[1].unwrap_or(hand);
            a.card(r, (sf, su), (0.12, 0.04), (sz - 0.04, sz + 0.1), SNACK);
            a.card(r, (sf, su), (0.13, 0.05), (sz + 0.02, sz + 0.04), WRAPPER);
        }
        _ => {}
    }
}
