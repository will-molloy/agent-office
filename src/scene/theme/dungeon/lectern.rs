//! A carved lectern with a great spellbook open on it.

use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, PARCHMENT};
use crate::scene::uses::{Action, Uses, act, prop};

const RUNE: Rgb = (150, 90, 220);

pub static PROP: Prop = Prop {
    name: "dungeon: lectern",
    size: (0.8, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.6, 0.8),
        draw: side,
    }),
    uses: USES,
};

/// The stand: foot, column and a stepped, sloping top, from `xs` and `ys`.
fn stand(r: &mut Raster, xs: (f32, f32), ys: (f32, f32)) {
    let wood = r.palette.wood;
    let (cx, cy) = ((xs.0 + xs.1) / 2.0, (ys.0 + ys.1) / 2.0);
    r.cuboid(
        (xs.0 + 0.05, xs.1 - 0.05),
        (ys.0 + 0.05, ys.1 - 0.05),
        (0.0, 0.1),
        dark(wood),
    );
    r.cuboid(
        (cx - 0.12, cx + 0.12),
        (cy - 0.1, cy + 0.1),
        (0.1, 0.78),
        wood,
    );
    r.cuboid(
        (cx - 0.17, cx + 0.17),
        (cy - 0.14, cy + 0.14),
        (0.5, 0.56),
        light(wood),
    );
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let wood = r.palette.wood;
    stand(r, (x, x + 0.8), (y, y + 0.6));
    // A steep reading board leans back over a ledge.
    r.cuboid((x + 0.05, x + 0.75), (y + 0.2, y + 0.3), (0.78, 1.4), wood);
    r.cuboid(
        (x + 0.05, x + 0.75),
        (y + 0.3, y + 0.48),
        (0.78, 0.86),
        light(wood),
    );
    r.on_front(y + 0.48, (x + 0.05, x + 0.75), (0.78, 0.86), dark(wood));

    // One large open book, its two pages split by a spine.
    let face = y + 0.3;
    r.on_front(face, (x + 0.07, x + 0.73), (0.88, 1.38), CLOTH);
    let pages = [(x + 0.1, x + 0.385), (x + 0.415, x + 0.7)];
    for page in pages {
        r.on_front(face + 0.002, page, (0.91, 1.35), PARCHMENT);
    }
    r.on_front(
        face + 0.004,
        (x + 0.385, x + 0.415),
        (0.9, 1.36),
        dark(CLOTH),
    );
    let ink = dark(dark(PARCHMENT));
    for line in 0..7 {
        let z = 1.29 - line as f32 * 0.055;
        let short = 0.03 * ((line * 5 + 2) % 3) as f32;
        r.on_front(
            face + 0.006,
            (pages[0].0 + 0.03, pages[0].1 - 0.03 - short),
            (z, z + 0.014),
            ink,
        );
        if line < 3 {
            r.on_front(
                face + 0.006,
                (pages[1].0 + 0.03, pages[1].1 - 0.03 - short),
                (z, z + 0.014),
                ink,
            );
        }
    }

    // A rune circle on the right page.
    let (cx, cz) = (x + 0.558, 1.0);
    r.on_front(
        face + 0.006,
        (cx - 0.07, cx + 0.07),
        (cz - 0.014, cz + 0.014),
        RUNE,
    );
    r.on_front(
        face + 0.006,
        (cx - 0.014, cx + 0.014),
        (cz - 0.07, cz + 0.07),
        RUNE,
    );
    r.on_front(
        face + 0.006,
        (cx - 0.05, cx + 0.05),
        (cz - 0.05, cz + 0.05),
        light(RUNE),
    );
    r.on_front(
        face + 0.008,
        (cx - 0.03, cx + 0.03),
        (cz - 0.03, cz + 0.03),
        PARCHMENT,
    );
    r.cuboid(
        (x + 0.38, x + 0.42),
        (y + 0.3, y + 0.34),
        (1.36, 1.44),
        GOLD,
    );
}

fn side(r: &mut Raster, w: Against) {
    let wood = r.palette.wood;
    let t = w.foot;
    stand(r, w.out(0.0, 0.6), (t.y0, t.y1));
    let (y0, y1) = (t.y0, t.y1);
    let mid = (y0 + y1) / 2.0;
    w.block(r, (0.2, 0.3), (mid - 0.3, mid + 0.3), (0.78, 1.4), wood);
    w.block(
        r,
        (0.3, 0.48),
        (mid - 0.3, mid + 0.3),
        (0.78, 0.86),
        light(wood),
    );
    w.block(
        r,
        (0.3, 0.32),
        (mid - 0.27, mid + 0.27),
        (0.88, 1.38),
        CLOTH,
    );
    w.block(
        r,
        (0.32, 0.325),
        (mid - 0.24, mid - 0.01),
        (0.91, 1.35),
        PARCHMENT,
    );
    w.block(
        r,
        (0.32, 0.325),
        (mid + 0.01, mid + 0.24),
        (0.91, 1.35),
        PARCHMENT,
    );
    w.block(
        r,
        (0.32, 0.33),
        (mid + 0.07, mid + 0.17),
        (0.95, 1.05),
        RUNE,
    );
}

const TURN_PAGE: Gesture = Gesture::new("dungeon: turn page", turn_shape, turn_draw);
const CAST: Gesture = Gesture::new("dungeon: read spell", cast_shape, cast_draw);

const USES: Uses = prop(
    &[0.4],
    &[
        Action::Solo(act(TURN_PAGE, 0.0, 0.45)),
        Action::Solo(act(CAST, 0.0, 0.45)),
    ],
);

fn turn_shape(m: &Moment) -> Shape {
    let h = [
        (0.45, 0.12, 0.98),
        (0.42, 0.0, 1.12),
        (0.42, -0.12, 1.14),
        (0.45, -0.1, 0.99),
    ][m.f];
    Shape::one((m.back + h.0 - 0.45, h.1, h.2)).leaning((0.05, 0.03))
}

fn turn_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body && matches!(a.f(), 1 | 2) {
        let h = a.hand();
        a.card(
            r,
            (h.0, h.1 - 0.02),
            (0.2, 0.01),
            (h.2 - 0.1, h.2 + 0.02),
            PARCHMENT,
        );
    }
}

/// A raised hand over the book, rune sparks rising off the page.
fn cast_shape(m: &Moment) -> Shape {
    let z = [1.2, 1.3, 1.25, 1.3][m.f];
    Shape::one((m.back + 0.05, 0.1, z)).leaning((0.03, 0.0))
}

fn cast_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        for k in 0..3 {
            let z = h.2 + 0.08 + 0.07 * ((a.f() + k) % 3) as f32;
            let u = h.1 - 0.08 + 0.08 * k as f32;
            a.card(r, (h.0 + 0.1, u), (0.035, 0.03), (z, z + 0.035), RUNE);
        }
    }
}
