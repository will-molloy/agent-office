//! Bunny ears on every agent's head.
//!
//! Each ear is a tall blade that widens in the middle, rounds off at the tip
//! and bends outwards as it rises. It is cream with a pink inside and a grey
//! edge, so it reads against a pale wall and a dark one. The ears stand on the
//! crown, so they fit any hair and a robot's casing. Seen from the front or
//! the back they stand either side of the head's middle. Seen from the side
//! they lean back, with the far ear behind the near one.

use crate::scene::avatar::headwear::Headwear;
use crate::scene::layout::Facing;
use crate::scene::raster::{P3, Raster, Rgb, dark};

const FUR: Rgb = (252, 248, 240);
const INSIDE: Rgb = (244, 150, 178);
const EDGE: Rgb = (140, 128, 150);

pub static BUNNY: Headwear = Headwear {
    name: "bunny-ears",
    draw,
};

/// How far an ear's middle stands from the head's middle, across the screen
/// from the front or the back, and front to back from the side, in tiles.
const APART: f32 = 0.085;
const DEPTH: f32 = 0.07;

/// How tall an ear is, and how far it sinks into the crown, in tiles.
const HEIGHT: f32 = 0.46;
const SINK: f32 = 0.02;

/// How far the tip bends from the base, across the screen, in tiles.
const BEND: f32 = 0.07;

/// The ear's outline from the base up: how far up it is as a share of
/// `HEIGHT`, and its half width there, in tiles.
const PROFILE: [(f32, f32); 6] = [
    (0.0, 0.05),
    (0.2, 0.058),
    (0.5, 0.062),
    (0.78, 0.052),
    (0.94, 0.032),
    (1.0, 0.012),
];

/// How wide the grey edge is round an ear, in tiles.
const RIM: f32 = 0.02;

/// How much of the ear's width its pink inside takes, and the part of its
/// height it spans.
const INNER: f32 = 0.45;
const INNER_SPAN: (f32, f32) = (0.12, 0.84);

/// One ear: where its base stands, the way it bends, and its colours.
#[derive(Clone, Copy)]
struct Ear {
    x: f32,
    y: f32,

    /// The sign of the bend across the screen.
    bend: f32,
    fur: Rgb,
    inside: Rgb,
}

fn draw(r: &mut Raster, facing: Facing, (x, y, crown): P3) {
    let ear = |x, y, bend, shade: fn(Rgb) -> Rgb| Ear {
        x,
        y,
        bend,
        fur: shade(FUR),
        inside: shade(INSIDE),
    };
    let same = |c: Rgb| c;
    let ears = match facing {
        Facing::Down | Facing::Up => [-1.0, 1.0].map(|side| ear(x + side * APART, y, side, same)),
        Facing::Left | Facing::Right => {
            let back = if facing == Facing::Left { 1.0 } else { -1.0 };
            [
                ear(x + back * 0.07, y - DEPTH, back, dark),
                ear(x - back * 0.02, y + DEPTH, back, same),
            ]
        }
    };
    for ear in ears {
        stand(r, ear, crown - SINK, facing != Facing::Up);
    }
}

/// Draws `ear` standing on `base`, with its pink inside when `inside` is set.
fn stand(r: &mut Raster, ear: Ear, base: f32, inside: bool) {
    let whole = Fill {
        grow: 0.0,
        share: 1.0,
        span: (0.0, 1.0),
    };
    blade(r, ear, base, Fill { grow: RIM, ..whole }, EDGE);
    blade(r, ear, base, whole, ear.fur);
    if inside {
        let inner = Fill {
            share: INNER,
            span: INNER_SPAN,
            ..whole
        };
        blade(r, ear, base, inner, ear.inside);
    }
}

/// Which part of an ear's outline to fill, and how far to grow it.
#[derive(Clone, Copy)]
struct Fill {
    /// How far the outline grows all round, in tiles.
    grow: f32,

    /// How much of the outline's half width is filled.
    share: f32,

    /// The part of the ear's height that is filled, as shares of it.
    span: (f32, f32),
}

