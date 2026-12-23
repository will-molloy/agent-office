//! A straw archery butt on a stand, ringed in paint, with arrows in it.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, STEEL, STRAW};
use crate::scene::uses::{Action, Uses, act, prop};

const BLUE: Rgb = (60, 110, 190);
const WHITE: Rgb = (238, 236, 224);

pub static PROP: Prop = Prop {
    name: "dungeon: archery butt",
    size: (1.0, 0.4),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    for lx in [x + 0.14, x + 0.78] {
        r.cuboid(
            (lx, lx + 0.08),
            (y + 0.14, y + 0.28),
            (0.0, 0.9),
            dark(wood),
        );
    }
    r.cuboid((x + 0.1, x + 0.9), (y + 0.1, y + 0.3), (0.25, 1.3), STRAW);
    r.on_front(y + 0.3, (x + 0.1, x + 0.16), (0.25, 1.3), light(STRAW));
    let (mx, face) = (x + 0.5, y + 0.31);
    for (half, colour) in [
        (0.36, WHITE),
        (0.29, dark(dark(WHITE))),
        (0.22, BLUE),
        (0.15, CLOTH),
        (0.07, GOLD),
    ] {
        r.on_front(
            face,
            (mx - half, mx + half),
            (0.78 - half, 0.78 + half),
            colour,
        );
    }
    for (ax, az) in [(0.04, 0.85), (-0.1, 0.72), (0.18, 0.6)] {
        r.cuboid(
            (mx + ax - 0.01, mx + ax + 0.01),
            (face, face + 0.12),
            (az - 0.01, az + 0.01),
            WHITE,
        );
        r.cuboid(
            (mx + ax - 0.025, mx + ax + 0.025),
            (face + 0.12, face + 0.14),
            (az - 0.025, az + 0.025),
            CLOTH,
        );
    }
}

const SHOOT: Gesture = Gesture::new("dungeon: shoot bow", shoot_shape, shoot_draw);

/// How far the archer stands to the side of the butt's middle, and how far
/// out from the butt's front, so the arrow crosses the picture at a slant.
const ACROSS: f32 = 0.5;
const RANGE: f32 = 1.2;

const USES: Uses = prop(&[0.5], &[Action::Solo(act(SHOOT, ACROSS, RANGE))]);

/// The archer's frame position of the butt's bullseye.
const TARGET: (f32, f32, f32) = (RANGE + 0.09, -ACROSS, 0.78);

/// Where the bow hand and the string hand are on each frame.
fn hands(f: usize) -> [(f32, f32, f32); 2] {
    [
        [(0.3, -0.05, 1.0), (0.12, 0.1, 0.95)],
        [(0.4, -0.05, 1.05), (0.0, 0.08, 1.05)],
        [(0.4, -0.05, 1.05), (0.12, 0.1, 1.0)],
        [(0.25, -0.05, 0.8), (0.12, 0.1, 0.85)],
    ][f]
}

fn shoot_shape(m: &Moment) -> Shape {
    Shape::both(hands(m.f))
}

fn along(p: (f32, f32, f32), q: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    (
        p.0 + (q.0 - p.0) * t,
        p.1 + (q.1 - p.1) * t,
        p.2 + (q.2 - p.2) * t,
    )
}

fn shoot_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front {
        return;
    }
    let f = a.f();
    let [bow, string] = hands(f);
    let bowood = (186, 128, 62);
    let cord = (230, 230, 220);

    // The bow: two curved limbs from the grip, with the string between the tips.
    let tips = [
        (bow.0 - 0.07, bow.1, bow.2 + 0.55),
        (bow.0 - 0.07, bow.1, bow.2 - 0.55),
    ];
    for (tip, sign) in tips.into_iter().zip([1.0, -1.0]) {
        let bend = (bow.0 + 0.04, bow.1, bow.2 + sign * 0.3);
        a.rod(r, bow, bend, 0.034, bowood);
        a.rod(r, bend, tip, 0.03, bowood);
        let pull = if f == 2 {
            (bow.0 - 0.07, bow.1, bow.2)
        } else {
            string
        };
        a.rod(r, tip, pull, 0.006, cord);
    }

    // The arrow nocked, then in flight, then in the butt.
    let tail = if f < 2 { string } else { (bow.0, bow.1, bow.2) };
    let aim = |from: (f32, f32, f32)| {
        let d = (TARGET.0 - from.0, TARGET.1 - from.1, TARGET.2 - from.2);
        let n = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt();
        (d.0 / n, d.1 / n, d.2 / n)
    };
    let d = aim(tail);
    let step = |p: (f32, f32, f32), len: f32| (p.0 + d.0 * len, p.1 + d.1 * len, p.2 + d.2 * len);
    let shaft = match f {
        0 | 1 => Some((tail, step(tail, 0.55))),
        2 => {
            let tail = along(tail, TARGET, 0.45);
            Some((tail, step(tail, 0.55)))
        }
        _ => {
            let tip = step(TARGET, 0.04);
            Some((step(tip, -0.3), tip))
        }
    };
    if let Some((from, to)) = shaft {
        a.rod(r, from, to, 0.012, WHITE);
        a.rod(r, step(to, -0.02), step(to, 0.04), 0.022, STEEL);
        a.rod(r, from, step(from, 0.1), 0.03, CLOTH);
    }
}
