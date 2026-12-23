//! Filing cabinets, from the front and side on, and what agents do at them.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, light};
use crate::scene::uses::{Action, Uses, act, prop};

const FOLDER: Rgb = (214, 170, 96);

/// Two filing cabinets at desk height, with folders on top to read.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for i in 0..2 {
        let cx = x + i as f32 * 0.68;
        r.cuboid((cx, cx + 0.62), (y, y + 0.55), (0.0, DESK_TOP), p.metal);
        for drawer in 0..2 {
            let z = 0.06 + drawer as f32 * 0.36;
            r.on_front(
                y + 0.55,
                (cx + 0.06, cx + 0.56),
                (z, z + 0.3),
                light(p.metal),
            );
            r.on_front(
                y + 0.55,
                (cx + 0.24, cx + 0.38),
                (z + 0.2, z + 0.24),
                p.dark,
            );
        }
        let folder = (DESK_TOP, DESK_TOP + 0.06);
        r.cuboid((cx + 0.1, cx + 0.42), (y + 0.08, y + 0.3), folder, FOLDER);
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    for i in 0..2 {
        let cy = w.foot.y0 + i as f32 * 0.68;
        w.block(r, (0.0, 0.55), (cy, cy + 0.62), (0.0, DESK_TOP), p.metal);
        let (e0, e1) = w.out(0.06, 0.49);
        r.on_front(cy + 0.62, (e0, e1), (0.06, DESK_TOP - 0.06), light(p.metal));
        for drawer in 0..2 {
            let z = 0.06 + drawer as f32 * 0.36;
            w.block(
                r,
                (0.55, 0.6),
                (cy + 0.24, cy + 0.38),
                (z + 0.2, z + 0.24),
                p.dark,
            );
        }
        let folder = (DESK_TOP, DESK_TOP + 0.06);
        w.block(r, (0.08, 0.3), (cy + 0.1, cy + 0.42), folder, FOLDER);
    }
}

/// How far in front of an agent at the cabinets their pulled-out drawer's front is, in tiles.
const DRAWER_OUT: f32 = 0.06;

/// A gesture at the filing cabinets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    OpenDrawer,
    FlipFiles,
}

pub static PROP: Prop = Prop {
    name: "cabinets",
    size: (1.3, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.3, 0.55),
        draw: side,
    }),
    uses: USES,
};

const OPEN_DRAWER: gesture::Gesture = gesture::Gesture::new(
    "cabinets: open drawer",
    |m| shape(Gesture::OpenDrawer, m),
    |a, r, layer| draw(Gesture::OpenDrawer, a, r, layer),
);

const FLIP_FILES: gesture::Gesture = gesture::Gesture::new(
    "cabinets: flip files",
    |m| shape(Gesture::FlipFiles, m),
    |a, r, layer| draw(Gesture::FlipFiles, a, r, layer),
);

pub const USES: Uses = prop(
    &[0.31, 0.99],
    &[
        Action::Solo(act(OPEN_DRAWER, 0.3, 0.3)),
        Action::Solo(act(FLIP_FILES, 0.3, 0.3)),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let (f, back) = (m.f, m.back);
    match g {
        Gesture::OpenDrawer => {
            let pull = [
                (0.02, -0.26, 0.6),
                (0.02, -0.26, 0.6),
                (0.1, -0.27, 0.8),
                (0.08, -0.25, 0.78),
            ];
            let (df, u, z) = pull[f];
            Shape::other((DRAWER_OUT + df, u, z))
        }
        Gesture::FlipFiles => {
            let turning = [
                (0.02, -0.12, 0.04),
                (0.06, -0.2, 0.1),
                (0.04, -0.3, 0.08),
                (0.02, -0.12, 0.04),
            ];
            let (df, u, dz) = turning[f];
            let held = (back + 0.02, -0.46, DESK_TOP + 0.04);
            Shape::both([(back + df, u, DESK_TOP + dz), held]).leaning((0.04, 0.04))
        }
    }
}

/// Draws the drawer or folder `g` opens, behind the body.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    match g {
        Gesture::OpenDrawer => drawer(a, r, a.back()),
        Gesture::FlipFiles => folder(a, r, a.back(), a.f()),
    }
}

/// The cabinet's top drawer pulled out, with files standing in it.
fn drawer(a: &Actor, r: &mut Raster, back: f32) {
    let pal = r.palette;
    let (f0, f1) = (DRAWER_OUT, back);
    let mid = a.across();
    let (u0, u1) = (mid - 0.25, mid + 0.25);
    let (z0, z1) = (0.42, 0.72);
    a.block(r, (f0, f1), (u0, u1), (z0, z1), light(pal.metal));
    let inset = 0.04;
    let p = a.at(f0 + inset, u0 + inset, z1);
    let q = a.at(f1 - inset, u1 - inset, z1);
    let (xs, ys) = ((p.0.min(q.0), p.0.max(q.0)), (p.1.min(q.1), p.1.max(q.1)));
    r.flat(xs, ys, z1, pal.metal);
    for (i, tab) in [pal.paper, FOLDER, pal.paper].into_iter().enumerate() {
        let tf = f0 + 0.06 + i as f32 * 0.06;
        let zs = (z1 - 0.06, z1 + 0.04 + 0.02 * (i % 2) as f32);
        a.block(r, (tf, tf + 0.03), (u0 + 0.06, u1 - 0.06), zs, tab);
    }
    let (hx, hy, _) = a.at(f0, mid, 0.0);
    let near = if a.side() { (0.04, 0.12) } else { (0.12, 0.04) };
    let ys = (hy - near.1 / 2.0, hy + near.1 / 2.0);
    r.cuboid((hx - near.0, hx + near.0), ys, (0.58, 0.62), pal.dark);
}

/// An open folder on the cabinet's top, a page turning over on frame `f`.
fn folder(a: &Actor, r: &mut Raster, back: f32, f: usize) {
    let p = r.palette;
    let (f0, f1) = (back + 0.04, back + 0.3);
    let mid = a.across();
    let z = DESK_TOP + 0.06;
    a.block(r, (f0, f1), (mid - 0.2, mid + 0.2), (z, z + 0.01), FOLDER);
    let (pages, leaf) = ((f0 + 0.02, f1 - 0.02), (z + 0.01, z + 0.02));
    a.block(r, pages, (mid - 0.18, mid - 0.01), leaf, p.paper);
    a.block(r, pages, (mid + 0.01, mid + 0.18), leaf, p.paper);
    if matches!(f, 1 | 2) {
        let lift = if f == 1 { 0.1 } else { 0.06 };
        let u = if f == 1 { mid + 0.02 } else { mid - 0.1 };
        let page = (f0 + 0.03, f1 - 0.03);
        a.block(r, page, (u, u + 0.06), (z + 0.02, z + lift), light(p.paper));
    }
}
