//! A copier.

use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, dark, light};
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "printer",
    size: (0.7, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.7, 0.5),
        draw: side,
    }),
    uses: uses::NONE,
};

/// A floor-standing copier: paper drawers, the printer, then the scanner lid.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.7), (y, y + 0.5), (0.0, 0.9), dark(p.metal));
    for drawer in 0..2 {
        let z = 0.12 + drawer as f32 * 0.38;
        r.on_front(y + 0.5, (x + 0.06, x + 0.64), (z, z + 0.3), p.metal);
        r.on_front(y + 0.5, (x + 0.27, x + 0.43), (z + 0.2, z + 0.24), p.dark);
    }
    let body = ((x + 0.02, x + 0.68), (y + 0.02, y + 0.48));
    r.cuboid(body.0, body.1, (0.9, 1.45), light(p.metal));
    r.on_front(y + 0.48, (x + 0.12, x + 0.58), (1.08, 1.13), p.dark);
    r.on_front(y + 0.48, (x + 0.12, x + 0.5), (1.13, 1.16), p.paper);
    r.on_front(y + 0.48, (x + 0.52, x + 0.6), (1.3, 1.34), p.on);
    r.cuboid(body.0, body.1, (1.45, SHARED_Z), p.metal);
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.5), (y0, y1), (0.0, 0.9), dark(p.metal));
    let (d0, d1) = w.out(0.08, 0.42);
    r.on_front(y1, (d0, d1), (0.12, 0.8), p.metal);
    let body = ((0.02, 0.48), (y0 + 0.02, y1 - 0.02));
    w.block(r, body.0, body.1, (0.9, 1.45), light(p.metal));
    w.block(r, (0.1, 0.4), (y1 - 0.02, y1 + 0.12), (1.0, 1.04), p.dark);
    let (p0, p1) = w.out(0.14, 0.36);
    r.flat((p0, p1), (y1 - 0.02, y1 + 0.1), 1.04, p.paper);
    w.block(r, body.0, body.1, (1.45, SHARED_Z), p.metal);
    let (k0, k1) = w.out(0.3, 0.44);
    r.flat((k0, k1), (y0 + 0.1, y0 + 0.3), SHARED_Z, p.dark);
    let (l0, l1) = w.out(0.36, 0.42);
    r.flat((l0, l1), (y0 + 0.14, y0 + 0.2), SHARED_Z, p.on);
}
