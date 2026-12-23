//! What agents wear in the carpet office: knitted jumpers and cardigans over
//! flannel trousers, with spectacles or a tweed cap on some.

use crate::scene::avatar::outfit::{Body, Head, Outfit};
use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb, blend, dark, light};

const CREAM: Rgb = (238, 226, 196);
const BUTTON: Rgb = (96, 64, 40);
const FRAME: Rgb = (150, 110, 52);
const TWEED: Rgb = (122, 108, 86);

/// How a jumper is knitted.
#[derive(Clone, Copy)]
enum Knit {
    /// A band of two-colour blocks across the chest.
    FairIsle,

    /// Ridges running from the hem to the collar.
    Cable,

    /// Open at the front over a cream shirt, with buttons and pockets.
    Cardigan,
}

/// The wools agents are knitted in, and how each is knitted.
const WOOLS: [(Rgb, Knit); 8] = [
    ((208, 152, 44), Knit::FairIsle),
    ((148, 46, 62), Knit::FairIsle),
    ((58, 112, 72), Knit::Cable),
    ((52, 74, 126), Knit::FairIsle),
    ((206, 186, 148), Knit::Cable),
    ((184, 92, 48), Knit::FairIsle),
    ((50, 124, 128), Knit::Cardigan),
    ((112, 60, 110), Knit::Cardigan),
];

const SHIRTS: [Rgb; WOOLS.len()] = [
    WOOLS[0].0, WOOLS[1].0, WOOLS[2].0, WOOLS[3].0, WOOLS[4].0, WOOLS[5].0, WOOLS[6].0, WOOLS[7].0,
];

pub const OUTFIT: Outfit = Outfit {
    shirts: &SHIRTS,
    trousers: (66, 64, 74),
    over: Some(knit),
    headwear: Some(headwear),
};

/// The ridge, block and button decals a torso takes on its front plane.
struct Front<'a, 'b> {
    r: &'a mut Raster<'b>,
    y: f32,
    xs: (f32, f32),
    z0: f32,
    height: f32,
}

impl Front<'_, '_> {
    /// A decal across `across` of the torso's width, from `from` to `to` of its height.
    fn patch(&mut self, across: (f32, f32), (from, to): (f32, f32), colour: Rgb) {
        let (left, width) = (self.xs.0, self.xs.1 - self.xs.0);
        let xs = (left + across.0 * width, left + across.1 * width);
        let zs = (self.z0 + from * self.height, self.z0 + to * self.height);
        self.r.on_front(self.y, xs, zs, colour);
    }

    /// Alternating blocks of `a` and `b` along a row, `count` to the width.
    fn blocks(&mut self, count: u32, rows: (f32, f32), [a, b]: [Rgb; 2], shift: u32) {
        for i in 0..count {
            let colour = if (i + shift).is_multiple_of(2) { a } else { b };
            let (x0, x1) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            self.patch((x0, x1), rows, colour);
        }
    }
}

/// A knitted jumper or cardigan drawn over the trunk.
fn knit(r: &mut Raster, b: &Body) {
    let style = match b.robot {
        true => None,
        false => WOOLS.iter().find(|w| w.0 == b.shirt).map(|w| w.1),
    };
    let (x, y) = b.at;
    let (hx, hy) = b.half;
    let mut f = Front {
        y: y + hy + 0.004,
        xs: (x - hx, x + hx),
        z0: b.chest,
        height: b.neck - b.chest,
        r,
    };
    let shirt = b.shirt;
    let shade = dark(shirt);
    let side = matches!(b.facing, Facing::Left | Facing::Right);
    let towards = if b.facing == Facing::Left { -1.0 } else { 1.0 };

    // The ribbed hem and the collar.
    let ribs = if side { 6 } else { 8 };
    f.blocks(ribs, (0.0, 0.16), [shade, shirt], 0);
    f.patch((0.1, 0.9), (0.9, 1.0), light(shirt));

    match style {
        // A robot wears a striped knit.
        None => {
            for row in 0..3 {
                let from = 0.22 + row as f32 * 0.22;
                f.patch((0.0, 1.0), (from, from + 0.1), CREAM);
            }
        }
        Some(Knit::FairIsle) => {
            let accent = blend(shirt, (24, 24, 44), 5);
            f.patch((0.0, 1.0), (0.5, 0.56), CREAM);
            f.blocks(if side { 7 } else { 9 }, (0.56, 0.68), [CREAM, accent], 0);
            f.blocks(if side { 7 } else { 9 }, (0.68, 0.78), [accent, CREAM], 0);
            f.patch((0.0, 1.0), (0.78, 0.84), CREAM);
        }
        Some(Knit::Cable) => {
            let ridges = if side { 7 } else { 9 };
            for i in 0..ridges {
                let at = (i as f32 + 0.5) / ridges as f32;
                f.patch((at - 0.045, at + 0.045), (0.16, 0.9), light(shirt));
            }
        }
        Some(Knit::Cardigan) => cardigan(&mut f, b, side, towards),
    }
}

