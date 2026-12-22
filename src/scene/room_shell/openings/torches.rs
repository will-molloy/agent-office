//! A banner in the room's colour hanging between two torches.
//!
//! The banner and the torches' sconces are part of the still wall. Each
//! torch's flame is a glow over its cup.

use crate::scene::glow::{Glow, flame};
use crate::scene::raster::{P3, Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};
use crate::scene::room_shell::openings::Face;

/// Where the opening's middle is across the slot, in tiles.
const MIDDLE: f32 = 0.8;

/// How far each torch stands from the opening's middle, in art pixels: the
/// left edge of its middle column.
const TORCH_LEFT: i32 = -13;
const TORCH_RIGHT: i32 = 12;

/// The height of each torch's cup rim, where its flame starts, in art pixels
/// above the floor.
const RIM: i32 = 16;

/// The banner's half width, and where its rod and its cloth start, in art pixels.
const HALF: i32 = 6;
const ROD: i32 = 23;
const TAILS: i32 = 7;

/// The opening's middle, snapped to an art pixel, whose left edge is at `x` tiles.
fn middle(x: f32) -> i32 {
    ((x + MIDDLE) / PX_X).round() as i32
}

/// Draws the banner and the sconces of the opening whose left edge is `x`
/// tiles along the wall. The banner is `colour`.
pub fn draw(r: &mut Raster, x: f32, colour: Rgb) {
    let c = middle(x);
    banner(r, c, colour);
    sconce(r, c + TORCH_LEFT);
    sconce(r, c + TORCH_RIGHT);
}

/// The two lines of the banner's cloth of the opening whose left edge is `x`
/// tiles along the wall, one over the other, inside its edges and hem.
pub fn lines(x: f32) -> [Face; 2] {
    let c = middle(x);
    let (left, _, top) = point(c - HALF + 1, ROD - 1);
    let (right, _, between) = point(c + HALF - 1, TAILS + 9);
    let (_, _, bottom) = point(0, TAILS + 4);
    [
        ((left, right), (between, top)),
        ((left, right), (bottom, between)),
    ]
}

/// The flames of the opening whose left edge is `x` tiles along the wall.
pub fn glows(x: f32) -> [Glow; 2] {
    let c = middle(x);
    [c + TORCH_LEFT, c + TORCH_RIGHT].map(|left| Glow {
        kind: &flame::KIND,
        at: point(left, RIM),
        front: 0.0,
    })
}

/// The point on the wall at `x` art pixels along it and `z` up.
fn point(x: i32, z: i32) -> P3 {
    (x as f32 * PX_X, 0.0, z as f32 * PX_Z)
}

/// Fills `xs` by `zs`, in art pixels along the wall and up from the floor.
fn fill(r: &mut Raster, (x0, x1): (i32, i32), (z0, z1): (i32, i32), colour: Rgb) {
    let (x0, _, z0) = point(x0, z0);
    let (x1, _, z1) = point(x1, z1);
    r.on_front(0.0, (x0, x1), (z0, z1), colour);
}

/// A banner `HALF` art pixels either side of `c`, hung from a rod, in
/// `colour`: a lit hem under the rod, darker edges, a diamond and two tails.
fn banner(r: &mut Raster, c: i32, colour: Rgb) {
    let iron = r.palette.shell.iron;
    let (left, right) = (c - HALF, c + HALF);
    fill(r, (left - 2, right + 2), (ROD, ROD + 1), iron);
    fill(r, (left - 2, left - 1), (ROD + 1, ROD + 2), light(iron));
    fill(r, (right + 1, right + 2), (ROD + 1, ROD + 2), light(iron));
    fill(r, (left, right), (TAILS + 3, ROD), colour);
    for (a, b) in [(left, c - 2), (c + 2, right)] {
        fill(r, (a, b), (TAILS, TAILS + 3), colour);
        fill(r, (a, b), (TAILS, TAILS + 1), dark(colour));
    }
    fill(r, (left, right), (ROD - 1, ROD), light(colour));
    fill(r, (left, left + 1), (TAILS, ROD), dark(colour));
    fill(r, (right - 1, right), (TAILS, ROD), dark(colour));
    fill(
        r,
        (left + 1, right - 1),
        (TAILS + 3, TAILS + 4),
        dark(colour),
    );
    let emblem = light(light(colour));
    for (row, half) in [1, 2, 3, 2, 1].into_iter().enumerate() {
        let z = 15 + row as i32;
        fill(r, (c - half, c + half), (z, z + 1), emblem);
    }
}

/// A torch whose middle column's left edge is `left` art pixels along the
/// wall: a wooden haft in an iron ring and socket, under an iron cup.
fn sconce(r: &mut Raster, left: i32) {
    let p = r.palette;
    let (iron, wood) = (p.shell.iron, p.wood);
    fill(r, (left - 2, left + 3), (5, 7), iron);
    fill(r, (left - 1, left + 2), (7, RIM - 4), dark(wood));
    fill(r, (left - 1, left), (7, RIM - 4), wood);
    fill(r, (left - 2, left + 3), (10, 11), iron);
    fill(r, (left - 1, left + 2), (RIM - 4, RIM - 3), iron);
    fill(r, (left - 2, left + 3), (RIM - 3, RIM - 1), iron);
    fill(r, (left - 2, left - 1), (RIM - 3, RIM - 1), light(iron));
    fill(r, (left - 3, left + 4), (RIM - 1, RIM), light(iron));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opening_has_a_flame_either_side_of_its_middle_on_the_pixel_grid() {
        let [left, right] = glows(2.0);

        let at = |glow: Glow| (glow.at.0 / PX_X, glow.at.1, glow.at.2 / PX_Z);
        let c = middle(2.0) as f32;
        assert_eq!(at(left), (c - 13.0, 0.0, 16.0));
        assert_eq!(at(right), (c + 12.0, 0.0, 16.0));
    }

    #[test]
    fn a_banner_has_two_lines_of_ten_by_five_and_six_pixels_inside_its_edges() {
        let c = middle(2.0) as f32;
        let [upper, lower] = lines(2.0);

        let px = |((x0, x1), (z0, z1)): Face| {
            [x0 / PX_X - c, x1 / PX_X - c, z0 / PX_Z, z1 / PX_Z].map(f32::round)
        };
        assert_eq!(px(upper), [-5.0, 5.0, 16.0, 22.0]);
        assert_eq!(px(lower), [-5.0, 5.0, 11.0, 16.0]);
    }
}
