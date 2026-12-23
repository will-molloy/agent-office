//! Pigeonholes full of rolled scrolls, each tied with a ribbon and a wax seal.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, PARCHMENT};
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "dungeon: scroll rack",
    size: (1.4, 0.4),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.4, 0.4),
        draw: side,
    }),
    uses: USES,
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    r.cuboid((x, x + 1.4), (y, y + 0.4), (0.0, 1.5), dark(wood));
    for row in 0..3 {
        for col in 0..4 {
            let (hx, hz) = (x + 0.06 + col as f32 * 0.32, 0.08 + row as f32 * 0.46);
            r.on_front(y + 0.4, (hx, hx + 0.28), (hz, hz + 0.4), (40, 30, 26));
            let scrolls = 1 + (row + col) % 3;
            for s in 0..scrolls {
                let sz = hz + 0.05 + s as f32 * 0.1;
                let c = if (row + s) % 2 == 0 {
                    PARCHMENT
                } else {
                    dark(PARCHMENT)
                };
                r.cuboid(
                    (hx + 0.02, hx + 0.26),
                    (y + 0.2, y + 0.4),
                    (sz, sz + 0.08),
                    c,
                );
                r.on_front(y + 0.4, (hx + 0.02, hx + 0.05), (sz, sz + 0.08), dark(c));
                r.on_front(y + 0.401, (hx + 0.14, hx + 0.17), (sz, sz + 0.08), CLOTH);
            }
        }
    }
    r.cuboid(
        (x - 0.03, x + 1.43),
        (y, y + 0.42),
        (1.5, 1.55),
        light(wood),
    );
}

fn side(r: &mut Raster, w: Against) {
    let wood = r.palette.wood;
    let t = w.foot;
    w.block(r, (0.0, 0.4), (t.y0, t.y1), (0.0, 1.5), dark(wood));
    w.block(r, (0.0, 0.42), (t.y0, t.y1), (1.5, 1.55), light(wood));
    for row in 0..3 {
        let z = 0.14 + row as f32 * 0.46;
        for col in 0..4 {
            let y = t.y0 + 0.1 + col as f32 * 0.32;
            w.block(r, (0.2, 0.4), (y, y + 0.24), (z, z + 0.08), PARCHMENT);
            w.block(r, (0.38, 0.4), (y + 0.1, y + 0.13), (z, z + 0.08), CLOTH);
        }
    }
}

const READ: Gesture = Gesture::new("dungeon: read scroll", read_shape, read_draw);
const FILE: Gesture = Gesture::new("dungeon: file scroll", file_shape, file_draw);

const USES: Uses = prop(
    &[0.35, 0.95],
    &[
        Action::Solo(act(READ, 0.0, 0.4)),
        Action::Solo(act(FILE, 0.0, 0.3)),
    ],
);

fn read_shape(m: &Moment) -> Shape {
    let z = [0.95, 1.0, 1.0, 0.98][m.f];
    Shape::one((0.2, 0.1, z)).leaning((0.03, 0.0))
}

fn read_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        let drop = 0.2 + 0.03 * a.f() as f32;
        a.card(
            r,
            (h.0 + 0.02, h.1),
            (0.26, 0.015),
            (h.2 - drop, h.2 + 0.08),
            PARCHMENT,
        );
        for k in 0..3 {
            let z = h.2 + 0.02 - 0.06 * k as f32;
            a.card(
                r,
                (h.0 + 0.02, h.1),
                (0.2, 0.02),
                (z, z + 0.015),
                dark(dark(PARCHMENT)),
            );
        }
    }
}

fn file_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.1, 0.9), (0.3, 0.85), (0.38, 0.8), (0.15, 0.9)][m.f];
    Shape::one((m.back + f - 0.2, 0.12, z)).leaning((0.05, 0.0))
}

fn file_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front && a.f() < 3 {
        let h = a.hand();
        a.card(
            r,
            (h.0 + 0.04, h.1),
            (0.18, 0.03),
            (h.2 - 0.02, h.2 + 0.04),
            PARCHMENT,
        );
    }
}