/// Fills `fill`'s part of the ear's outline with `colour`.
fn blade(r: &mut Raster, ear: Ear, base: f32, fill: Fill, colour: Rgb) {
    let Fill {
        grow,
        share,
        span: (from, to),
    } = fill;
    let slice = |t: f32| {
        let mut width = PROFILE[0].1;
        for pair in PROFILE.windows(2) {
            let ((t0, w0), (t1, w1)) = (pair[0], pair[1]);
            if (t0..=t1).contains(&t) {
                width = w0 + (w1 - w0) * (t - t0) / (t1 - t0);
            }
        }
        let width = width * share.max(0.0) + grow;
        let middle = ear.x + ear.bend * BEND * t * t;
        (middle - width, middle + width, base + t * HEIGHT)
    };

    // Every profile point inside the span is a corner, so the sides bend where
    // the profile does.
    let mut ts = vec![from];
    ts.extend(PROFILE.iter().map(|p| p.0).filter(|&t| t > from && t < to));
    ts.push(to);
    for pair in ts.windows(2) {
        let (a, b) = (slice(pair[0]), slice(pair[1]));
        let bottom = if pair[0] == 0.0 { a.2 - grow } else { a.2 };
        let top = if pair[1] == 1.0 { b.2 + grow } else { b.2 };
        let y = ear.y;
        r.quad(
            [
                (b.0, y, top),
                (b.1, y, top),
                (a.1, y, bottom),
                (a.0, y, bottom),
            ],
            colour,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::scene::avatar::draw::Look;
    use crate::scene::avatar::headwear::sample::{found, looks, picture, what, worn};
    use crate::scene::theme::DEFAULT;

    fn bunnies() -> impl Iterator<Item = Look> {
        looks(&BUNNY)
    }

    #[test]
    fn ears_are_cream_with_a_grey_edge_and_a_pink_inside_that_the_back_hides() {
        let palette = [FUR, dark(FUR), INSIDE, dark(INSIDE), EDGE];
        for look in bunnies() {
            let colours: Vec<Rgb> = worn(&look).iter().map(|p| p.2).collect();
            let count = |c: Rgb| colours.iter().filter(|&&x| x == c).count();
            let what = what(&look);

            let odd: Vec<_> = colours.iter().filter(|c| !palette.contains(c)).collect();
            assert!(odd.is_empty(), "{what}: {odd:?}");
            assert!(count(FUR) >= 80, "{what}: {} fur pixels", count(FUR));
            assert!(count(EDGE) >= 60, "{what}: {} edge pixels", count(EDGE));
            let pink = count(INSIDE) + count(dark(INSIDE));
            match look.facing {
                Facing::Up => assert_eq!(pink, 0, "{what}"),
                _ => assert!(pink >= 40, "{what}: {pink} pink pixels"),
            }
        }
    }

    #[test]
    fn from_the_front_and_the_back_two_ears_stand_apart_and_from_the_side_the_far_one_shows() {
        for look in bunnies() {
            let pixels = worn(&look);
            let columns: BTreeSet<u32> = pixels.iter().map(|p| p.1).collect();
            let (first, last) = (*columns.first().unwrap(), *columns.last().unwrap());
            let what = what(&look);

            match look.facing {
                Facing::Down | Facing::Up => {
                    let gap = (first..=last).any(|c| !columns.contains(&c));
                    assert!(gap, "{what}: the ears touch");
                }
                Facing::Left | Facing::Right => {
                    let far = pixels.iter().filter(|p| p.2 == dark(FUR)).count();
                    assert!(far >= 25, "{what}: {far} pixels of the far ear");
                }
            }
        }
    }

    #[test]
    fn ears_stand_above_the_eyes_and_leave_them_showing() {
        let eyes = DEFAULT.palette.dark;
        for look in bunnies().filter(|l| l.facing != Facing::Up) {
            let bare = picture(&Look {
                headwear: None,
                ..look
            });
            let worn_picture = picture(&look);
            let top_eye = found(&bare, eyes).into_iter().map(|(y, _)| y).min();
            let lowest = worn(&look).iter().map(|p| p.0).max().unwrap();

            let what = what(&look);
            assert!(
                lowest < top_eye.unwrap(),
                "{what}: ears down to row {lowest}"
            );
            assert_eq!(found(&worn_picture, eyes), found(&bare, eyes), "{what}");
        }
    }
}
