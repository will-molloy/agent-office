//! A painter's frame holding a heraldic shield, with pots of paint at its foot.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, STEEL};
use crate::scene::uses::{Action, Uses, act, prop};

const AZURE: Rgb = (50, 84, 170);

pub static PROP: Prop = Prop {
    name: "dungeon: heraldry frame",
    size: (0.9, 0.5),
    origin: Origin::Corner,
    front,
    side: None,
    uses: USES,
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    for lx in [x + 0.06, x + 0.76] {
        r.cuboid((lx, lx + 0.08), (y + 0.2, y + 0.3), (0.0, SHARED_Z), wood);
    }
    r.cuboid(
        (x + 0.04, x + 0.86),
        (y + 0.2, y + 0.3),
        (0.3, 0.36),
        dark(wood),
    );
    r.cuboid(
        (x + 0.04, x + 0.86),
        (y + 0.2, y + 0.3),
        (SHARED_Z - 0.06, SHARED_Z),
        light(wood),
    );
    // The shield, quartered in blue and red with a gold band and a steel boss.
    let (s0, s1) = (x + 0.2, x + 0.7);
    let face = y + 0.32;
    r.on_front(face, (s0, s1), (0.7, 1.4), (230, 230, 220));
    r.on_front(face, (s0 + 0.03, (s0 + s1) / 2.0), (1.0, 1.37), AZURE);
    r.on_front(face, ((s0 + s1) / 2.0, s1 - 0.03), (0.73, 1.0), AZURE);
    r.on_front(face, ((s0 + s1) / 2.0, s1 - 0.03), (1.0, 1.37), CLOTH);
    r.on_front(face, (s0 + 0.03, (s0 + s1) / 2.0), (0.73, 1.0), CLOTH);
    r.on_front(face + 0.01, (s0, s1), (1.0, 1.06), GOLD);
    r.on_front(
        face + 0.01,
        ((s0 + s1) / 2.0 - 0.03, (s0 + s1) / 2.0 + 0.03),
        (0.7, 1.4),
        GOLD,
    );
    r.cuboid(
        ((s0 + s1) / 2.0 - 0.06, (s0 + s1) / 2.0 + 0.06),
        (face, face + 0.04),
        (0.98, 1.1),
        STEEL,
    );
    for (i, px) in [x + 0.08, x + 0.28].into_iter().enumerate() {
        r.cuboid(
            (px, px + 0.1),
            (y + 0.34, y + 0.44),
            (0.0, 0.1),
            [CLOTH, AZURE][i],
        );
        r.cuboid(
            (px + 0.015, px + 0.085),
            (y + 0.35, y + 0.43),
            (0.1, 0.12),
            light([CLOTH, AZURE][i]),
        );
    }
}

const PAINT: Gesture = Gesture::new("dungeon: paint shield", paint_shape, paint_draw);

const USES: Uses = prop(&[0.45], &[Action::Solo(act(PAINT, 0.0, 0.45))]);

fn paint_shape(m: &Moment) -> Shape {
    let (u, z) = [(-0.1, 1.0), (0.0, 1.1), (0.1, 1.0), (0.0, 0.9)][m.f];
    Shape::one((m.back - 0.05, u, z)).leaning((0.04, 0.02))
}

fn paint_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.rod(r, h, (h.0 + 0.12, h.1, h.2 + 0.1), 0.012, r.palette.wood);
        a.card(
            r,
            (h.0 + 0.12, h.1),
            (0.03, 0.03),
            (h.2 + 0.1, h.2 + 0.14),
            CLOTH,
        );
    }
}
