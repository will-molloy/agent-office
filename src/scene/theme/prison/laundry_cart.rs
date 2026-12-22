//! A canvas laundry cart on casters, and sorting what is in it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, Uses, act, prop};

const CANVAS: Rgb = (96, 120, 140);
const SHEET: Rgb = (230, 228, 216);
const SUIT: Rgb = (232, 112, 30);
const TOWEL: Rgb = (150, 152, 158);

pub static PROP: Prop = Prop {
    name: "prison: laundry cart",
    size: (1.0, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.0, 0.7),
        draw: side,
    }),
    uses: USES,
};

/// The heap in the cart, from the left.
const HEAP: [(f32, f32, Rgb); 4] = [
    (0.1, 0.12, SHEET),
    (0.3, 0.2, SUIT),
    (0.5, 0.14, TOWEL),
    (0.7, 0.2, SHEET),
];

/// A steel frame on four casters, a canvas bin and a heap of sheets and suits.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for (cx, cy) in [
        (x + 0.06, y + 0.06),
        (x + 0.88, y + 0.06),
        (x + 0.06, y + 0.56),
        (x + 0.88, y + 0.56),
    ] {
        r.cuboid((cx, cx + 0.06), (cy, cy + 0.06), (0.0, 0.08), p.dark);
    }
    r.cuboid((x, x + 1.0), (y, y + 0.7), (0.08, 0.14), p.metal);
    r.cuboid(
        (x + 0.02, x + 0.98),
        (y + 0.02, y + 0.68),
        (0.14, 0.82),
        CANVAS,
    );
    r.on_front(y + 0.68, (x + 0.02, x + 0.98), (0.14, 0.2), dark(CANVAS));
    r.on_front(y + 0.68, (x + 0.02, x + 0.98), (0.74, 0.82), light(CANVAS));
    for (u, h, c) in HEAP {
        r.cuboid(
            (x + u, x + u + 0.24),
            (y + 0.12, y + 0.58),
            (0.82, 0.82 + h),
            c,
        );
        r.on_front(y + 0.58, (x + u, x + u + 0.24), (0.82, 0.82 + h), dark(c));
    }
    r.cuboid((x, x + 0.05), (y + 0.64, y + 0.7), (0.82, 1.2), p.metal);
    r.cuboid(
        (x + 0.95, x + 1.0),
        (y + 0.64, y + 0.7),
        (0.82, 1.2),
        p.metal,
    );
    r.cuboid(
        (x, x + 1.0),
        (y + 0.64, y + 0.7),
        (1.16, 1.22),
        light(p.metal),
    );
    r.on_front(y + 0.68, (x + 0.35, x + 0.65), (0.4, 0.58), SHEET);
    r.on_front(y + 0.68, (x + 0.4, x + 0.6), (0.44, 0.54), dark(SHEET));
}

/// The cart from its end, its heap showing over the rim.
fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let y0 = w.foot.y0;
    for (out, py) in [
        (0.06, y0 + 0.06),
        (0.58, y0 + 0.06),
        (0.06, y0 + 0.88),
        (0.58, y0 + 0.88),
    ] {
        w.block(r, (out, out + 0.06), (py, py + 0.06), (0.0, 0.08), p.dark);
    }
    w.block(r, (0.0, 0.7), (y0, y0 + 1.0), (0.08, 0.14), p.metal);
    w.block(
        r,
        (0.02, 0.68),
        (y0 + 0.02, y0 + 0.98),
        (0.14, 0.82),
        CANVAS,
    );
    for (u, h, c) in HEAP {
        w.block(
            r,
            (0.12, 0.58),
            (y0 + u, y0 + u + 0.24),
            (0.82, 0.82 + h),
            c,
        );
    }
    w.block(r, (0.64, 0.7), (y0, y0 + 1.0), (1.16, 1.22), light(p.metal));
    for y in [y0, y0 + 0.95] {
        w.block(r, (0.64, 0.7), (y, y + 0.05), (0.82, 1.2), p.metal);
    }
    let (e0, e1) = w.out(0.0, 0.7);
    r.on_front(y0 + 1.0, (e0 + 0.02, e1 - 0.02), (0.14, 0.2), dark(CANVAS));
}

const SORT: gesture::Gesture = gesture::Gesture::new("prison: sort laundry", sort_shape, sort_draw);

const USES: Uses = prop(&[0.5], &[Action::Solo(act(SORT, 0.0, 0.35))]);

/// Both hands dig into the heap and lift a sheet.
fn sort_shape(m: &Moment) -> Shape {
    let (f, z) = [
        (m.back + 0.1, 0.9),
        (m.back + 0.1, 0.95),
        (0.3, 1.0),
        (0.28, 1.08),
    ][m.f];
    Shape::both([(f, 0.16, z), (m.back + 0.08, -0.16, 0.92)]).leaning((0.04, 0.05))
}

/// The suit or sheet in the raised hand.
fn sort_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body || a.f() < 2 {
        return;
    }
    let (f, u, z) = a.hand();
    let c = if a.f() == 2 { SUIT } else { SHEET };
    a.block(
        r,
        (f - 0.05, f + 0.05),
        (u - 0.08, u + 0.08),
        (z - 0.2, z),
        c,
    );
}
