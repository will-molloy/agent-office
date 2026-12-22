//! An upright barrel beside an ale keg on a cradle, with a tankard under its tap.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{GOLD, STEEL, hoop};
use crate::scene::uses::{Action, Uses, act, prop};

const ALE: Rgb = (214, 150, 48);
const FOAM: Rgb = (246, 238, 214);

pub static PROP: Prop = Prop {
    name: "dungeon: ale keg",
    size: (1.3, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.6, 0.9),
        draw: side,
    }),
    uses: USES,
};

/// An upright barrel, its bulge stepped, middle at `(cx, cy)`.
fn barrel(r: &mut Raster, (cx, cy): (f32, f32), height: f32) {
    let wood = r.palette.wood;
    for (inset, zs) in [
        (0.04, (0.0, 0.14)),
        (0.0, (0.14, height - 0.14)),
        (0.04, (height - 0.14, height)),
    ] {
        let h = 0.26 - inset;
        r.cuboid((cx - h, cx + h), (cy - h, cy + h), zs, wood);
        r.on_front(cy + h, (cx - h, cx - h + 0.06), zs, light(wood));
    }
    for z in [0.1, height - 0.18] {
        hoop(r, (cx - 0.26, cx + 0.26), cy + 0.26, z);
    }
    r.flat(
        (cx - 0.2, cx + 0.2),
        (cy - 0.2, cy + 0.2),
        height,
        dark(wood),
    );
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    barrel(r, (x + 0.3, y + 0.3), 0.8);
    r.cuboid(
        (x + 0.12, x + 0.48),
        (y + 0.2, y + 0.4),
        (0.8, 0.85),
        dark(wood),
    );
    r.cuboid(
        (x + 0.2, x + 0.32),
        (y + 0.26, y + 0.34),
        (0.85, 0.98),
        STEEL,
    );
    // The keg lies on a cradle with a tap and a spilled puddle.
    r.cuboid(
        (x + 0.72, x + 0.78),
        (y + 0.2, y + 0.5),
        (0.0, 0.2),
        dark(wood),
    );
    r.cuboid(
        (x + 1.16, x + 1.22),
        (y + 0.2, y + 0.5),
        (0.0, 0.2),
        dark(wood),
    );
    r.cuboid((x + 0.7, x + 1.24), (y + 0.12, y + 0.5), (0.2, 0.68), wood);
    r.on_front(y + 0.5, (x + 0.7, x + 1.24), (0.2, 0.26), dark(wood));
    r.on_front(y + 0.5, (x + 0.7, x + 0.76), (0.26, 0.68), light(wood));
    for hx in [x + 0.82, x + 1.12] {
        r.on_front(y + 0.5, (hx, hx + 0.04), (0.2, 0.68), dark(dark(wood)));
    }
    r.cuboid((x + 0.94, x + 1.0), (y + 0.5, y + 0.58), (0.36, 0.42), GOLD);
    r.cuboid((x + 0.95, x + 0.99), (y + 0.56, y + 0.6), (0.3, 0.4), GOLD);
    // A tankard under the tap.
    r.cuboid(
        (x + 0.9, x + 1.04),
        (y + 0.55, y + 0.66),
        (0.0, 0.18),
        STEEL,
    );
    r.flat((x + 0.91, x + 1.03), (y + 0.56, y + 0.65), 0.18, ALE);
    r.cuboid(
        (x + 1.04, x + 1.08),
        (y + 0.58, y + 0.62),
        (0.05, 0.14),
        STEEL,
    );
}

fn side(r: &mut Raster, w: Against) {
    let t = w.foot;
    barrel(r, ((t.x0 + t.x1) / 2.0, t.y0 + 0.3), 0.8);
    barrel(r, ((t.x0 + t.x1) / 2.0, t.y1 - 0.3), 0.7);
}

const POUR: Gesture = Gesture::new("dungeon: pour ale", pour_shape, pour_draw);
const DRINK: Gesture = Gesture::new("dungeon: quaff ale", drink_shape, drink_draw);

const USES: Uses = prop(
    &[0.95],
    &[
        Action::Solo(act(POUR, 0.0, 0.45)),
        Action::Solo(act(DRINK, 0.0, 0.45)),
    ],
);

fn pour_shape(m: &Moment) -> Shape {
    Shape::one((m.back - 0.05, 0.1, 0.34)).leaning((0.05, 0.04))
}

fn tankard(a: &Actor, r: &mut Raster, level: f32) {
    let h = a.hand();
    a.card(r, (h.0 + 0.02, h.1), (0.1, 0.1), (h.2, h.2 + 0.16), STEEL);
    a.card(
        r,
        (h.0 + 0.02, h.1),
        (0.08, 0.08),
        (h.2 + 0.16 * level, h.2 + 0.16 * level + 0.01),
        ALE,
    );
    a.card(
        r,
        (h.0 + 0.02, h.1 + 0.07),
        (0.03, 0.03),
        (h.2 + 0.03, h.2 + 0.13),
        STEEL,
    );
}

fn pour_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        tankard(a, r, [0.2, 0.45, 0.7, 0.95][a.f()]);
    }
}

fn drink_shape(m: &Moment) -> Shape {
    let (f, z) = [(0.2, 0.9), (0.14, 1.12), (0.08, 1.28), (0.14, 1.12)][m.f];
    Shape::one((f, 0.1, z)).leaning(if m.f == 2 { (0.0, 0.0) } else { (0.02, 0.0) })
}

fn drink_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        tankard(a, r, 0.8);
        if a.f() == 2 {
            let h = a.hand();
            a.card(
                r,
                (h.0 + 0.02, h.1),
                (0.09, 0.09),
                (h.2 + 0.15, h.2 + 0.2),
                FOAM,
            );
        }
    }
}
