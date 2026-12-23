//! An alchemist's shelves of potions, with a skull and a mortar on top.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{POTION, STEEL};
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "dungeon: alchemist's shelf",
    size: (1.6, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.6, 0.4),
        draw: side,
    }),
    uses: USES,
};

/// A flask `w` wide and `h` tall on a shelf, its neck and cork on top.
fn flask(r: &mut Raster, x: f32, y: f32, z: f32, (w, h): (f32, f32), c: Rgb) {
    r.cuboid((x, x + w), (y, y + w), (z, z + h), c);
    r.on_front(
        y + w,
        (x + 0.01, x + 0.03),
        (z + 0.02, z + h - 0.02),
        light(c),
    );
    let n = w * 0.3;
    r.cuboid(
        (x + n, x + w - n),
        (y + n, y + w - n),
        (z + h, z + h + 0.07),
        light(light(c)),
    );
    r.cuboid(
        (x + n, x + w - n),
        (y + n, y + w - n),
        (z + h + 0.07, z + h + 0.1),
        (150, 104, 60),
    );
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    r.cuboid((x, x + 1.6), (y, y + 0.4), (0.0, 1.45), dark(wood));
    for z in [0.04, 0.5, 0.96] {
        r.cuboid(
            (x + 0.04, x + 1.56),
            (y + 0.02, y + 0.4),
            (z, z + 0.04),
            wood,
        );
        r.on_front(
            y + 0.4,
            (x + 0.04, x + 1.56),
            (z + 0.03, z + 0.04),
            light(wood),
        );
    }
    r.cuboid((x - 0.03, x + 1.63), (y, y + 0.42), (1.45, 1.5), wood);
    for (row, z) in [0.08, 0.54, 1.0].into_iter().enumerate() {
        for i in 0..6 {
            let big = (i + row) % 3 == 0;
            let size = if big { (0.2, 0.26) } else { (0.14, 0.18) };
            let bx = x + 0.1 + i as f32 * 0.25 + (0.2 - size.0) / 2.0;
            flask(r, bx, y + 0.16, z, size, POTION[(i + row) % 4]);
        }
    }
    // A skull, and a mortar with its pestle, on top.
    r.cuboid(
        (x + 0.15, x + 0.4),
        (y + 0.1, y + 0.32),
        (1.5, 1.72),
        (232, 226, 206),
    );
    r.on_front(y + 0.32, (x + 0.2, x + 0.25), (1.6, 1.66), (40, 40, 48));
    r.on_front(y + 0.32, (x + 0.3, x + 0.35), (1.6, 1.66), (40, 40, 48));
    r.cuboid((x + 1.1, x + 1.3), (y + 0.12, y + 0.32), (1.5, 1.62), STEEL);
    r.cuboid(
        (x + 1.22, x + 1.26),
        (y + 0.2, y + 0.24),
        (1.62, 1.8),
        (150, 104, 60),
    );
}

fn side(r: &mut Raster, w: Against) {
    let wood = r.palette.wood;
    let t = w.foot;
    w.block(r, (0.0, 0.4), (t.y0, t.y1), (0.0, 1.45), dark(wood));
    w.block(r, (0.0, 0.42), (t.y0, t.y1), (1.45, 1.5), wood);
    for i in 0..6 {
        let by = t.y0 + 0.1 + i as f32 * 0.25;
        let size = if i % 3 == 0 {
            (0.2, 0.26)
        } else {
            (0.14, 0.18)
        };
        for (row, z) in [0.08, 0.54, 1.0].into_iter().enumerate() {
            let (a, b) = w.out(0.16, 0.16 + size.0);
            r.cuboid(
                (a, b),
                (by, by + size.0),
                (z, z + size.1),
                POTION[(i + row) % 4],
            );
        }
    }
}

const SNIFF: Gesture = Gesture::new("dungeon: sniff potion", sniff_shape, sniff_draw);
const SHAKE: Gesture = Gesture::new("dungeon: shake vial", shake_shape, shake_draw);

const USES: Uses = prop(
    &[0.4, 1.2],
    &[
        Action::Solo(act(SNIFF, 0.0, 0.3)),
        Action::Solo(act(SHAKE, 0.0, 0.3)),
    ],
);

fn sniff_shape(m: &Moment) -> Shape {
    let h = [
        (0.3, 0.1, 0.9),
        (0.15, 0.1, 1.15),
        (0.08, 0.08, 1.3),
        (0.15, 0.1, 1.15),
    ][m.f];
    Shape::one(h).leaning((0.03, 0.02))
}

fn vial(a: &Actor, r: &mut Raster, c: Rgb) {
    let h = a.hand();
    a.card(r, (h.0, h.1), (0.06, 0.06), (h.2, h.2 + 0.14), c);
    a.card(
        r,
        (h.0, h.1),
        (0.04, 0.04),
        (h.2 + 0.14, h.2 + 0.2),
        (150, 104, 60),
    );
}

fn sniff_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        vial(a, r, POTION[1]);
    }
}

fn shake_shape(m: &Moment) -> Shape {
    let u = [0.08, 0.2, 0.08, 0.2][m.f];
    Shape::one((0.2, u, 1.1))
}

fn shake_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        vial(a, r, POTION[(a.f() / 2) * 2]);
    }
}
