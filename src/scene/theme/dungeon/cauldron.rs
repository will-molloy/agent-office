//! A bubbling cauldron over a fire. The still drawing holds the pot and the
//! logs, and a glow draws the flames under it and the bubbles over it.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::gesture::Gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::Shape;
use crate::scene::glow::{Glow, Kind};
use crate::scene::layout::{Furniture, Layout};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::Theme;
use crate::scene::theme::dungeon::art::{EMBER, IRON};
use crate::scene::uses::{Action, Uses, act, prop};

const BREW: Rgb = (110, 214, 96);
const LEG: f32 = 0.3;

/// How high the pot's rim stands.
const RIM: f32 = 0.8;

pub static PROP: Prop = Prop {
    name: "dungeon: cauldron",
    size: (1.0, 0.8),
    origin: Origin::Centre,
    front: draw,
    side: Some(SideView {
        size: (0.8, 1.0),
        draw: side,
    }),
    uses: USES,
};

fn side(r: &mut Raster, w: Against) {
    let t = w.foot;
    draw(r, ((t.x0 + t.x1) / 2.0, (t.y0 + t.y1) / 2.0));
}

/// A pot on three legs over logs, with its middle at `(cx, cy)`.
fn draw(r: &mut Raster, (cx, cy): (f32, f32)) {
    let wood = r.palette.wood;
    let stone = r.palette.shell.wall_alt;
    r.cuboid(
        (cx - 0.4, cx + 0.4),
        (cy - 0.3, cy + 0.3),
        (0.0, 0.05),
        stone,
    );
    for dy in [-0.1, 0.12] {
        r.cuboid(
            (cx - 0.3, cx + 0.3),
            (cy + dy - 0.04, cy + dy + 0.04),
            (0.05, 0.12),
            dark(wood),
        );
        r.cuboid(
            (cx - 0.3, cx - 0.2),
            (cy + dy - 0.04, cy + dy + 0.04),
            (0.05, 0.12),
            EMBER,
        );
        r.cuboid(
            (cx + 0.2, cx + 0.3),
            (cy + dy - 0.04, cy + dy + 0.04),
            (0.05, 0.12),
            EMBER,
        );
    }
    for lx in [cx - 0.3, cx + 0.22] {
        r.cuboid(
            (lx, lx + 0.08),
            (cy + 0.1, cy + 0.18),
            (0.05, LEG + 0.05),
            dark(IRON),
        );
    }
    let at = (cx, cy);
    round(r, at, (0.26, 0.2), (LEG + 0.02, 0.44), dark(IRON));
    round(r, at, (0.4, 0.3), (0.44, 0.68), IRON);
    r.on_front(cy + 0.3, (cx - 0.16, cx - 0.1), (0.48, 0.64), light(IRON));
    round(r, at, (0.33, 0.25), (0.68, 0.74), dark(IRON));
    round(r, at, (0.4, 0.3), (0.74, RIM), light(IRON));
    round(r, at, (0.31, 0.22), (RIM, RIM), BREW);
    round(
        r,
        (cx - 0.04, cy - 0.02),
        (0.12, 0.08),
        (RIM, RIM),
        light(BREW),
    );
    for hx in [cx - 0.44, cx + 0.4] {
        r.cuboid((hx, hx + 0.04), (cy - 0.03, cy + 0.03), (0.62, 0.72), IRON);
    }
}

/// A round shape with its middle at `(cx, cy)`, `rx` and `ry` tiles across
/// and down from it, drawn as five slices from back to front. It is flat when
/// its two heights are the same.
fn round(r: &mut Raster, (cx, cy): (f32, f32), (rx, ry): (f32, f32), zs: (f32, f32), c: Rgb) {
    const SLICES: [(f32, f32, f32); 5] = [
        (-1.0, -0.72, 0.5),
        (-0.72, -0.36, 0.8),
        (-0.36, 0.36, 1.0),
        (0.36, 0.72, 0.8),
        (0.72, 1.0, 0.5),
    ];
    for (y0, y1, half) in SLICES {
        let xs = (cx - rx * half, cx + rx * half);
        let ys = (cy + ry * y0, cy + ry * y1);
        if zs.0 < zs.1 {
            r.cuboid(xs, ys, zs, c);
        } else {
            r.flat(xs, ys, zs.1, c);
        }
    }
}

/// The fire and the bubbles, and the reach of a stirring spoon.
fn fire(theme: &Theme, scale: Scale, frame: u8) -> Sprite {
    let [outer, mid, core] = theme.palette.shell.fire;
    canvas(theme, scale, (0.5, 1.2, 0.0), |r| {
        let f = usize::from(frame);
        for (i, dx) in [-0.2f32, -0.05, 0.1, 0.22].into_iter().enumerate() {
            let h = 0.1 + 0.05 * ((i + f) % 3) as f32;
            let w = 0.05;
            r.cuboid((dx - w, dx + w), (0.0, 0.02), (0.07, 0.07 + h), outer);
            r.cuboid(
                (dx - w + 0.02, dx + w - 0.02),
                (0.0, 0.02),
                (0.07, 0.07 + h * 0.7),
                mid,
            );
            r.cuboid(
                (dx - 0.01, dx + 0.01),
                (0.0, 0.02),
                (0.07, 0.07 + h * 0.35),
                core,
            );
        }
        let bubbles = [(-0.18, 0), (0.05, 1), (0.2, 2), (-0.02, 3)];
        for (bx, phase) in bubbles {
            let age = (f + phase) % 4;
            let z = 0.8 + 0.035 * age as f32;
            let s = 0.025 + 0.012 * age as f32;
            if age < 3 {
                r.cuboid(
                    (bx - s, bx + s),
                    (-0.12, -0.08),
                    (z, z + s * 2.0),
                    light(BREW),
                );
            } else {
                r.cuboid(
                    (bx - 0.03, bx + 0.03),
                    (-0.12, -0.1),
                    (z, z + 0.02),
                    light(light(BREW)),
                );
            }
        }
    })
}

pub static FIRE: Kind = Kind::new("dungeon: cauldron fire", 4, fire);

/// A glow for every cauldron the layout stands.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    layout
        .pieces
        .iter()
        .filter_map(|p| {
            let there = match p.furniture {
                Furniture::Prop(prop) => prop == &PROP,
                Furniture::Side(prop, _) => prop.prop() == &PROP,
                _ => false,
            };
            there.then(|| {
                let t = p.foot;
                Glow {
                    kind: &FIRE,
                    at: ((t.x0 + t.x1) / 2.0, (t.y0 + t.y1) / 2.0 + 0.3, 0.0),
                    front: t.y1,
                }
            })
        })
        .collect()
}

const STIR: Gesture = Gesture::new("dungeon: stir cauldron", stir_shape, stir_draw);

const USES: Uses = prop(&[0.5], &[Action::Solo(act(STIR, 0.0, 0.7))]);

fn stir_shape(m: &crate::scene::gesture::shape::Moment) -> Shape {
    let u = [-0.15, 0.0, 0.15, 0.0][m.f];
    let f = m.back + [0.0, 0.1, 0.0, -0.1][m.f];
    Shape::one((f, u, 0.95)).leaning((0.06, 0.04))
}

fn stir_draw(a: &Actor, r: &mut Raster, layer: Layer) {
    if layer == Layer::Front {
        let h = a.hand();
        a.rod(r, h, (h.0 + 0.1, h.1 * 0.5, 0.62), 0.02, r.palette.wood);
    }
}
