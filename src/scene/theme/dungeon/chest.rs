//! A treasure chest with its lid thrown back over a heap of gold and gems.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, IRON, SPARK, glint};
use crate::scene::uses::{Action, Uses, act, prop};

const GEM: [Rgb; 3] = [(70, 200, 120), (80, 150, 240), (230, 70, 90)];

pub static PROP: Prop = Prop {
    name: "dungeon: treasure chest",
    size: (0.9, 0.6),
    origin: Origin::Centre,
    front: draw,
    side: Some(SideView {
        size: (0.6, 0.9),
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
    // The lid stands open against the back.
    r.cuboid(
        (cx - 0.4, cx + 0.4),
        (cy - 0.3, cy - 0.24),
        (0.4, 0.88),
        dark(wood),
    );
    r.on_front(cy - 0.24, (cx - 0.4, cx + 0.4), (0.8, 0.88), IRON);
    r.on_front(cy - 0.24, (cx - 0.28, cx - 0.22), (0.4, 0.88), IRON);
    r.on_front(cy - 0.24, (cx + 0.22, cx + 0.28), (0.4, 0.88), IRON);
    r.cuboid(
        (cx - 0.4, cx + 0.4),
        (cy - 0.24, cy + 0.3),
        (0.0, 0.42),
        wood,
    );
    r.on_front(cy + 0.3, (cx - 0.4, cx - 0.34), (0.0, 0.42), light(wood));
    for bx in [cx - 0.3, cx + 0.24] {
        r.on_front(cy + 0.3, (bx, bx + 0.06), (0.0, 0.42), IRON);
    }
    r.on_front(cy + 0.3, (cx - 0.4, cx + 0.4), (0.3, 0.34), IRON);
    r.cuboid(
        (cx - 0.05, cx + 0.05),
        (cy + 0.3, cy + 0.33),
        (0.22, 0.36),
        GOLD,
    );
    // The heap.
    r.cuboid(
        (cx - 0.34, cx + 0.34),
        (cy - 0.2, cy + 0.2),
        (0.42, 0.52),
        GOLD,
    );
    r.cuboid(
        (cx - 0.26, cx + 0.2),
        (cy - 0.14, cy + 0.14),
        (0.52, 0.6),
        light(GOLD),
    );
    r.cuboid(
        (cx - 0.12, cx + 0.08),
        (cy - 0.08, cy + 0.08),
        (0.6, 0.66),
        GOLD,
    );
    for (i, (gx, gz)) in [(-0.2, 0.52), (0.1, 0.6), (0.24, 0.42)]
        .into_iter()
        .enumerate()
    {
        r.cuboid(
            (cx + gx, cx + gx + 0.06),
            (cy + 0.1, cy + 0.16),
            (gz, gz + 0.06),
            GEM[i],
        );
    }
    r.cuboid(
        (cx - 0.3, cx - 0.2),
        (cy + 0.12, cy + 0.22),
        (0.42, 0.46),
        CLOTH,
    );
    glint(r, (cx - 0.1, cy + 0.2, 0.7), 0.025, SPARK);
}

const GLOAT: Gesture = Gesture::new("dungeon: gloat over gold", gloat_shape, gloat_draw);
const SCOOP: Gesture = Gesture::new("dungeon: scoop coins", scoop_shape, scoop_draw);

const USES: Uses = prop(
    &[0.45],
    &[
        Action::Solo(act(GLOAT, 0.0, 0.5)),
        Action::Solo(act(SCOOP, 0.0, 0.5)),
    ],
);

fn gloat_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.2, 0.75), (0.15, 1.0), (0.1, 1.2), (0.15, 1.0)][m.f];
    Shape::one((m.back - 0.4 + f, 0.08, z)).leaning((0.03, 0.0))
}

fn gloat_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.card(
            r,
            (h.0 + 0.02, h.1),
            (0.08, 0.02),
            (h.2 + 0.03, h.2 + 0.11),
            GOLD,
        );
        if a.f().is_multiple_of(2) {
            glint(r, a.at(h.0 + 0.02, h.1 + 0.04, h.2 + 0.2), 0.03, SPARK);
        }
    }
}

fn scoop_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.2, 0.9), (0.28, 0.6), (0.2, 0.8), (0.1, 1.0)][m.f];
    Shape::one((m.back - 0.4 + f, 0.08, z)).leaning((0.06, 0.04))
}

fn scoop_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front && a.f() >= 2 {
        let h = a.hand();
        for (df, du, dz) in [(0.0, 0.0, 0.04), (0.03, 0.03, 0.08), (-0.02, 0.0, 0.12)] {
            a.card(
                r,
                (h.0 + df, h.1 + du),
                (0.04, 0.04),
                (h.2 + dz, h.2 + dz + 0.03),
                GOLD,
            );
        }
    }
}
