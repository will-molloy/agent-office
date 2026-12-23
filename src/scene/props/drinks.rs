//! A water cooler and coffee machine, and what agents do at them.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::layout::{Drink, Facing};
use crate::scene::raster::{Raster, Rgb, light};
use crate::scene::uses::{Action, Play, Uses, act};

const WATER: Rgb = (150, 205, 240);

/// A water cooler with its back-left corner at `(x, y)`.
pub fn cooler(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.5), (y, y + 0.5), (0.0, 0.85), p.paper);
    r.on_front(y + 0.5, (x + 0.08, x + 0.42), (0.1, 0.5), light(p.metal));
    for (tx, tap) in [(x + 0.13, (90, 140, 230)), (x + 0.3, (220, 70, 60))] {
        r.on_front(y + 0.5, (tx, tx + 0.07), (0.62, 0.72), tap);
    }
    r.cuboid((x + 0.1, x + 0.4), (y + 0.1, y + 0.4), (0.85, 1.35), WATER);
    let cap = (110, 170, 220);
    r.cuboid(
        (x + 0.18, x + 0.32),
        (y + 0.18, y + 0.32),
        (1.35, 1.42),
        cap,
    );
    r.on_front(y + 0.4, (x + 0.14, x + 0.2), (0.95, 1.28), light(p.glass));
}

/// A coffee machine on a counter, with its back-left corner at `(x, y)`.
pub fn coffee(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.7), (y, y + 0.55), (0.0, 0.8), p.wood);
    r.cuboid(
        (x + 0.1, x + 0.6),
        (y + 0.05, y + 0.45),
        (0.8, 1.45),
        p.dark,
    );
    r.on_front(y + 0.45, (x + 0.18, x + 0.52), (1.2, 1.35), (90, 200, 230));
    r.on_front(y + 0.45, (x + 0.26, x + 0.44), (0.86, 1.0), p.paper);
    let lid = (210, 70, 60);
    r.cuboid(
        (x + 0.08, x + 0.62),
        (y + 0.03, y + 0.47),
        (1.45, 1.52),
        lid,
    );
}

const PLASTIC: Rgb = (90, 150, 220);
const BREW: Rgb = (110, 70, 40);

/// How far a drinks machine's user stands from it, in tiles.
const DRINKS_BACK: f32 = 0.2;

/// How far an agent filling a cup or pouring coffee leans in, in tiles.
const FILL_LEAN: f32 = 0.06;

/// A gesture at a drinks machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    FillCup,
    PourCoffee,
}

const SIPPING: &[Action] = &[Action::Solo(act(gesture::SIP, 0.0, DRINKS_BACK))];

pub const FILL_CUP: gesture::Gesture = gesture::Gesture::new(
    "drinks: fill cup",
    |m| shape(Gesture::FillCup, m),
    |a, r, layer| draw(Gesture::FillCup, a, r, layer),
);

const POUR_COFFEE: gesture::Gesture = gesture::Gesture::new(
    "drinks: pour coffee",
    |m| shape(Gesture::PourCoffee, m),
    |a, r, layer| draw(Gesture::PourCoffee, a, r, layer),
);

/// A drinks machine's uses: `first` on arrival, then sipping now and then.
const fn uses(first: gesture::Gesture) -> Uses {
    Uses {
        stops: &[],
        actions: SIPPING,
        pair_every: 1,
        play: Play::Sometimes {
            rest: None,
            first: Some(first),
        },
    }
}

/// The water cooler's uses, and the coffee machine's.
pub const COOLER: Uses = uses(FILL_CUP);
pub const COFFEE: Uses = uses(POUR_COFFEE);

/// Where a cup stands under the water cooler's cold tap, for its user facing
/// `facing` `back` tiles from the cooler. The tap is on the cooler's left.
fn under_tap(facing: Facing, back: f32) -> (f32, f32) {
    let along = if facing == Facing::Left { 0.335 } else { 0.165 };
    (back + along, -0.06)
}

/// Where a cup stands under the coffee machine's spout, `back` tiles from it.
fn under_spout(back: f32) -> (f32, f32) {
    (back + 0.35, -0.12)
}

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::FillCup => {
            let (cf, cu) = under_tap(m.facing, m.back - FILL_LEAN);
            Shape::one((cf - 0.07, cu + 0.03, 0.46)).leaning((FILL_LEAN, 0.06))
        }
        Gesture::PourCoffee => {
            let (sf, su) = under_spout(m.back - FILL_LEAN);
            match m.f {
                1 | 2 => Shape::one((sf - 0.08, su + 0.02, 0.9)).leaning((FILL_LEAN, 0.02)),
                0 => Shape::one((m.back + 0.06, -0.08, 1.12)),
                _ => Shape::one((0.2, 0.08, 0.84)),
            }
        }
    }
}

/// Draws what `g` holds that belongs in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let (f, back) = (a.f(), a.back());
    let p = r.palette;
    match g {
        Gesture::FillCup => {
            // A cup held under the cooler's cold tap, filling over the loop.
            let (cf, cu) = under_tap(a.facing, back - FILL_LEAN);
            let (z0, z1) = (0.36, 0.52);
            a.card(r, (cf, cu), (0.13, 0.08), (z0, z1), PLASTIC);
            let (x, y, _) = a.at(cf, cu, 0.0);
            let level = z0 + 0.04 * (f + 1) as f32;
            r.on_front(y + 0.041, (x - 0.045, x + 0.045), (z0 + 0.02, level), WATER);
            if matches!(f, 1 | 2) {
                a.card(r, (cf, cu), (0.03, 0.03), (z1, 0.62), WATER);
            }
        }
        Gesture::PourCoffee => {
            let hand = a.hand();
            let (sf, su) = under_spout(back - FILL_LEAN);
            match f {
                1 | 2 => {
                    // The cup under the spout, with coffee running into it.
                    a.cup(r, (sf, su, 0.86), Drink::Coffee);
                    a.card(r, (sf, su), (0.03, 0.03), (0.98, 1.02), BREW);
                }
                3 => {
                    a.cup(r, (hand.0 + 0.05, hand.1, hand.2 - 0.04), Drink::Coffee);
                    for (df, dz) in [(0.04, 0.16), (0.08, 0.24)] {
                        let z = hand.2 + dz;
                        let steam = (hand.0 + df, hand.1);
                        a.card(r, steam, (0.03, 0.03), (z, z + 0.04), p.paper);
                    }
                }
                _ => {}
            }
        }
    }
}
