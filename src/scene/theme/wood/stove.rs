//! A cast-iron wood stove with a fire behind its glass, and what agents do at it.

use crate::scene::avatar::draw::canvas;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::{Furniture, Layout};
use crate::scene::props::{Against, Origin, Prop, Side, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{BRASS, EMBER, IRON, RED, disc};
use crate::scene::uses::{Action, Uses, act, prop};

/// The cast iron of the stove's body, a little lighter than its pipe and legs.
const BODY: Rgb = (66, 66, 76);
/// The height of the plate over the firebox, in tiles.
const PLATE: f32 = 0.96;
const KETTLE_SPOUT: Rgb = (214, 214, 208);
const FLAME: [Rgb; 3] = [(214, 56, 28), EMBER, (255, 226, 110)];

pub static PROP: Prop = Prop {
    name: "wood: stove",
    size: (0.9, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.7, 0.9),
        draw: side,
    }),
    uses: USES,
};

/// Where the fire shows on the stove's face, from the stove's back-left
/// corner: its middle across and its bottom edge up.
const WINDOW: (f32, f32) = (0.45, 0.42);

/// The stove from the front, with its door, a kettle on top and a pipe up
/// through the ceiling.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.62;
    for lx in [x + 0.08, x + 0.74] {
        r.cuboid((lx, lx + 0.08), (y + 0.3, y + 0.38), (0.0, 0.2), IRON);
        r.cuboid((lx, lx + 0.08), (y + 0.5, y + 0.58), (0.0, 0.2), IRON);
    }
    r.cuboid((x + 0.04, x + 0.86), (y + 0.3, face), (0.2, 0.9), BODY);
    r.on_front(face, (x + 0.04, x + 0.86), (0.2, 0.26), light(BODY));

    // The door, its glass and bars, and a brass handle.
    r.on_front(face, (x + 0.14, x + 0.76), (0.3, 0.82), dark(BODY));
    r.on_front(face, (x + 0.2, x + 0.7), (WINDOW.1 - 0.04, 0.74), IRON);
    r.on_front(face, (x + 0.24, x + 0.66), (WINDOW.1, 0.7), (30, 14, 10));
    for bx in [x + 0.34, x + 0.45, x + 0.56] {
        r.on_front(face + 0.001, (bx, bx + 0.015), (WINDOW.1, 0.7), IRON);
    }
    r.cuboid(
        (x + 0.72, x + 0.75),
        (face, face + 0.04),
        (0.5, 0.64),
        BRASS,
    );
    r.on_front(face, (x + 0.3, x + 0.6), (0.31, 0.35), (210, 120, 40));
    r.cuboid((x, x + 0.9), (y + 0.28, face + 0.04), (0.9, 0.96), IRON);

    // The pipe has a collar, and the kettle sits on the plate.
    r.cuboid((x + 0.38, x + 0.52), (y + 0.36, y + 0.5), (0.96, 2.1), IRON);
    r.cuboid(
        (x + 0.36, x + 0.54),
        (y + 0.34, y + 0.52),
        (1.3, 1.34),
        BODY,
    );
    kettle(r, (x + 0.12, y + 0.32));
}

fn kettle(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 0.22), (y, y + 0.22), (PLATE, PLATE + 0.2), RED);
    r.cuboid(
        (x + 0.06, x + 0.16),
        (y + 0.06, y + 0.16),
        (PLATE + 0.2, PLATE + 0.25),
        dark(RED),
    );
    r.cuboid(
        (x + 0.22, x + 0.3),
        (y + 0.09, y + 0.13),
        (PLATE + 0.1, PLATE + 0.15),
        KETTLE_SPOUT,
    );
    r.cuboid(
        (x - 0.05, x),
        (y + 0.09, y + 0.13),
        (PLATE + 0.08, PLATE + 0.22),
        IRON,
    );
}

/// The stove side on: its flank with a vent, the plate and the pipe.
pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    for (u0, u1) in [(0.12, 0.2), (0.72, 0.8)] {
        w.block(r, (u0, u1), (y0 + 0.08, y0 + 0.16), (0.0, 0.2), IRON);
        w.block(r, (u0, u1), (y1 - 0.16, y1 - 0.08), (0.0, 0.2), IRON);
    }
    w.block(r, (0.08, 0.86), (y0 + 0.1, y1 - 0.04), (0.2, 0.9), BODY);
    let (a, b) = w.out(0.08, 0.86);
    r.on_front(y1 - 0.04, (a, b), (0.2, 0.26), light(BODY));
    let (v0, v1) = w.out(0.3, 0.64);
    r.on_front(y1 - 0.04, (v0, v1), (0.4, 0.78), dark(BODY));
    let (g0, g1) = w.out(0.36, 0.58);
    r.on_front(y1 - 0.04, (g0, g1), (0.46, 0.5), (30, 14, 10));
    r.on_front(y1 - 0.04, (g0, g1), (0.56, 0.6), (30, 14, 10));
    r.on_front(y1 - 0.04, (g0, g1), (0.66, 0.7), (30, 14, 10));
    w.block(r, (0.04, 0.9), (y0 + 0.08, y1), (0.9, PLATE), IRON);
    let mid = (y0 + y1) / 2.0;
    w.block(
        r,
        (0.14, 0.28),
        (mid - 0.07, mid + 0.07),
        (PLATE, 2.1),
        IRON,
    );
    w.block(r, (0.12, 0.3), (mid - 0.09, mid + 0.09), (1.3, 1.34), BODY);
    let (k0, _) = w.out(0.42, 0.64);
    kettle(r, (k0, mid - 0.11));
}

