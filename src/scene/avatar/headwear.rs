//! What an avatar wears on its head, drawn over its hair for any pose.

use crate::scene::layout::Facing;
use crate::scene::raster::P3;
use crate::scene::raster::{Raster, Rgb, dark};

const RED: Rgb = (186, 30, 42);
const WHITE: Rgb = (244, 244, 248);
const PINK: Rgb = (240, 150, 172);

/// A hat or pair of ears a holiday puts on every avatar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Headwear {
    /// A red hat with a white brim and a pompom that droops behind.
    SantaHat,

    /// Two tall white ears, pink inside.
    BunnyEars,
}

impl Headwear {
    /// Draws it on the head of an agent facing `facing` whose neck is at `(x, y, neck)`.
    pub fn draw(self, r: &mut Raster, facing: Facing, at: P3) {
        match self {
            Headwear::SantaHat => santa(r, facing, at),
            Headwear::BunnyEars => ears(r, facing, at),
        }
    }
}

/// Which way the head turns its back to the viewer's side: the side it faces
/// away from, as a sign across the screen, or `None` facing front or back.
fn behind(facing: Facing) -> Option<f32> {
    match facing {
        Facing::Left => Some(1.0),
        Facing::Right => Some(-1.0),
        Facing::Down | Facing::Up => None,
    }
}

fn santa(r: &mut Raster, facing: Facing, (x, y, neck): P3) {
    let top = neck + 0.35;
    let lean = behind(facing).map_or(0.07, |s| 0.08 * s);
    r.cuboid(
        (x - 0.18, x + 0.18),
        (y - 0.16, y + 0.15),
        (top - 0.12, top - 0.02),
        WHITE,
    );

    // The hat narrows in steps, and its tip droops to one side with the pompom.
    r.cuboid(
        (x - 0.15, x + 0.15),
        (y - 0.13, y + 0.13),
        (top - 0.02, top + 0.06),
        RED,
    );
    let mid = x + lean * 0.35;
    r.cuboid(
        (mid - 0.11, mid + 0.11),
        (y - 0.1, y + 0.1),
        (top + 0.06, top + 0.13),
        RED,
    );
    let tip = x + lean * 0.9;
    r.cuboid(
        (tip - 0.07, tip + 0.07),
        (y - 0.07, y + 0.07),
        (top + 0.1, top + 0.17),
        dark(RED),
    );
    let pom = x + lean * 1.7;
    r.cuboid(
        (pom - 0.05, pom + 0.05),
        (y - 0.05, y + 0.05),
        (top + 0.02, top + 0.12),
        WHITE,
    );
}

fn ears(r: &mut Raster, facing: Facing, (x, y, neck): P3) {
    let top = neck + 0.35;
    let spots = match behind(facing) {
        Some(s) => [x + 0.06 * s, x - 0.02 * s],
        None => [x - 0.09, x + 0.09],
    };
    let out = |side: f32| if behind(facing).is_some() { 0.0 } else { side };
    for (i, cx) in spots.into_iter().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let colour = if i == 0 && behind(facing).is_some() {
            dark(WHITE)
        } else {
            WHITE
        };
        let lean = out(side) * 0.04;
        let lower = (cx - 0.05, cx + 0.05);
        let upper = (cx + lean - 0.05, cx + lean + 0.05);
        let ys = (y - 0.04, y + 0.04);
        r.cuboid(lower, ys, (top - 0.03, top + 0.2), colour);
        r.cuboid(upper, ys, (top + 0.2, top + 0.4), colour);
        if facing != Facing::Up {
            let inner = |c: f32| (c - 0.02, c + 0.02);
            r.on_front(y + 0.04, inner(cx), (top + 0.05, top + 0.2), PINK);
            r.on_front(y + 0.04, inner(cx + lean), (top + 0.2, top + 0.36), PINK);
        }
    }
}
