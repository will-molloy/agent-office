//! What agents wear in the pink office.
//!
//! The shirt colour picks the pattern on the trunk and the hair colour picks
//! the headwear, so neighbours rarely dress alike. A robot wears a heart
//! panel and cat ears over its own metal.

use crate::scene::avatar::outfit::{Body, Head, Outfit};
use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::pink::art::{
    self, AQUA, BERRY, BLUSH, BUTTER, CHARCOAL, CREAM, HEART, HEART_SMALL, HOT, LAVENDER, MINT,
    SKY, WHITE,
};

/// The shirt colours, one for each pattern in `over`.
const HEARTS: Rgb = (214, 64, 132);
const SAILOR: Rgb = SKY;
const DUNGAREES: Rgb = BUTTER;
const COLLAR: Rgb = MINT;
const KNIT: Rgb = LAVENDER;
const PLAIN: Rgb = AQUA;

/// Hair colours the agents are drawn with, as `headwear` sorts them.
const BROWN: Rgb = (90, 58, 26);
const BLACK: Rgb = (34, 34, 40);
const BLOND: Rgb = (232, 192, 80);
const AUBURN: Rgb = (200, 96, 42);
const GREY: Rgb = (160, 160, 168);

const TROUSERS: Rgb = (92, 108, 176);

pub const OUTFIT: Outfit = Outfit {
    shirts: &[HEARTS, SAILOR, DUNGAREES, COLLAR, KNIT, PLAIN],
    trousers: TROUSERS,
    over: Some(over),
    headwear: Some(headwear),
};

/// Where the pattern goes on a trunk: the plane in front of the shirt, the
/// middle of the pattern across the screen, and the trunk's heights.
struct Front {
    y: f32,
    x: f32,
    chest: f32,
    neck: f32,
    half: f32,
}

fn over(r: &mut Raster, b: &Body) {
    let toward = match b.facing {
        Facing::Left => -1.0,
        Facing::Right => 1.0,
        Facing::Up | Facing::Down => 0.0,
    };
    let front = Front {
        y: b.at.1 + b.half.1 + 0.002,
        x: b.at.0 + 0.04 * toward,
        chest: b.chest,
        neck: b.neck,
        half: b.half.0,
    };
    let narrow = toward != 0.0;
    match (b.robot, b.facing) {
        (true, Facing::Up) => {}
        (true, _) => panel(r, &front),
        (false, Facing::Up) => back(r, b.shirt, &front),
        (false, _) => pattern(r, b.shirt, &front, narrow),
    }
}

/// The trunk's front.
fn pattern(r: &mut Raster, shirt: Rgb, f: &Front, narrow: bool) {
    let mid = (f.chest + f.neck) / 2.0;
    match shirt {
        HEARTS => {
            let rows = if narrow { HEART_SMALL } else { HEART };
            art::heart(r, f.y, (f.x, mid + 0.17), rows, WHITE);
        }
        SAILOR => {
            for k in 0..3 {
                let z = f.neck - 0.1 - k as f32 * 0.14;
                r.on_front(f.y, (f.x - f.half, f.x + f.half), (z - 0.05, z), WHITE);
            }
        }
        DUNGAREES => {
            let (bib, strap) = (HOT, light(HOT));
            let w = f.half * 0.55;
            r.on_front(f.y, (f.x - w, f.x + w), (f.chest, mid + 0.04), bib);
            for s in [-1.0, 1.0] {
                let sx = f.x + s * (w - 0.03);
                r.on_front(f.y, (sx - 0.03, sx + 0.03), (mid + 0.04, f.neck), strap);
            }
            art::heart(r, f.y, (f.x, mid), HEART_SMALL, WHITE);
        }
        COLLAR => {
            for s in [-1.0, 1.0] {
                let (a, b) = (f.x + s * 0.01, f.x + s * 0.13);
                r.on_front(f.y, (a.min(b), a.max(b)), (f.neck - 0.1, f.neck), WHITE);
            }
            r.on_front(
                f.y,
                (f.x - 0.05, f.x + 0.05),
                (f.neck - 0.15, f.neck - 0.07),
                HOT,
            );
            for k in 0..2 {
                let z = f.neck - 0.24 - k as f32 * 0.1;
                r.on_front(f.y, (f.x - 0.02, f.x + 0.02), (z, z + 0.04), WHITE);
            }
        }
        KNIT => {
            for k in 0..2 {
                let z = f.chest + 0.05 + k as f32 * 0.19;
                r.on_front(
                    f.y,
                    (f.x - f.half, f.x + f.half),
                    (z, z + 0.04),
                    light(KNIT),
                );
            }
            let at = f.x - f.half * 0.45;
            art::heart(r, f.y, (at, mid + 0.1), HEART_SMALL, HOT);
        }
        _ => {
            r.on_front(
                f.y,
                (f.x - f.half, f.x + f.half),
                (f.neck - 0.04, f.neck),
                light(PLAIN),
            );
        }
    }
}

