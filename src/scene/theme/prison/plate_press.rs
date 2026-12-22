//! A licence plate press, and pulling its lever.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses::{Action, REACH_BACK, Uses, act, prop};

const PLATE: Rgb = (232, 196, 70);
const CHAR: Rgb = (46, 48, 56);
const BLANK: Rgb = (190, 194, 198);
const PAINT: Rgb = (60, 84, 112);

pub static PROP: Prop = Prop {
    name: "prison: plate press",
    size: (1.5, 0.6),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.7, 0.6),
        draw: side,
    }),
    uses: USES,
};

/// A hand press, a column holding a ram over a bed, a stack of plates and a
/// tray of finished ones.
fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.7), (y, y + 0.6), (0.0, 0.6), PAINT);
    r.on_front(y + 0.6, (x + 0.06, x + 0.64), (0.08, 0.5), dark(PAINT));
    r.cuboid(
        (x + 0.06, x + 0.64),
        (y + 0.06, y + 0.5),
        (0.6, 0.66),
        p.metal,
    );
    r.cuboid((x + 0.28, x + 0.42), (y, y + 0.2), (0.66, 1.5), p.metal);
    r.cuboid(
        (x + 0.12, x + 0.58),
        (y + 0.04, y + 0.36),
        (1.18, 1.4),
        light(PAINT),
    );
    r.cuboid(
        (x + 0.2, x + 0.5),
        (y + 0.12, y + 0.44),
        (0.7, 0.84),
        p.dark,
    );
    r.on_front(y + 0.6, (x + 0.5, x + 0.58), (0.3, 0.38), p.alert);
    r.cuboid((x + 0.6, x + 0.7), (y + 0.2, y + 0.3), (1.0, 1.24), p.metal);

    // A stack of blank plates on a steel table, and the finished ones in a tray.
    r.cuboid(
        (x + 0.78, x + 1.5),
        (y + 0.1, y + 0.55),
        (0.0, 0.5),
        p.metal,
    );
    r.on_front(y + 0.55, (x + 0.82, x + 1.46), (0.05, 0.44), light(p.metal));
    for i in 0..4 {
        let z = 0.5 + i as f32 * 0.03;
        r.cuboid(
            (x + 0.84, x + 1.14),
            (y + 0.2, y + 0.46),
            (z, z + 0.03),
            BLANK,
        );
    }
    for i in 0..3 {
        let z = 0.5 + i as f32 * 0.04;
        r.cuboid(
            (x + 1.2, x + 1.46),
            (y + 0.2, y + 0.46),
            (z, z + 0.04),
            PLATE,
        );
    }
    r.on_front(y + 0.46, (x + 1.22, x + 1.44), (0.58, 0.62), CHAR);
}

fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y0 + 0.7);
    w.block(r, (0.0, 0.6), (y0, y1), (0.0, 0.6), PAINT);
    let (e0, e1) = w.out(0.0, 0.6);
    r.on_front(y1, (e0 + 0.04, e1 - 0.04), (0.08, 0.5), dark(PAINT));
    w.block(
        r,
        (0.06, 0.54),
        (y0 + 0.06, y1 - 0.06),
        (0.6, 0.66),
        p.metal,
    );
    w.block(
        r,
        (0.34, 0.48),
        (y0 + 0.28, y0 + 0.42),
        (0.66, 1.5),
        p.metal,
    );
    w.block(
        r,
        (0.1, 0.5),
        (y0 + 0.1, y1 - 0.1),
        (1.18, 1.4),
        light(PAINT),
    );
}

const PULL: gesture::Gesture =
    gesture::Gesture::new("prison: pull press lever", pull_shape, pull_draw);

const USES: Uses = prop(&[0.35], &[Action::Solo(act(PULL, 0.0, REACH_BACK))]);

/// Where the lever's grip is on `frame`, down and up again.
fn grip(back: f32, f: usize) -> (f32, f32, f32) {
    let (out, z) = [(0.0, 1.3), (0.1, 1.0), (0.14, 0.78), (0.06, 1.1)][f];
    (back - 0.1 + out, 0.12, z)
}

fn pull_shape(m: &Moment) -> Shape {
    Shape::both([grip(m.back, m.f), grip(m.back, m.f)]).leaning((0.04, 0.02))
}

/// The lever from its pivot on the column to the hands.
fn pull_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let p = r.palette;
    let (f, u, z) = grip(a.back(), a.f());
    a.rod(r, (a.back() + 0.02, 0.0, 1.18), (f, u, z), 0.03, p.dark);
    a.rod(r, (f, u, z), (f, u, z), 0.05, p.alert);
}
