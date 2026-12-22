//! A cord hung in swags along the top of the back wall.
//!
//! Everything is laid on the art pixel grid, so the swags keep their shape at
//! every zoom, and they stay put when the view pans.

use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

/// How wide a swag is between its pins, in art pixels, and how far it sags.
pub const SPAN_PX: i32 = 24;
const SAG_PX: f32 = 3.0;

/// Where the cord's top edge starts, in art pixels up from the floor.
const TOP_PX: i32 = 26;

/// The swags that fit a wall `w` tiles wide, centred: how many, and where the
/// first pin stands in art pixels.
pub fn layout(w: f32) -> (i32, i32) {
    let room = (w * 16.0).floor() as i32;
    (room / SPAN_PX, (room % SPAN_PX) / 2)
}

/// How many art pixels the cord has dropped by `at` pixels along a swag.
fn drop(at: i32) -> i32 {
    let t = at as f32 / SPAN_PX as f32;
    (SAG_PX * 4.0 * t * (1.0 - t)).round() as i32
}

/// The cord's bottom and top edge at art pixel `px` across the wall, in tiles
/// up, when a swag starts at `start`.
pub fn row(px: i32, start: i32) -> (f32, f32) {
    let top = TOP_PX - drop((px - start).rem_euclid(SPAN_PX));
    ((top - 1) as f32 * PX_Z, top as f32 * PX_Z)
}

/// Draws the cord of `count` swags from art pixel `start`, each pixel's colour from `colour`.
pub fn cord(r: &mut Raster, (count, start): (i32, i32), colour: impl Fn(i32) -> Rgb) {
    for px in start..start + count * SPAN_PX + 1 {
        let (z0, z1) = row(px, start);
        let x = px as f32 * PX_X;
        r.on_front(0.0, (x, x + PX_X), (z0, z1), colour(px - start));
    }
}

/// The pins' art pixels across the wall, which a swag starts and ends at.
pub fn pins((count, start): (i32, i32)) -> impl Iterator<Item = i32> {
    (0..=count).map(move |k| start + k * SPAN_PX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swags_fill_the_wall_and_leave_equal_margins() {
        assert_eq!(layout(12.5), (8, 4));
        assert_eq!(layout(2.0), (1, 4));
    }

    #[test]
    fn the_cord_sags_between_pins_and_every_swag_hangs_alike() {
        let rows: Vec<(f32, f32)> = (0..=SPAN_PX).map(|px| row(px, 0)).collect();

        assert_eq!(rows[0], rows[SPAN_PX as usize]);
        assert_eq!((rows[0].1 * 12.0).round(), 26.0);
        assert_eq!((rows[12].1 * 12.0).round(), 23.0);
        assert_eq!(row(5 + 3 * SPAN_PX, 5), row(5, 5));
    }
}
