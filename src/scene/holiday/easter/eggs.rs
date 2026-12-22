//! Painted eggs lying on the floor, at most one in each stretch of it.
//!
//! An egg lies only where nothing else does: clear of furniture, of the places
//! agents use, of the lane they come in by and of every rug. Everything lies
//! on the art pixel grid and in floor coordinates, so the eggs keep their
//! shape and stay put at every zoom and pan.

use crate::domain::room::Room;
use crate::scene::holiday::spots::{clear, off_rugs};
use crate::scene::layout::{Layout, Tiles};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Y, hash};

const WHITE: Rgb = (252, 250, 244);

/// The pastels an egg is painted in, each with the colour of its markings.
const PAINT: [(Rgb, Rgb); 5] = [
    ((250, 164, 190), WHITE),
    ((160, 206, 250), (250, 224, 120)),
    ((250, 226, 120), (240, 140, 170)),
    ((176, 232, 164), WHITE),
    ((204, 174, 244), (250, 224, 120)),
];

/// An egg's rows, top first. A body pixel is a `p`, a marking an `m`, and the
/// shaded underside a `d`.
const EGG: [&str; 5] = [".pp.", "pppp", "mmmm", "pppp", ".dd."];

/// The same egg with its marking as dots.
const DOTTED: [&str; 5] = [".pp.", "pmpp", "pppp", "ppmp", ".dd."];

/// How big a stretch of floor with at most one egg in it is, across and front
/// to back, in tiles.
const CELL: (f32, f32) = (1.5, 1.25);

/// An egg's width and its depth on the floor, in art pixels.
const SIZE: (i32, i32) = (4, 5);

/// Draws each egg that lies in a clear spot of `layout`'s floor. Each room
/// scatters them differently.
pub fn floor(r: &mut Raster, layout: &Layout) {
    let camera = &layout.camera;
    let cols = (camera.floor_w / CELL.0).floor() as i32;
    let rows = (camera.depth / CELL.1).floor() as i32;
    let salt = Room::ALL.iter().position(|&room| room == camera.room);
    let salt = 1000 * salt.unwrap_or_default() as i32;
    for row in 0..rows {
        for col in 0..cols {
            let h = hash(col + salt, row);
            if h.is_multiple_of(3) {
                continue;
            }

            // The egg's top-left pixel, anywhere in the stretch with a pixel to spare.
            let span = |cell: f32, px: f32| ((cell * px) as i32 - SIZE.0 - 1).max(1) as u32;
            let (cell_x, cell_y) = ((CELL.0 * 16.0) as i32, (CELL.1 * 12.0) as i32);
            let px = col * cell_x + ((h >> 4) % span(CELL.0, 16.0)) as i32;
            let py = row * cell_y + ((h >> 12) % span(CELL.1, 12.0)) as i32;
            let foot = Tiles::new(
                (px as f32 * PX_X, (px + SIZE.0) as f32 * PX_X),
                (py as f32 * PX_Y, (py + SIZE.1) as f32 * PX_Y),
            );
            if clear(layout, &foot) && off_rugs(layout, &foot) {
                let (paint, marking) = PAINT[(h >> 20) as usize % PAINT.len()];
                let rows = if h & 0x100 == 0 { EGG } else { DOTTED };
                lay(r, (px, py), rows, (paint, marking));
            }
        }
    }
}

/// Draws an egg of `rows` whose top-left pixel is `(px, py)`, painted `paint`
/// with `marking`.
fn lay(r: &mut Raster, (px, py): (i32, i32), rows: [&str; 5], (paint, marking): (Rgb, Rgb)) {
    for (dy, line) in rows.into_iter().enumerate() {
        for (dx, c) in line.chars().enumerate() {
            let colour = match c {
                'p' => paint,
                'm' => marking,
                'd' => dark(paint),
                _ => continue,
            };
            let x = (px + dx as i32) as f32 * PX_X;
            let y = (py + dy as i32) as f32 * PX_Y;
            r.flat((x, x + PX_X), (y, y + PX_Y), 0.0, colour);
        }
    }

    // A glint on the shoulder.
    let x = (px + 1) as f32 * PX_X;
    let y = py as f32 * PX_Y;
    r.flat((x, x + PX_X), (y, y + PX_Y), 0.0, light(paint));
}
