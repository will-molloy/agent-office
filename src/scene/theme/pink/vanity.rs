//! A dressing table with a bulb-ringed mirror. Its bulbs chase round, and review agents fix their hair in it.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::desk::DESK_TOP;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::glow::{self, Glow};
use crate::scene::layout::{Furniture, Layout};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, dark};
use crate::scene::theme::Theme;
use crate::scene::theme::pink::art::{BLUSH, BUTTER, GLASS, GOLD, HOT, LAVENDER, WHITE};
use crate::scene::uses::{Action, REACH_BACK, act, prop};

/// The mirror's frame and the table's top.
const FRAME: (u8, u8, u8) = (150, 112, 206);

const PRIMP: Gesture = Gesture::new("pink: fix hair in mirror", primp_shape, primp_draw);

pub static PROP: Prop = Prop {
    name: "pink: vanity mirror",
    size: (1.1, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.5),
        draw: side,
    }),
    uses: prop(&[0.55], &[Action::Solo(act(PRIMP, 0.0, REACH_BACK))]),
};

/// The bulbs round the mirror, in the order they chase: up the left side,
/// across the top and down the right, as offsets from the mirror's middle
/// across and heights in tiles.
fn bulbs() -> Vec<(f32, f32)> {
    let left = (0..5).map(|k| (-0.42, 0.92 + 0.12 * k as f32));
    let top = (0..5).map(|k| (-0.3 + 0.15 * k as f32, 1.54));
    let right = (0..5).map(|k| (0.42, 1.4 - 0.12 * k as f32));
    left.chain(top).chain(right).collect()
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.5;
    let mx = x + 0.55;
    for lx in [x + 0.04, x + 1.0] {
        r.cuboid(
            (lx, lx + 0.06),
            (y + 0.38, face - 0.04),
            (0.0, DESK_TOP - 0.06),
            GOLD,
        );
    }
    r.cuboid(
        (x, x + 1.1),
        (y + 0.2, face),
        (DESK_TOP - 0.06, DESK_TOP),
        FRAME,
    );
    r.cuboid((mx - 0.46, mx + 0.46), (y, y + 0.1), (DESK_TOP, 1.6), FRAME);
    let glass = y + 0.1;
    r.on_front(glass, (mx - 0.38, mx + 0.38), (DESK_TOP + 0.08, 1.5), GLASS);
    r.on_front(glass, (mx - 0.3, mx - 0.2), (1.0, 1.4), WHITE);
    for (dx, z) in bulbs() {
        r.on_front(
            glass,
            (mx + dx - 0.03, mx + dx + 0.03),
            (z - 0.03, z + 0.03),
            BUTTER,
        );
    }
    r.cuboid(
        (x + 0.1, x + 0.22),
        (y + 0.3, y + 0.4),
        (DESK_TOP, DESK_TOP + 0.16),
        LAVENDER,
    );
    r.cuboid(
        (x + 0.3, x + 0.38),
        (y + 0.3, y + 0.38),
        (DESK_TOP, DESK_TOP + 0.1),
        HOT,
    );
    r.cuboid(
        (x + 0.86, x + 1.0),
        (y + 0.3, y + 0.42),
        (DESK_TOP, DESK_TOP + 0.06),
        BLUSH,
    );
    r.cuboid(
        (x + 0.88, x + 0.98),
        (y + 0.32, y + 0.4),
        (DESK_TOP + 0.06, DESK_TOP + 0.1),
        dark(BLUSH),
    );
}

fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for ly in [y0 + 0.05, y1 - 0.11] {
        w.block(
            r,
            (0.3, 0.36),
            (ly, ly + 0.06),
            (0.0, DESK_TOP - 0.06),
            GOLD,
        );
    }
    w.block(r, (0.0, 0.5), (y0, y1), (DESK_TOP - 0.06, DESK_TOP), FRAME);
    w.block(r, (0.0, 0.1), (y0 + 0.1, y1 - 0.1), (DESK_TOP, 1.6), FRAME);
    let (m0, m1) = w.out(0.1, 0.12);
    r.on_front(
        y1 - 0.1,
        (m0.min(m1), m0.max(m1)),
        (DESK_TOP + 0.1, 1.5),
        GOLD,
    );
    w.block(
        r,
        (0.2, 0.3),
        (y0 + 0.2, y0 + 0.3),
        (DESK_TOP, DESK_TOP + 0.16),
        LAVENDER,
    );
}

fn primp_shape(m: &Moment) -> Shape {
    match m.f {
        0 | 2 => Shape::one((0.1, 0.24, m.neck + 0.14)),
        _ => Shape::one((0.1, 0.28, m.neck + 0.04)),
    }
}

/// A sparkle by the hair.
fn primp_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Front || a.f() % 2 == 1 {
        return;
    }
    let (x, y, _) = a.at(0.1, 0.4, 0.0);
    let z = a.neck + 0.3;
    r.on_front(
        y + 0.05,
        (x - 0.015, x + 0.015),
        (z - 0.06, z + 0.06),
        WHITE,
    );
    r.on_front(
        y + 0.05,
        (x - 0.05, x + 0.05),
        (z - 0.015, z + 0.015),
        WHITE,
    );
}

/// The bulbs that are lit, every fourth one, chasing round on each beat.
pub static BULBS: glow::Kind = glow::Kind::new("pink: vanity bulbs", 4, |theme, scale, frame| {
    lit(theme, scale, frame)
});

fn lit(theme: &Theme, scale: Scale, frame: u8) -> Sprite {
    canvas(theme, scale, (0.6, 1.7, 0.1), |r| {
        for (k, (dx, z)) in bulbs().into_iter().enumerate() {
            if k % 4 == usize::from(frame) {
                r.on_front(0.0, (dx - 0.05, dx + 0.05), (z - 0.05, z + 0.05), BUTTER);
            }
        }
    })
}

/// A glow for every vanity in `layout`.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let mirrors = layout.pieces.iter();
    let mirrors = mirrors.filter(|p| p.furniture == Furniture::Prop(&PROP));
    mirrors
        .map(|p| Glow {
            kind: &BULBS,
            at: ((p.foot.x0 + p.foot.x1) / 2.0, p.foot.y0 + 0.1, 0.0),
            front: p.foot.y1,
        })
        .collect()
}
