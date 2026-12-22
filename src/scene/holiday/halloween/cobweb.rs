//! A cobweb in each top corner of the back wall.
//!
//! A web spreads from the corner in four spokes joined by sagging threads. It
//! stays inside the first or last run of wall between openings and short of
//! any prop that stands against the wall, so it meets no window, torch or
//! board.

use super::pumpkin::PUMPKIN;
use crate::scene::holiday::swag::runs;
use crate::scene::layout::{Furniture, Layout, WALL_ALONG};
use crate::scene::raster::{Raster, Rgb};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const SILK: Rgb = (204, 210, 230);

/// The art pixel row of the wall's top edge.
const TOP: i32 = 25;

/// How far a web's spokes reach at the most, and the least it is worth
/// drawing, in art pixels.
const REACH: i32 = 11;
const LEAST: i32 = 6;

/// How far the spokes run, as eighths of a web's reach, across and down.
const SPOKES: [(i32, i32); 4] = [(8, 0), (7, 4), (4, 7), (0, 8)];

/// Draws a web in each top corner of `layout`'s back wall that has room for one.
pub fn wall(r: &mut Raster, layout: &Layout) {
    for (corner, inward, reach) in corners(layout) {
        web(r, corner, inward, reach);
    }
}

/// The corner column, the direction inward (1 or -1) and the reach, in art
/// pixels, of each web that `layout`'s back wall has room for.
fn corners(layout: &Layout) -> Vec<(i32, i32, i32)> {
    let mut found = Vec::new();
    let width = (layout.camera.floor_w / PX_X).floor() as i32;
    let runs = runs(layout);
    let (first, last) = (runs.first(), runs.last());
    let against = |x: f32| (x / PX_X).floor() as i32;
    let pieces = || {
        // A pumpkin is too low to meet a web.
        let wall = layout
            .pieces
            .iter()
            .filter(|p| p.furniture != Furniture::Decor(PUMPKIN))
            .filter(|p| p.foot.y0 <= WALL_ALONG + 0.01);
        wall.map(|p| (against(p.foot.x0), against(p.foot.x1) + 1))
    };

    // Each web reaches to the nearest of the run's end and a prop's side.
    if let Some(&(from, to)) = first {
        let stops = pieces().map(|(x0, _)| x0).filter(|&x| x > from);
        let reach = stops.chain([to]).min().unwrap_or(to) - from;
        found.push((from, 1, reach.min(REACH)));
    }
    if let Some(&(from, to)) = last {
        let stops = pieces().map(|(_, x1)| x1).filter(|&x| x < to);
        let reach = to - stops.chain([from]).max().unwrap_or(from);
        found.push((to.min(width) - 1, -1, reach.min(REACH)));
    }
    found.retain(|&(_, _, reach)| reach >= LEAST);
    found
}

/// A web in the corner at art pixel column `corner`, spreading towards
/// `inward`, which is 1 or -1, up to `reach` pixels.
fn web(r: &mut Raster, corner: i32, inward: i32, reach: i32) {
    let end = |(across, down): (i32, i32), tenths: i32| {
        let along = |n: i32| (n * reach * tenths + 40) / 80;
        (corner + inward * along(across), TOP - along(down))
    };
    for spoke in SPOKES {
        line(r, end((0, 0), 10), end(spoke, 10));
    }

    // Threads join the spokes at three distances from the corner.
    for tenths in [4, 7, 10] {
        for pair in SPOKES.windows(2) {
            line(r, end(pair[0], tenths), end(pair[1], tenths));
        }
    }
}

/// Draws a one pixel line between two art pixels.
fn line(r: &mut Raster, (x0, z0): (i32, i32), (x1, z1): (i32, i32)) {
    let steps = (x1 - x0).abs().max((z1 - z0).abs()).max(1);
    for i in 0..=steps {
        let x = x0 + ((x1 - x0) * i + steps / 2 * (x1 - x0).signum()) / steps;
        let z = z0 + ((z1 - z0) * i + steps / 2 * (z1 - z0).signum()) / steps;
        let (px, pz) = (x as f32 * PX_X, z as f32 * PX_Z);
        r.on_front(0.0, (px, px + PX_X), (pz, pz + PX_Z), SILK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;

    #[test]
    fn every_web_stays_inside_a_run_of_wall_and_clear_of_the_props_against_it() {
        let mut webs = 0;
        for room in Room::ALL {
            for size in [(900, 600), (1400, 700), (592, 288), (300, 200)] {
                let layout = Layout::new(Camera::new(room, 2, size.0, size.1));
                let runs = runs(&layout);
                for (corner, inward, reach) in corners(&layout) {
                    let (a, b) = (
                        corner.min(corner + inward * reach),
                        corner.max(corner + inward * reach),
                    );
                    let what = format!("{room:?} {size:?} web at {corner}");
                    assert!(runs.iter().any(|&(from, to)| from <= a && b < to), "{what}");
                    for p in layout
                        .pieces
                        .iter()
                        .filter(|p| p.foot.y0 <= WALL_ALONG + 0.01)
                    {
                        let (x0, x1) = (
                            (p.foot.x0 / PX_X).floor() as i32,
                            (p.foot.x1 / PX_X).floor() as i32,
                        );
                        assert!(b < x0 || x1 < a, "{what} meets a piece at {x0}..{x1}");
                    }
                    webs += 1;
                }
            }
        }
        assert!(webs > 0);
    }
}
