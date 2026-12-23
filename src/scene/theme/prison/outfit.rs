//! What everyone in the prison wears: an orange jumpsuit with a belt, a
//! chest pocket and a number on the back. A few wear a grey beanie, and
//! robots wear a cap.

use crate::scene::avatar::outfit::{Body, Head, Outfit};
use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb, blend, dark, light};

/// Slightly different oranges, so the number on a back says who is who.
const SHIRTS: [Rgb; 12] = [
    (242, 128, 34),
    (236, 112, 28),
    (250, 142, 48),
    (232, 120, 40),
    (244, 134, 26),
    (238, 124, 44),
    (246, 118, 38),
    (234, 136, 32),
    (252, 130, 42),
    (240, 108, 30),
    (230, 128, 36),
    (248, 140, 36),
];
const TROUSERS: Rgb = (226, 110, 28);

const BELT: Rgb = (46, 40, 36);
const BUCKLE: Rgb = (190, 186, 170);
const TAG: Rgb = (236, 232, 218);
const INK: Rgb = (34, 32, 36);
const BEANIE: Rgb = (96, 98, 106);
const CAP: Rgb = (214, 98, 24);
const HAIR_UNDER_BEANIE: Rgb = (34, 34, 40);

pub const OUTFIT: Outfit = Outfit {
    shirts: &SHIRTS,
    trousers: TROUSERS,
    over: Some(jumpsuit),
    headwear: Some(headwear),
};

/// Each digit as five rows of three pixels, the top row first.
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// The two digits of the number a shirt colour is given.
fn number((r, g, b): Rgb) -> [usize; 2] {
    let n = (usize::from(r) * 7 + usize::from(g) * 13 + usize::from(b) * 3) % 90 + 10;
    [n / 10, n % 10]
}

/// The jumpsuit's belt and, by the way the agent faces, a number on the back
/// or a pocket and zip on the chest.
fn jumpsuit(r: &mut Raster, b: &Body) {
    let (x, y) = b.at;
    let (hx, hy) = b.half;
    let face = y + hy + 0.004;
    let (left, right) = (x - hx, x + hx);
    let belt = (b.chest, b.chest + 0.06);
    r.on_front(face, (left, right), belt, BELT);
    if matches!(b.facing, Facing::Up | Facing::Down) {
        let buckle = (x - 0.03, x + 0.03);
        if b.facing == Facing::Down {
            r.on_front(face, buckle, belt, BUCKLE);
        }
    }
    let shade = dark(b.shirt);
    match b.facing {
        Facing::Up => back(r, b, face),
        Facing::Down => chest(r, b, face, shade),
        Facing::Left | Facing::Right => {
            let toward = if b.facing == Facing::Left { -1.0 } else { 1.0 };
            let seam = x - 0.08 * toward;
            let zs = (b.chest + 0.08, b.neck - 0.06);
            r.on_front(face, (seam - 0.012, seam + 0.012), zs, shade);
            let pocket = (x + 0.02 * toward, x + 0.1 * toward);
            r.on_front(
                face,
                (pocket.0.min(pocket.1), pocket.0.max(pocket.1)),
                (b.neck - 0.22, b.neck - 0.14),
                shade,
            );
        }
    }
    let collar = (b.neck - 0.045, b.neck);
    r.on_front(face, (left, right), collar, shade);
    if b.robot {
        let light_at = (x + hx * 0.45, x + hx * 0.45 + 0.04);
        r.on_front(
            face,
            light_at,
            (b.neck - 0.19, b.neck - 0.15),
            (90, 230, 120),
        );
    }
}

/// A white number plate on the back.
fn back(r: &mut Raster, b: &Body, face: f32) {
    let (x, _) = b.at;
    let [tens, ones] = number(b.shirt);
    let cell = 0.042;
    let (w, h) = (7.0 * cell, 5.0 * cell);
    let top = b.neck - 0.1;
    let plate = (
        (x - w / 2.0 - 0.02, x + w / 2.0 + 0.02),
        (top - h - 0.04, top + 0.02),
    );
    r.on_front(face, plate.0, plate.1, TAG);
    for (i, digit) in [tens, ones].into_iter().enumerate() {
        let left = x - w / 2.0 + i as f32 * 4.0 * cell;
        for (row, bits) in DIGITS[digit].into_iter().enumerate() {
            for col in 0..3 {
                if bits & (0b100 >> col) != 0 {
                    let x0 = left + col as f32 * cell;
                    let z1 = top - row as f32 * cell;
                    r.on_front(face + 0.001, (x0, x0 + cell), (z1 - cell, z1), INK);
                }
            }
        }
    }
}

/// A zip down the middle, a pocket and a name tag on the chest.
fn chest(r: &mut Raster, b: &Body, face: f32, shade: Rgb) {
    let (x, _) = b.at;
    let zs = (b.chest + 0.07, b.neck - 0.04);
    r.on_front(face, (x - 0.012, x + 0.012), zs, shade);
    let pocket = ((x + 0.05, x + 0.14), (b.neck - 0.2, b.neck - 0.1));
    r.on_front(face, pocket.0, pocket.1, shade);
    r.on_front(
        face,
        (x + 0.06, x + 0.13),
        (b.neck - 0.12, b.neck - 0.1),
        light(b.shirt),
    );
    let tag = ((x - 0.14, x - 0.05), (b.neck - 0.16, b.neck - 0.12));
    r.on_front(face, tag.0, tag.1, TAG);
}

/// A grey beanie on the dark-haired, and a cap on robots.
fn headwear(r: &mut Raster, h: &Head) {
    let (x, y, neck) = h.at;
    if h.robot {
        let top = (neck + 0.27, neck + 0.34);
        r.cuboid((x - 0.17, x + 0.17), (y - 0.15, y + 0.15), top, CAP);
        let brim = match h.facing {
            Facing::Down => Some(((x - 0.17, x + 0.17), (y + 0.12, y + 0.22))),
            Facing::Left => Some(((x - 0.26, x - 0.1), (y - 0.1, y + 0.12))),
            Facing::Right => Some(((x + 0.1, x + 0.26), (y - 0.1, y + 0.12))),
            Facing::Up => None,
        };
        if let Some((xs, ys)) = brim {
            r.cuboid(xs, ys, (neck + 0.25, neck + 0.29), dark(CAP));
        }
    } else if h.hair == HAIR_UNDER_BEANIE {
        let band = (neck + 0.2, neck + 0.27);
        r.cuboid(
            (x - 0.17, x + 0.17),
            (y - 0.16, y + 0.15),
            band,
            light(BEANIE),
        );
        let crown = (neck + 0.27, neck + 0.38);
        r.cuboid((x - 0.16, x + 0.16), (y - 0.15, y + 0.14), crown, BEANIE);
        r.flat(
            (x - 0.04, x + 0.04),
            (y - 0.04, y + 0.04),
            neck + 0.4,
            blend(BEANIE, (255, 255, 255), 3),
        );
    }
}
