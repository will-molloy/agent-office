//! A swivel office chair on a five-spoke base, for a sitter at a desk.

use std::f32::consts::TAU;

use crate::scene::layout::Facing;
use crate::scene::raster::{DARK, METAL, Raster, Rgb, dark};

const UPHOLSTERY: Rgb = (60, 64, 80);

/// How far ahead of the sitter's feet the gas lift stands, in tiles. Negative is behind them.
const LIFT_AT: f32 = -0.05;

/// How far a caster stands from the gas lift, in tiles.
const SPOKE: f32 = 0.22;

/// The smallest art pixel size, in screen pixels, at which casters are drawn.
const CASTERS_FROM: f32 = 1.5;

/// The height of the spokes' top, the seat's underside and the seat's top, in tiles.
const SPOKE_Z: f32 = 0.1;
const SEAT_Z: (f32, f32) = (0.37, 0.45);

/// An office chair at `(x, y)` whose sitter faces `facing`, so its back is behind them.
pub fn chair(r: &mut Raster, (x, y): (f32, f32), facing: Facing) {
    let ahead = if facing == Facing::Up { -1.0 } else { 1.0 };

    // The floor depth `s` tiles ahead of the sitter's feet.
    let at = |s: f32| y + s * ahead;
    let span = |a: f32, b: f32| (at(a).min(at(b)), at(a).max(at(b)));

    // One spoke points where the sitter faces, the others follow at fifths of a turn.
    let hub = (x, at(LIFT_AT));
    let mut casters: [(f32, f32); 5] = std::array::from_fn(|k| {
        let angle = k as f32 * TAU / 5.0;
        (x + SPOKE * angle.sin(), at(LIFT_AT + SPOKE * angle.cos()))
    });
    casters.sort_by(|a, b| a.1.total_cmp(&b.1));

    // Farther spokes first, so the gas lift stands over them and the nearer spokes over it.
    let (far, near) = casters.split_at(casters.partition_point(|c| c.1 < hub.1));
    far.iter().for_each(|&caster| spoke(r, hub, caster));
    let (lift_y, hub_y) = ((hub.1 - 0.025, hub.1 + 0.025), (hub.1 - 0.05, hub.1 + 0.05));
    r.cuboid(
        (x - 0.05, x + 0.05),
        hub_y,
        (SPOKE_Z - 0.04, SPOKE_Z + 0.02),
        DARK,
    );
    r.cuboid(
        (x - 0.025, x + 0.025),
        lift_y,
        (SPOKE_Z + 0.02, SEAT_Z.0),
        METAL,
    );
    near.iter().for_each(|&caster| spoke(r, hub, caster));

    let seat = (span(-0.25, 0.15), SEAT_Z);
    let back = (span(-0.35, -0.27), (0.5, 1.05));
    let neck = (span(-0.34, -0.28), (SEAT_Z.1, 0.5));

    // Farther first, so the nearer part covers it.
    let parts = match facing {
        Facing::Up => [(seat, 0.22), (neck, 0.07), (back, 0.19)],
        _ => [(back, 0.19), (neck, 0.07), (seat, 0.22)],
    };
    for ((ys, zs), half) in parts {
        r.cuboid((x - half, x + half), ys, zs, UPHOLSTERY);
    }
}

/// One arm of the base, from the hub to a caster standing at its end.
fn spoke(r: &mut Raster, (hx, hy): (f32, f32), (cx, cy): (f32, f32)) {
    let width = (r.projection.scale.px() * 0.75).round().max(1.0);
    let centre = |(px, py): (f32, f32)| (px - width / 2.0, py - width / 2.0);
    let from = centre(r.projection.project((hx, hy, SPOKE_Z)));
    let to = centre(r.projection.project((cx, cy, SPOKE_Z)));
    r.line(from, to, width as i64, DARK);
    if r.projection.scale.px() >= CASTERS_FROM {
        let (x, y) = (cx, cy);
        r.cuboid(
            (x - 0.03, x + 0.03),
            (y - 0.03, y + 0.03),
            (0.0, SPOKE_Z),
            dark(METAL),
        );
    }
}
