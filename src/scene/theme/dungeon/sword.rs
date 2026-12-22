//! A sword in a hand, drawn from its grip to its tip.

use crate::scene::gesture::actor::Actor;
use crate::scene::gesture::shape::Fuz;
use crate::scene::raster::{Raster, light};
use crate::scene::theme::dungeon::art::{GOLD, LEATHER, STEEL};

/// A sword gripped at `hand`, its blade reaching to `tip`.
pub fn draw(a: &Actor, r: &mut Raster, hand: Fuz, tip: Fuz) {
    let d = (tip.0 - hand.0, tip.1 - hand.1, tip.2 - hand.2);
    let len = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt().max(f32::EPSILON);
    let u = (d.0 / len, d.1 / len, d.2 / len);
    let at = |t: f32| (hand.0 + u.0 * t, hand.1 + u.1 * t, hand.2 + u.2 * t);

    // The guard crosses the blade in the plane the sword swings in.
    let perp = (-u.2, 0.0, u.0);
    let g = at(0.03);
    let wing = |s: f32| (g.0 + perp.0 * s, g.1, g.2 + perp.2 * s);
    a.rod(r, at(-0.1), at(0.0), 0.022, LEATHER);
    a.rod(r, at(-0.11), at(-0.11), 0.032, GOLD);
    a.rod(r, at(0.04), tip, 0.02, STEEL);
    a.rod(r, at(0.16), tip, 0.008, light(STEEL));
    a.rod(r, wing(-0.075), wing(0.075), 0.02, GOLD);
}
