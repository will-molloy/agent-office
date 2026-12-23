//! An easel.

use crate::scene::props::{Origin, Prop, SHARED_Z};
use crate::scene::raster::Raster;
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "easel",
    size: (0.75, 0.3),
    origin: Origin::Stem(0.2),
    front,
    side: None,
    uses: uses::NONE,
};

/// An easel with its mast's foot at `(x, y)`, holding a landscape sketch.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    r.cuboid((x, x + 0.05), (y - 0.1, y - 0.05), (0.0, SHARED_Z), p.wood);
    r.cuboid(
        (x + 0.12, x + 0.17),
        (y - 0.1, y - 0.05),
        (0.0, SHARED_Z),
        p.wood,
    );
    r.cuboid((x - 0.3, x + 0.45), (y, y + 0.05), (0.7, 1.45), p.paper);
    let face = y + 0.05;
    r.on_front(face, (x - 0.24, x + 0.39), (1.05, 1.4), (130, 190, 240));
    r.on_front(face, (x - 0.24, x + 0.39), (0.76, 1.05), (110, 190, 100));
    r.on_front(face, (x - 0.14, x - 0.02), (1.2, 1.32), (250, 210, 80));
}
