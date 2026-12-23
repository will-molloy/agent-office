//! A suit of plate on a wooden stand, with a crested helm.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, SPARK, STEEL, glint};
use crate::scene::uses::{Action, Uses, act, prop};

pub static PROP: Prop = Prop {
    name: "dungeon: armour stand",
    size: (0.8, 0.5),
    origin: Origin::Centre,
    front: draw,
    side: Some(SideView {
        size: (0.5, 0.8),
        draw: side,
    }),
    uses: USES,
};

fn side(r: &mut Raster, w: Against) {
    let t = w.foot;
    draw(r, ((t.x0 + t.x1) / 2.0, (t.y0 + t.y1) / 2.0));
}

fn draw(r: &mut Raster, (cx, cy): (f32, f32)) {
    let wood = r.palette.wood;
    r.cuboid(
        (cx - 0.3, cx + 0.3),
        (cy - 0.05, cy + 0.05),
        (0.0, 0.06),
        dark(wood),
    );
    r.cuboid(
        (cx - 0.05, cx + 0.05),
        (cy - 0.2, cy + 0.2),
        (0.0, 0.06),
        dark(wood),
    );
    r.cuboid(
        (cx - 0.04, cx + 0.04),
        (cy - 0.04, cy + 0.04),
        (0.06, 0.7),
        wood,
    );
    // Greaves and a tasset skirt, a breastplate, pauldrons and the helm.
    for lx in [cx - 0.15, cx + 0.04] {
        r.cuboid((lx, lx + 0.11), (cy - 0.06, cy + 0.06), (0.06, 0.55), STEEL);
        r.on_front(cy + 0.06, (lx, lx + 0.03), (0.06, 0.55), light(STEEL));
    }
    r.cuboid(
        (cx - 0.22, cx + 0.22),
        (cy - 0.1, cy + 0.1),
        (0.55, 0.7),
        dark(STEEL),
    );
    r.cuboid(
        (cx - 0.2, cx + 0.2),
        (cy - 0.11, cy + 0.11),
        (0.7, 1.12),
        STEEL,
    );
    r.on_front(cy + 0.11, (cx - 0.2, cx - 0.1), (0.72, 1.1), light(STEEL));
    r.on_front(cy + 0.115, (cx - 0.01, cx + 0.01), (0.72, 1.1), dark(STEEL));
    r.on_front(cy + 0.115, (cx - 0.2, cx + 0.2), (0.78, 0.8), GOLD);
    for sx in [cx - 0.33, cx + 0.17] {
        r.cuboid(
            (sx, sx + 0.16),
            (cy - 0.1, cy + 0.1),
            (0.98, 1.16),
            light(STEEL),
        );
        r.cuboid(
            (sx + 0.02, sx + 0.14),
            (cy - 0.08, cy + 0.08),
            (0.82, 0.98),
            STEEL,
        );
    }
    r.cuboid(
        (cx - 0.12, cx + 0.12),
        (cy - 0.1, cy + 0.1),
        (1.12, 1.4),
        STEEL,
    );
    r.on_front(cy + 0.1, (cx - 0.08, cx + 0.08), (1.22, 1.27), (24, 24, 32));
    r.on_front(
        cy + 0.1,
        (cx - 0.012, cx + 0.012),
        (1.12, 1.22),
        dark(STEEL),
    );
    r.cuboid(
        (cx - 0.02, cx + 0.02),
        (cy - 0.09, cy + 0.09),
        (1.4, 1.5),
        CLOTH,
    );
    r.cuboid(
        (cx - 0.02, cx + 0.02),
        (cy - 0.12, cy - 0.06),
        (1.28, 1.4),
        CLOTH,
    );
}

const POLISH: Gesture = Gesture::new("dungeon: polish armour", polish_shape, polish_draw);
const BUCKLE: Gesture = Gesture::new("dungeon: check straps", buckle_shape, |_, _, _| {});

const USES: Uses = prop(
    &[0.3],
    &[
        Action::Solo(act(POLISH, 0.0, 0.5)),
        Action::Solo(act(BUCKLE, 0.0, 0.5)),
    ],
);

fn polish_shape(m: &Moment) -> Shape {
    let (u, z) = [(-0.1, 0.9), (0.0, 1.0), (0.1, 0.9), (0.0, 0.8)][m.f];
    Shape::one((m.back - 0.2, u, z)).leaning((0.05, 0.02))
}

fn polish_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.card(
            r,
            (h.0 + 0.04, h.1),
            (0.08, 0.05),
            (h.2 - 0.04, h.2 + 0.04),
            (226, 220, 200),
        );
        if a.f() % 2 == 1 {
            glint(r, a.at(h.0 + 0.1, h.1 + 0.08, h.2 + 0.12), 0.025, SPARK);
        }
    }
}

fn buckle_shape(m: &Moment) -> Shape {
    let (u, z) = [(0.1, 0.75), (0.12, 0.8), (0.1, 0.75), (0.08, 0.7)][m.f];
    Shape::one((m.back - 0.2, u, z)).leaning((0.04, 0.03))
}
