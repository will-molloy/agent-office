//! A bookshelf.

use crate::scene::raster::{BOOKS, Raster, WOOD};

/// A bookshelf of three shelves of books.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    r.cuboid((x, x + 1.6), (y, y + 0.4), (0.0, 1.6), WOOD);
    for shelf in 0..3 {
        let z = 0.12 + shelf as f32 * 0.5;
        for (i, book) in BOOKS.into_iter().enumerate() {
            let bx = x + 0.12 + i as f32 * 0.28;
            let top = z + 0.36 - (i % 2) as f32 * 0.06;
            r.on_front(y + 0.4, (bx, bx + 0.2), (z, top), book);
        }
    }
}