/// How far forward `y` is, to a sixteenth of a tile, which orders a glow
/// against the pieces round it.
fn sixteenth(y: f32) -> f32 {
    (y * 16.0).round() / 16.0
}

/// Where the stove's own glows go in `layout`: a flickering fire in the
/// glass of every stove on a wall, and a glowing vent on a side-on one.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let mut out = Vec::new();
    for piece in &layout.pieces {
        let foot = piece.foot;
        match piece.furniture {
            Furniture::Prop(p) if *p == PROP => out.push(Glow {
                kind: &FIRE,
                at: (foot.x0 + WINDOW.0, foot.y0 + 0.62 + 0.002, WINDOW.1),
                front: sixteenth(foot.y1),
            }),
            Furniture::Side(p, side) if *p.prop() == PROP => {
                let (x, y) = match side {
                    Side::Left => (foot.x0 + 0.47, foot.y1 - 0.04 + 0.002),
                    Side::Right => (foot.x1 - 0.47, foot.y1 - 0.04 + 0.002),
                };
                out.push(Glow {
                    kind: &VENT,
                    at: (x, y, 0.4),
                    front: sixteenth(foot.y1),
                });
            }
            _ => {}
        }
    }
    out
}

/// The fire behind the door's glass, whose flames lick up and sink back.
pub static FIRE: Kind = Kind::new("wood: stove fire", 4, |theme, scale, frame| {
    canvas(theme, scale, (0.25, 0.4, 0.05), |r| {
        let heights = [
            [0.14, 0.2, 0.1],
            [0.2, 0.12, 0.16],
            [0.11, 0.22, 0.18],
            [0.18, 0.15, 0.22],
        ];
        r.on_front(0.0, (-0.21, 0.21), (0.0, 0.05), (160, 40, 20));
        for (i, flame) in heights[usize::from(frame)].into_iter().enumerate() {
            let x = -0.16 + 0.12 * i as f32;
            r.on_front(0.001, (x, x + 0.1), (0.0, flame * 0.9), FLAME[0]);
            r.on_front(0.002, (x + 0.015, x + 0.085), (0.0, flame * 0.7), FLAME[1]);
            r.on_front(0.003, (x + 0.03, x + 0.07), (0.0, flame * 0.4), FLAME[2]);
        }
        if frame % 2 == 1 {
            disc(r, 0.004, (0.1, 0.24), 0.012, FLAME[2]);
        }
    })
});

/// The glow of the fire through a side-on stove's vent.
pub static VENT: Kind = Kind::new("wood: stove vent", 4, |theme, scale, frame| {
    canvas(theme, scale, (0.2, 0.3, 0.05), |r| {
        let shades = [
            (255, 170, 60),
            (255, 140, 40),
            (255, 190, 80),
            (240, 120, 36),
        ];
        let colour = shades[usize::from(frame)];
        for z in [0.06, 0.16, 0.26] {
            r.on_front(0.0, (-0.11, 0.11), (z - 0.02, z + 0.02), colour);
        }
    })
});

const WARM: gesture::Gesture = gesture::Gesture::bare("wood stove: warm hands", |m| {
    let bob = [0.0, 0.015, 0.0, -0.015][m.f];
    Shape::both([(0.3, 0.12, 0.86 + bob), (0.3, -0.12, 0.86 - bob)])
});

const STOKE: gesture::Gesture = gesture::Gesture::new("wood stove: stoke", shape_stoke, draw_poker);

pub const USES: Uses = prop(
    &[0.45],
    &[
        Action::Solo(act(WARM, 0.0, 0.4)),
        Action::Solo(act(STOKE, 0.0, 0.4)),
        Action::Solo(act(gesture::WATCH, 0.0, 0.5)),
    ],
);

const POKE: [f32; 4] = [0.0, 0.14, 0.24, 0.08];

fn shape_stoke(m: &Moment) -> Shape {
    Shape::one((0.12 + POKE[m.f] * 0.5, 0.12, 0.62)).leaning((0.04, 0.04))
}

fn draw_poker(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Body {
        return;
    }
    let hand = a.hand();
    let tip = (hand.0 + 0.2 + POKE[a.f()], hand.1 - 0.02, hand.2 + 0.02);
    a.rod(r, (hand.0 - 0.06, hand.1, hand.2), tip, 0.012, IRON);
    a.rod(
        r,
        (hand.0 - 0.1, hand.1, hand.2 - 0.02),
        (hand.0 - 0.04, hand.1, hand.2),
        0.02,
        BRASS,
    );
}
