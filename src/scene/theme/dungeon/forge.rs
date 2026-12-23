//! A stone forge with a hood, a flue and a pair of bellows. A glow draws the
//! fire in its mouth.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::{Furniture, Layout};
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::theme::Theme;
use crate::scene::theme::dungeon::art::{EMBER, IRON, LEATHER, STEEL};
use crate::scene::uses::{Action, Uses, act, prop};

/// How far the forge reaches out from its wall, kept short so the agent at
/// the desk in front of it stays clear.
const DEPTH: f32 = 0.5;

pub static PROP: Prop = Prop {
    name: "dungeon: forge",
    size: (1.5, DEPTH),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (DEPTH, 1.5),
        draw: side,
    }),
    uses: USES,
};

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let stone = r.palette.shell.wall_alt;
    let wood = r.palette.wood;
    let near = y + DEPTH;
    r.cuboid((x, x + 1.5), (y, near), (0.0, 0.6), light(stone));
    r.on_front(near, (x, x + 1.5), (0.0, 0.05), dark(stone));
    for i in 0..3 {
        let bx = x + 0.1 + i as f32 * 0.5;
        r.on_front(near, (bx, bx + 0.01), (0.05, 0.6), dark(stone));
    }
    // The mouth, dark with a bed of coals.
    r.on_front(near, (x + 0.4, x + 1.0), (0.1, 0.52), (24, 20, 24));
    r.on_front(near + 0.01, (x + 0.44, x + 0.96), (0.1, 0.17), EMBER);
    r.on_front(
        near + 0.01,
        (x + 0.5, x + 0.74),
        (0.12, 0.15),
        (255, 210, 90),
    );
    // The hood narrows to a flue.
    r.cuboid(
        (x + 0.1, x + 1.3),
        (y + 0.04, near - 0.08),
        (0.6, 0.72),
        dark(IRON),
    );
    r.cuboid(
        (x + 0.2, x + 1.1),
        (y + 0.07, near - 0.12),
        (0.72, 1.0),
        stone,
    );
    r.cuboid(
        (x + 0.4, x + 0.9),
        (y + 0.1, near - 0.16),
        (1.0, SHARED_Z),
        stone,
    );
    r.on_front(
        near - 0.16,
        (x + 0.4, x + 0.9),
        (SHARED_Z - 0.04, SHARED_Z),
        light(stone),
    );
    // Bellows at the right: a leather wedge with a handle.
    r.cuboid(
        (x + 1.12, x + 1.46),
        (y + 0.1, near - 0.06),
        (0.0, 0.16),
        wood,
    );
    r.cuboid(
        (x + 1.14, x + 1.44),
        (y + 0.1, near - 0.06),
        (0.16, 0.3),
        LEATHER,
    );
    r.cuboid(
        (x + 1.2, x + 1.38),
        (y + 0.1, near - 0.14),
        (0.3, 0.4),
        light(LEATHER),
    );
    r.cuboid((x + 1.28, x + 1.32), (y + 0.2, y + 0.24), (0.4, 0.62), wood);
    r.cuboid(
        (x + 1.16, x + 1.44),
        (y + 0.2, y + 0.24),
        (0.62, 0.66),
        wood,
    );
    // Tongs and a poker on the wall of the hearth.
    r.on_front(near, (x + 0.1, x + 0.13), (0.2, 0.55), STEEL);
    r.on_front(near, (x + 0.2, x + 0.23), (0.2, 0.5), STEEL);
}

fn side(r: &mut Raster, w: Against) {
    let stone = r.palette.shell.wall_alt;
    let t = w.foot;
    w.block(r, (0.0, DEPTH), (t.y0, t.y1), (0.0, 0.6), light(stone));
    w.block(
        r,
        (0.05, DEPTH - 0.1),
        (t.y0 + 0.1, t.y1 - 0.1),
        (0.6, 1.0),
        stone,
    );
    w.block(
        r,
        (0.1, DEPTH - 0.2),
        (t.y0 + 0.3, t.y1 - 0.3),
        (1.0, SHARED_Z),
        stone,
    );
    w.block(
        r,
        (0.0, DEPTH),
        (t.y1 - 0.4, t.y1),
        (0.0, 0.05),
        dark(stone),
    );
    w.block(
        r,
        (0.1, DEPTH - 0.1),
        (t.y1 - 0.34, t.y1 - 0.08),
        (0.05, 0.3),
        LEATHER,
    );
    r.on_front(t.y1, w.out(DEPTH - 0.1, DEPTH - 0.05), (0.0, 0.5), IRON);
    w.block(
        r,
        (0.05, DEPTH - 0.1),
        (t.y0 + 0.2, t.y0 + 0.5),
        (0.58, 0.64),
        EMBER,
    );
}

/// The flames in a forge's mouth, which dance on the beat.
fn flames(theme: &Theme, scale: Scale, frame: u8) -> Sprite {
    let [outer, mid, core] = theme.palette.shell.fire;
    canvas(theme, scale, (0.4, 0.6, 0.0), |r| {
        let f = usize::from(frame);
        for i in 0..5 {
            let dx = -0.24 + 0.12 * i as f32;
            let h = 0.12 + 0.07 * ((i * 2 + f) % 4) as f32;
            r.cuboid(
                (dx - 0.05, dx + 0.05),
                (0.0, 0.02),
                (0.0, h.min(0.36)),
                outer,
            );
            r.cuboid(
                (dx - 0.03, dx + 0.03),
                (0.0, 0.02),
                (0.0, (h * 0.7).min(0.3)),
                mid,
            );
            r.cuboid((dx - 0.012, dx + 0.012), (0.0, 0.02), (0.0, h * 0.35), core);
        }
    })
}

pub static FIRE: Kind = Kind::new("dungeon: forge fire", 4, flames);

/// A glow for every forge the layout stands against its back wall.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    layout
        .pieces
        .iter()
        .filter_map(|p| match p.furniture {
            Furniture::Prop(prop) if prop == &PROP => Some(Glow {
                kind: &FIRE,
                at: (p.at.0 + 0.7, p.at.1 + DEPTH + 0.02, 0.18),
                front: p.foot.y1,
            }),
            _ => None,
        })
        .collect()
}

const PUMP: Gesture = Gesture::new("dungeon: pump bellows", pump_shape, |_, _, _| {});
const STOKE: Gesture = Gesture::new("dungeon: stoke fire", stoke_shape, stoke_draw);

const USES: Uses = prop(
    &[0.35, 1.25],
    &[
        Action::Solo(act(STOKE, 0.2, 0.35)),
        Action::Solo(act(PUMP, 0.0, 0.3)),
    ],
);

fn pump_shape(m: &Moment) -> Shape {
    let z = [0.95, 0.8, 0.65, 0.8][m.f];
    Shape::one((m.back - 0.1, 0.05, z)).leaning((0.04, 0.0))
}

fn stoke_shape(m: &Moment) -> Shape {
    let f = [0.1, 0.25, 0.4, 0.25][m.f];
    Shape::one((m.back + f - 0.3, 0.1, 0.62)).leaning((0.05, 0.03))
}

fn stoke_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Body {
        let h = a.hand();
        a.rod(
            r,
            (h.0 - 0.08, h.1, h.2),
            (h.0 + 0.55, h.1, h.2 - 0.02),
            0.014,
            IRON,
        );
        a.card(r, (h.0 + 0.55, h.1), (0.03, 0.03), (h.2 - 0.04, h.2), EMBER);
    }
}
