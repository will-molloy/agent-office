//! What cabin folk wear: plaid flannel shirts, braces over jeans, and knitted
//! beanies, trapper hats and flat caps.

use crate::scene::avatar::outfit::{Body, Head, Outfit};
use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::wood::art::{BRASS, plaid_front};

/// Flannel base colours, each with its own darker bands.
const SHIRTS: &[Rgb] = &[
    (196, 52, 46),
    (60, 100, 156),
    (64, 124, 80),
    (226, 156, 52),
    (120, 72, 150),
    (60, 150, 160),
];

/// Jeans.
const TROUSERS: Rgb = (58, 78, 120);

const STRAP: Rgb = (92, 52, 34);
const BELT: Rgb = (62, 38, 26);

pub const OUTFIT: Outfit = Outfit {
    shirts: SHIRTS,
    trousers: TROUSERS,
    over: Some(flannel),
    headwear: Some(hat),
};

/// The shirt's plaid, a belt with a buckle and a pair of braces.
fn flannel(r: &mut Raster, body: &Body) {
    let (x, y) = body.at;
    let face = y + body.half.1 + 0.002;
    let (hx, _) = body.half;
    let (z0, z1) = (body.chest, body.neck);
    plaid_front(r, face, (x - hx, x + hx), (z0 + 0.05, z1), 0.2, body.shirt);
    r.on_front(face, (x - hx, x + hx), (z0, z0 + 0.05), BELT);
    if body.facing == Facing::Down {
        r.on_front(face + 0.001, (x - 0.035, x + 0.035), (z0, z0 + 0.05), BRASS);
    }
    let straps: &[f32] = match body.facing {
        Facing::Down | Facing::Up => &[-(hx - 0.07), hx - 0.07],
        Facing::Left | Facing::Right => &[-(hx - 0.04), hx - 0.04],
    };
    let width = if matches!(body.facing, Facing::Down | Facing::Up) {
        0.028
    } else {
        0.022
    };
    for &s in straps {
        r.on_front(
            face + 0.001,
            (x + s - width / 2.0, x + s + width / 2.0),
            (z0 + 0.02, z1),
            STRAP,
        );
    }
}

/// The hat an agent wears, picked by its hair so people differ.
fn hat(r: &mut Raster, head: &Head) {
    let (x, y, neck) = head.at;
    if head.robot {
        cap(r, (x, y, neck), (36, 96, 70), head.facing);
        return;
    }
    let (h, s, v) = head.hair;
    let pick = (u32::from(h) * 3 + u32::from(s) * 5 + u32::from(v) * 7) % 6;
    match pick {
        0 => beanie(r, (x, y, neck), (190, 52, 46)),
        1 => beanie(r, (x, y, neck), (70, 76, 92)),
        2 => {}
        3 => beanie(r, (x, y, neck), (226, 160, 52)),
        4 => beanie(r, (x, y, neck), (52, 112, 80)),
        _ => trapper(r, (x, y, neck), head.facing),
    }
}

/// A knitted beanie with a turned-up cuff and a bobble.
fn beanie(r: &mut Raster, (x, y, neck): (f32, f32, f32), colour: Rgb) {
    let (xs, ys) = ((x - 0.18, x + 0.18), (y - 0.16, y + 0.15));
    r.cuboid(xs, ys, (neck + 0.29, neck + 0.33), light(colour));
    r.cuboid(
        (x - 0.165, x + 0.165),
        (y - 0.14, y + 0.13),
        (neck + 0.33, neck + 0.42),
        colour,
    );
    r.cuboid(
        (x - 0.035, x + 0.035),
        (y - 0.035, y + 0.035),
        (neck + 0.42, neck + 0.47),
        light(colour),
    );
}

/// A buffalo-check trapper hat with ear flaps.
fn trapper(r: &mut Raster, (x, y, neck): (f32, f32, f32), facing: Facing) {
    let base = (176, 44, 40);
    let (xs, ys) = ((x - 0.18, x + 0.18), (y - 0.16, y + 0.15));
    r.cuboid(xs, ys, (neck + 0.22, neck + 0.4), dark(base));
    plaid_front(r, y + 0.151, xs, (neck + 0.22, neck + 0.4), 0.09, base);
    if matches!(facing, Facing::Down | Facing::Up) {
        for fx in [x - 0.2, x + 0.14] {
            r.cuboid(
                (fx, fx + 0.06),
                (y - 0.1, y + 0.1),
                (neck + 0.02, neck + 0.24),
                dark(base),
            );
        }
    }
}

/// A flat cap with a brim, which leaves a robot's antenna free.
fn cap(r: &mut Raster, (x, y, neck): (f32, f32, f32), colour: Rgb, facing: Facing) {
    r.cuboid(
        (x - 0.17, x + 0.17),
        (y - 0.15, y + 0.14),
        (neck + 0.25, neck + 0.33),
        colour,
    );
    let (xs, ys) = match facing {
        Facing::Down => ((x - 0.15, x + 0.15), (y + 0.14, y + 0.24)),
        Facing::Up => ((x - 0.15, x + 0.15), (y - 0.24, y - 0.14)),
        Facing::Left => ((x - 0.24, x - 0.15), (y - 0.1, y + 0.1)),
        Facing::Right => ((x + 0.15, x + 0.24), (y - 0.1, y + 0.1)),
    };
    r.cuboid(xs, ys, (neck + 0.25, neck + 0.28), dark(colour));
}
