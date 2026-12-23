//! A neon heart between chevrons, which twinkles. Nobody uses it.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::{self, Glow};
use crate::scene::layout::{Furniture, Layout};
use crate::scene::props::{Origin, Prop};
use crate::scene::raster::{Raster, blend};
use crate::scene::theme::Theme;
use crate::scene::theme::pink::art::{AQUA, BERRY, HOT, PLUM, PX, coloured};
use crate::scene::uses;

pub static PROP: Prop = Prop {
    name: "pink: neon sign",
    size: (1.6, 0.1),
    origin: Origin::Corner,
    front,
    side: None,
    uses: uses::NONE,
};

/// The tubes: chevrons in aqua round a pink heart.
const ART: &[&str] = &[
    "...AA...HHH.HHH...BB...",
    "..AA...HHHHHHHHH...BB..",
    ".AA....HHHHHHHHH....BB.",
    "AA......HHHHHHH......BB",
    ".AA......HHHHH......BB.",
    "..AA......HHH......BB..",
    "...AA......H......BB...",
];

/// The sign's top edge, in tiles.
const TOP: f32 = 1.5;

/// Draws the tubes with their left edge at `x` on the plane `y`. `lit` says
/// whether the heart and the chevrons glow, and an unlit tube is dull.
fn tubes(r: &mut Raster, y: f32, x: f32, lit: [bool; 2]) {
    let tone = |on: bool, c| if on { c } else { blend(c, PLUM, 6) };
    let chevron = tone(lit[1], AQUA);
    let key = [('A', chevron), ('B', chevron), ('H', tone(lit[0], HOT))];
    coloured(r, y, (x, TOP), ART, &key);
}

fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let face = y + 0.1;
    r.cuboid((x, x + 1.6), (y, face), (0.88, 1.58), PLUM);
    r.on_front(face, (x + 0.04, x + 1.56), (0.92, 1.54), BERRY);
    r.on_front(face, (x + 0.07, x + 1.53), (0.95, 1.51), PLUM);
    tubes(
        r,
        face,
        x + (1.6 - ART[0].len() as f32 * PX.0) / 2.0,
        [false, false],
    );
}

/// How the sign lights on each of its four frames.
const FRAMES: [[bool; 2]; 4] = [[true, false], [true, true], [false, true], [true, true]];

/// The lit sign over its dull one.
pub static LIGHT: glow::Kind = glow::Kind::new("pink: neon sign", 4, |theme, scale, frame| {
    sign(theme, scale, FRAMES[usize::from(frame)])
});

fn sign(theme: &Theme, scale: Scale, lit: [bool; 2]) -> Sprite {
    canvas(theme, scale, (0.9, 1.7, 0.1), |r| {
        tubes(r, 0.0, -(ART[0].len() as f32) * PX.0 / 2.0, lit);
    })
}

/// A glow for every neon sign in `layout`.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let signs = layout.pieces.iter();
    let signs = signs.filter(|p| p.furniture == Furniture::Prop(&PROP));
    signs
        .map(|p| Glow {
            kind: &LIGHT,
            at: ((p.foot.x0 + p.foot.x1) / 2.0, p.foot.y1, 0.0),
            front: p.foot.y1,
        })
        .collect()
}
