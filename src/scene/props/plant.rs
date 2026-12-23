//! A potted plant.

use crate::scene::layout::Tiles;
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "plant",
    size: (1.1, 0.5),
    origin: Origin::Centre,
    front: draw,
    side: Some(SideView {
        size: (0.7, 0.9),
        draw: side,
    }),
    uses: uses::NONE,
};

const FROND: Rgb = (104, 178, 82);
const LEAF: Rgb = (52, 124, 66);
const POT: Rgb = (186, 98, 64);

/// A potted plant in the middle of the floor `w` stands on.
pub fn side(r: &mut Raster, w: Against) {
    let Tiles { x0, x1, y0, y1 } = w.foot;
    draw(r, ((x0 + x1) / 2.0, (y0 + y1) / 2.0));
}

/// A potted plant with its middle at `(cx, cy)`: a clay pot with fronds
/// fanning up out of it. It looks the same from any side.
pub fn draw(r: &mut Raster, (cx, cy): (f32, f32)) {
    r.cuboid((cx - 0.2, cx + 0.2), (cy - 0.2, cy + 0.2), (0.0, 0.4), POT);
    r.on_front(cy + 0.2, (cx - 0.2, cx + 0.2), (0.12, 0.17), dark(POT));
    r.cuboid(
        (cx - 0.24, cx + 0.24),
        (cy - 0.24, cy + 0.24),
        (0.4, 0.48),
        light(POT),
    );
    r.flat(
        (cx - 0.19, cx + 0.19),
        (cy - 0.19, cy + 0.19),
        0.48,
        (84, 58, 40),
    );

    // Each frond runs from the soil to its tip, widest a little past halfway.
    let mut frond = |y: f32, (bx, tx, tz): (f32, f32, f32), w: f32, colour: Rgb| {
        let (x0, z0) = (cx + bx, 0.48);
        let (x1, z1) = (cx + tx, tz);
        let (dx, dz) = (x1 - x0, z1 - z0);
        let len = (dx * dx + dz * dz).sqrt();
        let (nx, nz) = (-dz / len * w, dx / len * w);
        let (mx, mz) = (x0 + dx * 0.55, z0 + dz * 0.55);
        let corners = [
            (x0, y, z0),
            (mx + nx, y, mz + nz),
            (x1, y, z1),
            (mx - nx, y, mz - nz),
        ];
        r.quad(corners, colour);
    };
    for tip in [
        (-0.05, -0.48, 1.1),
        (0.05, 0.48, 1.15),
        (0.0, -0.05, SHARED_Z),
    ] {
        frond(cy - 0.05, tip, 0.13, LEAF);
    }
    for tip in [
        (-0.04, -0.36, 1.32),
        (0.04, 0.34, 1.4),
        (-0.06, -0.3, 0.86),
        (0.06, 0.32, 0.9),
    ] {
        frond(cy + 0.05, tip, 0.11, FROND);
    }
    frond(cy + 0.12, (0.0, 0.12, 1.22), 0.08, light(FROND));
}