/// The trunk's back.
fn back(r: &mut Raster, shirt: Rgb, f: &Front) {
    match shirt {
        DUNGAREES => {
            for s in [-1.0, 1.0] {
                let sx = f.x + s * 0.09;
                r.on_front(f.y, (sx - 0.03, sx + 0.03), (f.chest, f.neck), HOT);
            }
        }
        SAILOR => {
            for k in 0..3 {
                let z = f.neck - 0.1 - k as f32 * 0.14;
                r.on_front(f.y, (f.x - f.half, f.x + f.half), (z - 0.05, z), WHITE);
            }
        }
        COLLAR => {
            r.on_front(
                f.y,
                (f.x - 0.13, f.x + 0.13),
                (f.neck - 0.06, f.neck),
                WHITE,
            );
        }
        HEARTS => {
            art::heart(r, f.y, (f.x, f.neck - 0.14), HEART_SMALL, BLUSH);
        }
        KNIT => {
            let z = f.chest + 0.05;
            r.on_front(
                f.y,
                (f.x - f.half, f.x + f.half),
                (z, z + 0.04),
                light(KNIT),
            );
        }
        _ => {}
    }
}

/// A robot's chest: a dark panel with a glowing heart.
fn panel(r: &mut Raster, f: &Front) {
    let mid = (f.chest + f.neck) / 2.0;
    let w = f.half * 0.62;
    r.on_front(f.y, (f.x - w, f.x + w), (mid - 0.17, mid + 0.17), CHARCOAL);
    art::heart(r, f.y + 0.001, (f.x, mid + 0.12), HEART_SMALL, HOT);
}

/// What the head wears: cat ears, a bow, a heart headband, a flower, a beret or
/// nothing, by hair colour, and cat ears for a robot.
fn headwear(r: &mut Raster, h: &Head) {
    let (x, y, neck) = h.at;
    let top = neck + 0.35;
    if h.robot {
        ears(r, (x, y, top - 0.05), (180, 188, 204), BLUSH);
        return;
    }
    match h.hair {
        BLACK => ears(r, (x, y, top), CHARCOAL, HOT),
        BROWN => bow(r, (x, y, top)),
        BLOND => headband(r, (x, y, top)),
        AUBURN => flowers(r, (x, y, top)),
        GREY => beret(r, (x, y, top)),
        _ => {}
    }
}

fn ears(r: &mut Raster, (x, y, top): (f32, f32, f32), shell: Rgb, inner: Rgb) {
    for s in [-1.0, 1.0] {
        let (a, b) = (x + s * 0.04, x + s * 0.15);
        let (a, b) = (a.min(b), a.max(b));
        r.cuboid(
            (a, b),
            (y - 0.04, y + 0.04),
            (top - 0.02, top + 0.07),
            shell,
        );
        let (c, d) = (x + s * 0.07, x + s * 0.13);
        r.cuboid(
            (c.min(d), c.max(d)),
            (y - 0.03, y + 0.03),
            (top + 0.07, top + 0.14),
            shell,
        );
        let (e, f) = (x + s * 0.075, x + s * 0.115);
        r.on_front(
            y + 0.045,
            (e.min(f), e.max(f)),
            (top + 0.0, top + 0.08),
            inner,
        );
    }
}

fn bow(r: &mut Raster, (x, y, top): (f32, f32, f32)) {
    let at = x + 0.1;
    for (a, b) in [(at - 0.14, at - 0.025), (at + 0.025, at + 0.14)] {
        r.cuboid((a, b), (y - 0.04, y + 0.04), (top - 0.01, top + 0.1), BERRY);
        r.on_front(
            y + 0.045,
            (a + 0.02, b - 0.01),
            (top + 0.02, top + 0.08),
            HOT,
        );
    }
    r.cuboid(
        (at - 0.03, at + 0.03),
        (y - 0.045, y + 0.045),
        (top, top + 0.08),
        dark(BERRY),
    );
}

fn headband(r: &mut Raster, (x, y, top): (f32, f32, f32)) {
    let face = y + 0.146;
    r.on_front(face, (x - 0.16, x + 0.16), (top - 0.12, top - 0.07), HOT);
    r.on_front(
        face,
        (x + 0.05, x + 0.11),
        (top - 0.12, top - 0.07),
        light(HOT),
    );
}

fn flowers(r: &mut Raster, (x, y, top): (f32, f32, f32)) {
    let petals = [WHITE, BLUSH, WHITE];
    for (k, petal) in petals.into_iter().enumerate() {
        let fx = x - 0.12 + k as f32 * 0.11;
        let lift = if k == 1 { 0.03 } else { 0.0 };
        r.cuboid(
            (fx - 0.045, fx + 0.045),
            (y - 0.04, y + 0.04),
            (top - 0.02 + lift, top + 0.06 + lift),
            petal,
        );
        let (bx0, bx1) = (fx - 0.015, fx + 0.015);
        r.on_front(
            y + 0.045,
            (bx0, bx1),
            (top + 0.01 + lift, top + 0.04 + lift),
            BUTTER,
        );
    }
}

fn beret(r: &mut Raster, (x, y, top): (f32, f32, f32)) {
    r.cuboid(
        (x - 0.2, x + 0.14),
        (y - 0.16, y + 0.15),
        (top - 0.03, top + 0.05),
        MINT,
    );
    r.cuboid(
        (x - 0.15, x + 0.09),
        (y - 0.12, y + 0.11),
        (top + 0.05, top + 0.09),
        light(MINT),
    );
    r.cuboid(
        (x - 0.02, x + 0.02),
        (y - 0.02, y + 0.02),
        (top + 0.09, top + 0.13),
        CREAM,
    );
}
