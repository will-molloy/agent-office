//! A reading table.

use crate::scene::desk::DESK_TOP;
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "reading table",
    size: (1.7, 0.8),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.7, 0.8),
        draw: side,
    }),
    uses: uses::NONE,
};

const BINDER: Rgb = (170, 60, 60);

/// A reading table with a shelf of books along its back, papers to read and
/// an open binder.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for (lx, ly) in [
        (x + 0.05, y + 0.05),
        (x + 1.57, y + 0.05),
        (x + 0.05, y + 0.67),
        (x + 1.57, y + 0.67),
    ] {
        r.cuboid(
            (lx, lx + 0.08),
            (ly, ly + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(p.wood),
        );
    }
    r.cuboid(
        (x, x + 1.7),
        (y, y + 0.8),
        (DESK_TOP - 0.08, DESK_TOP),
        p.wood,
    );
    let z = DESK_TOP;
    r.cuboid((x, x + 1.7), (y, y + 0.12), (z, SHARED_Z), dark(p.wood));
    r.cuboid((x, x + 1.7), (y, y + 0.26), (1.28, 1.32), p.wood);
    for (i, &book) in p.books[..4].iter().enumerate() {
        let bx = x + 0.15 + i as f32 * 0.17;
        let top = 1.52 - (i % 2) as f32 * 0.05;
        r.cuboid((bx, bx + 0.13), (y + 0.04, y + 0.24), (1.32, top), book);
    }
    for (i, height) in [0.3, 0.18, 0.4].into_iter().enumerate() {
        let px = x + 0.12 + i as f32 * 0.42;
        r.cuboid(
            (px, px + 0.34),
            (y + 0.2, y + 0.5),
            (z, z + height),
            p.paper,
        );
        let line = (z + height * 0.5, z + height * 0.5 + 0.02);
        r.on_front(y + 0.5, (px, px + 0.34), line, p.print);
    }
    r.cuboid(
        (x + 1.32, x + 1.6),
        (y + 0.25, y + 0.55),
        (z, z + 0.03),
        BINDER,
    );
    r.flat(
        (x + 1.35, x + 1.57),
        (y + 0.28, y + 0.52),
        z + 0.03,
        p.paper,
    );
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let legs = [
        (0.05, y0 + 0.05),
        (0.67, y0 + 0.05),
        (0.05, y1 - 0.13),
        (0.67, y1 - 0.13),
    ];
    for (u, y) in legs {
        w.block(
            r,
            (u, u + 0.08),
            (y, y + 0.08),
            (0.0, DESK_TOP - 0.08),
            dark(p.wood),
        );
    }
    w.block(r, (0.0, 0.8), (y0, y1), (DESK_TOP - 0.08, DESK_TOP), p.wood);
    let z = DESK_TOP;
    w.block(r, (0.0, 0.12), (y0, y1), (z, SHARED_Z), dark(p.wood));
    w.block(r, (0.0, 0.26), (y0, y1), (1.28, 1.32), p.wood);
    for (i, &book) in p.books[..4].iter().enumerate() {
        let by = y0 + 0.15 + i as f32 * 0.17;
        let top = 1.52 - (i % 2) as f32 * 0.05;
        w.block(r, (0.04, 0.24), (by, by + 0.13), (1.32, top), book);
    }
    for (i, height) in [0.3, 0.18, 0.4].into_iter().enumerate() {
        let py = y0 + 0.12 + i as f32 * 0.42;
        w.block(r, (0.25, 0.6), (py, py + 0.34), (z, z + height), p.paper);
    }
    w.block(r, (0.3, 0.6), (y1 - 0.38, y1 - 0.1), (z, z + 0.03), BINDER);
    let (b0, b1) = w.out(0.33, 0.57);
    r.flat((b0, b1), (y1 - 0.35, y1 - 0.13), z + 0.03, p.paper);
}