/// The open front of a cardigan, which a back view leaves plain.
fn cardigan(f: &mut Front, b: &Body, side: bool, towards: f32) {
    let shade = dark(b.shirt);
    match (b.facing, side) {
        (Facing::Up, _) => {}
        (_, true) => {
            let edge = if towards > 0.0 {
                (0.78, 0.96)
            } else {
                (0.04, 0.22)
            };
            f.patch(edge, (0.16, 0.95), CREAM);
            let pocket = if towards > 0.0 {
                (0.5, 0.74)
            } else {
                (0.26, 0.5)
            };
            f.patch(pocket, (0.22, 0.4), shade);
        }
        (_, false) => {
            f.patch((0.4, 0.6), (0.16, 0.95), CREAM);
            f.patch((0.34, 0.4), (0.5, 0.95), shade);
            f.patch((0.6, 0.66), (0.5, 0.95), shade);
            for at in [0.26, 0.46, 0.66] {
                f.patch((0.47, 0.53), (at, at + 0.1), BUTTON);
            }
            f.patch((0.12, 0.3), (0.22, 0.4), shade);
            f.patch((0.7, 0.88), (0.22, 0.4), shade);
        }
    }
}

/// Spectacles on those with grey, brown or ginger hair, and a tweed cap on
/// those with black hair. A robot wears neither, so its head stays bare.
fn headwear(r: &mut Raster, h: &Head) {
    if h.robot {
        return;
    }
    match h.hair {
        (34, 34, 40) => cap(r, h),
        (160, 160, 168) | (90, 58, 26) | (200, 96, 42) => spectacles(r, h),
        _ => {}
    }
}

/// Round frames round each eye, with a bridge between them or an arm back
/// to the ear.
fn spectacles(r: &mut Raster, h: &Head) {
    let (x, y, neck) = h.at;
    let face = y + 0.13;
    let toward = if h.facing == Facing::Left { -1.0 } else { 1.0 };
    let s = r.projection.scale.px();
    let e = (s * 0.6).max(1.0) as i64;
    let fw = (s * 0.2).round().max(1.0) as i64;
    let mut lens = |ex: f32| {
        let (px, py) = r.projection.project((ex, face, neck + 0.17));
        let (px, py) = (px as i64 - e / 2, py as i64);
        let (w, hgt) = (e + 2 * fw, e + e / 2 + 2 * fw);
        let (left, top) = (px - fw, py - e - fw);
        r.rect((left, top), (w, fw), FRAME);
        r.rect((left, top + hgt - fw), (w, fw), FRAME);
        r.rect((left, top), (fw, hgt), FRAME);
        r.rect((left + w - fw, top), (fw, hgt), FRAME);
        (left, top, w, hgt)
    };
    match h.facing {
        Facing::Down => {
            let (l0, t0, w0, h0) = lens(x - 0.06);
            let (l1, ..) = lens(x + 0.07);
            r.rect((l0 + w0, t0 + h0 / 2), ((l1 - l0 - w0).max(1), fw), FRAME);
        }
        Facing::Left | Facing::Right => {
            let (left, top, w, hgt) = lens(x + 0.08 * toward);
            let arm = (s * 3.0).round().max(2.0) as i64;
            let at = if toward > 0.0 { left - arm } else { left + w };
            r.rect((at, top + hgt / 3), (arm, fw), FRAME);
        }
        Facing::Up => {}
    }
}

/// A tweed flat cap, its peak over the face.
fn cap(r: &mut Raster, h: &Head) {
    let (x, y, neck) = h.at;
    let top = neck + 0.3;
    let crown = (top - 0.02, top + 0.08);
    r.cuboid((x - 0.17, x + 0.17), (y - 0.16, y + 0.15), crown, TWEED);
    let band = (top - 0.02, top + 0.02);
    r.cuboid(
        (x - 0.175, x + 0.175),
        (y - 0.16, y + 0.155),
        band,
        dark(TWEED),
    );

    // A dogtooth check over the crown's visible face, a button on top and a
    // small tab at the back for anyone seen from behind.
    let plane = y + 0.155;
    for cell in 0..6 {
        let left = x - 0.17 + cell as f32 * 0.0567;
        for row in 0..2 {
            let z = top + 0.02 + row as f32 * 0.03;
            let colour = if (cell + row) % 2 == 0 {
                light(TWEED)
            } else {
                dark(TWEED)
            };
            r.on_front(plane, (left, left + 0.0567), (z, z + 0.03), colour);
        }
    }
    r.cuboid(
        (x - 0.02, x + 0.02),
        (y - 0.02, y + 0.02),
        (top + 0.08, top + 0.1),
        dark(TWEED),
    );
    if h.facing == Facing::Up {
        r.cuboid(
            (x - 0.1, x + 0.1),
            (y + 0.15, y + 0.2),
            (top - 0.03, top + 0.0),
            dark(TWEED),
        );
    }
    let peak = (top - 0.03, top + 0.01);
    match h.facing {
        Facing::Down => r.cuboid(
            (x - 0.13, x + 0.13),
            (y + 0.15, y + 0.23),
            peak,
            dark(TWEED),
        ),
        Facing::Right => r.cuboid((x + 0.14, x + 0.23), (y - 0.1, y + 0.12), peak, dark(TWEED)),
        Facing::Left => r.cuboid((x - 0.23, x - 0.14), (y - 0.1, y + 0.12), peak, dark(TWEED)),
        Facing::Up => {}
    }
}
