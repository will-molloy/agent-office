//! What the dungeon's agents wear: a tunic with a leather belt over brown
//! hose, and a hood, a helm or a feathered cap on the head, or nothing. A person's
//! shirt colour picks its tabard, cloak or jerkin, and its hair colour picks
//! its headwear. A robot wears a steel breastplate and a circlet, which leave its
//! silver face and antenna showing.

use crate::scene::avatar::outfit::{Body, Head, Outfit};
use crate::scene::layout::Facing;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::dungeon::art::{CLOTH, GOLD, IRON, LEATHER, STEEL};

pub const OUTFIT: Outfit = Outfit {
    shirts: &[
        (58, 112, 74),
        (52, 88, 150),
        (150, 52, 60),
        (196, 148, 58),
        (46, 130, 134),
        (120, 70, 140),
    ],
    trousers: (94, 66, 46),
    over: Some(dress),
    headwear: Some(crown),
};

const TABARD_BLUE: Rgb = (44, 66, 142);

/// Which of three looks a colour picks, the same every time.
fn pick((r, g, b): Rgb) -> u32 {
    (u32::from(r) * 3 + u32::from(g) * 5 + u32::from(b) * 7) % 3
}

/// The tunic's hem and belt, then a robot's breastplate or a person's tabard,
/// cloak or jerkin.
fn dress(r: &mut Raster, b: &Body) {
    let (x, y) = b.at;
    let (hx, hy) = b.half;
    let side = matches!(b.facing, Facing::Left | Facing::Right);
    let toward = if b.facing == Facing::Left { -1.0 } else { 1.0 };
    let near = y + hy;

    // The hem flares a little over the hips, with a gold trim.
    let (fx, fy) = (hx + 0.025, hy + 0.025);
    let hem = (b.chest - 0.15, b.chest + 0.03);
    r.cuboid((x - fx, x + fx), (y - fy, y + fy), hem, dark(b.shirt));
    r.on_front(y + fy, (x - fx, x + fx), (hem.0, hem.0 + 0.025), GOLD);

    if b.robot {
        let plate = (b.chest + 0.08, b.neck - 0.04);
        r.cuboid(
            (x - hx - 0.01, x + hx + 0.01),
            (y - hy - 0.01, y + hy + 0.01),
            plate,
            STEEL,
        );
        r.on_front(
            near + 0.01,
            (x - hx, x + hx),
            (plate.1 - 0.04, plate.1),
            light(STEEL),
        );
        for rivet in [-0.7, 0.7] {
            let rx = x + hx * rivet;
            r.on_front(
                near + 0.012,
                (rx - 0.012, rx + 0.012),
                (plate.0 + 0.04, plate.0 + 0.07),
                IRON,
            );
        }
    } else {
        match (pick(b.shirt), b.facing) {
            // A tabard hangs front and back, with a gold diamond on the chest.
            (0, Facing::Down | Facing::Up) => {
                let cloth = if b.shirt.0 > b.shirt.1 + 40 {
                    TABARD_BLUE
                } else {
                    CLOTH
                };
                let zs = (b.chest - 0.12, b.neck - 0.05);
                r.on_front(near + 0.014, (x - 0.09, x + 0.09), zs, cloth);
                r.on_front(near + 0.014, (x - 0.09, x - 0.07), zs, dark(cloth));
                if b.facing == Facing::Down {
                    let mid = (zs.0 + zs.1) / 2.0 + 0.06;
                    for (row, half) in [0.012, 0.03, 0.012].into_iter().enumerate() {
                        let z = mid + (1.0 - row as f32) * 0.03;
                        r.on_front(near + 0.016, (x - half, x + half), (z, z + 0.03), GOLD);
                    }
                }
            }

            // A cloak falls from the shoulders down the back.
            (1, _) => {
                let cloak = dark(CLOTH);
                let zs = (b.chest - 0.3, b.neck + 0.0);
                match (side, b.facing) {
                    (false, Facing::Up) => {
                        r.on_front(near + 0.016, (x - hx - 0.02, x + hx + 0.02), zs, cloak);
                        r.on_front(near + 0.018, (x - 0.01, x + 0.01), zs, dark(cloak));
                    }
                    (false, _) => {
                        for s in [-1.0, 1.0] {
                            let cx = x + s * (hx + 0.01);
                            r.cuboid(
                                (cx - 0.025, cx + 0.025),
                                (y - hy, y + hy),
                                (b.neck - 0.12, b.neck + 0.0),
                                cloak,
                            );
                        }
                        r.on_front(
                            near + 0.012,
                            (x - 0.03, x + 0.03),
                            (b.neck - 0.1, b.neck - 0.04),
                            GOLD,
                        );
                    }
                    (true, _) => {
                        let back = x - toward * (hx + 0.03);
                        let xs = (
                            back.min(back + toward * 0.05),
                            back.max(back + toward * 0.05),
                        );
                        r.cuboid(xs, (y - hy, y + hy), zs, cloak);
                    }
                }
            }

            // A laced leather jerkin over the tunic.
            (_, Facing::Down | Facing::Up) => {
                let zs = (b.chest + 0.03, b.neck - 0.02);
                r.on_front(near + 0.014, (x - hx, x + hx), zs, LEATHER);
                r.on_front(near + 0.014, (x - hx, x - hx + 0.03), zs, dark(LEATHER));
                if b.facing == Facing::Down {
                    r.on_front(near + 0.016, (x - 0.012, x + 0.012), zs, light(LEATHER));
                    for z in [0.1, 0.2, 0.3] {
                        let z = b.chest + z - 0.04;
                        r.on_front(near + 0.018, (x - 0.035, x + 0.035), (z, z + 0.012), STEEL);
                    }
                }
            }
            (_, _) => {
                let zs = (b.chest + 0.03, b.neck - 0.02);
                r.on_front(near + 0.012, (x - hx, x + hx), zs, LEATHER);
            }
        }
    }

    // A leather belt with a gold buckle.
    let belt = (b.chest + 0.02, b.chest + 0.09);
    r.cuboid(
        (x - hx - 0.012, x + hx + 0.012),
        (y - hy - 0.012, y + hy + 0.012),
        belt,
        LEATHER,
    );
    r.on_front(
        near + 0.012,
        (x - hx - 0.012, x + hx + 0.012),
        (belt.1 - 0.015, belt.1),
        light(LEATHER),
    );
    let buckle = (belt.0 - 0.005, belt.1 + 0.005);
    match b.facing {
        Facing::Down => r.on_front(near + 0.02, (x - 0.035, x + 0.035), buckle, GOLD),
        Facing::Left | Facing::Right => {
            let bx = x + toward * (hx + 0.014);
            let (a, c) = (bx.min(bx + toward * 0.02), bx.max(bx + toward * 0.02));
            r.cuboid((a, c), (y - 0.035, y + 0.035), buckle, GOLD);
        }
        Facing::Up => {}
    }
}

/// The hair colours agents are drawn with, in the order the avatar lists them.
const HAIRS: [Rgb; 6] = [
    (90, 58, 26),
    (34, 34, 40),
    (232, 192, 80),
    (200, 96, 42),
    (160, 160, 168),
    (59, 36, 18),
];

/// What a person wears on the head.
enum Cover {
    Bare,
    Helm,
    Hood(Rgb),
    Cap(Rgb),
}

/// The headwear that goes with a hair colour. Two of the six hair colours go
/// bareheaded so the hair shows.
fn cover(hair: Rgb) -> Cover {
    match HAIRS.iter().position(|&h| h == hair) {
        Some(1) => Cover::Helm,
        Some(2) => Cover::Cap((158, 52, 62)),
        Some(3) => Cover::Hood((58, 104, 70)),
        Some(4) => Cover::Hood((166, 118, 56)),
        _ => Cover::Bare,
    }
}

/// A circlet on a robot, and on a person a hood, a helm, a feathered cap or
/// nothing.
fn crown(r: &mut Raster, h: &Head) {
    let (x, y, neck) = h.at;
    let top = neck + 0.3;
    let toward = match h.facing {
        Facing::Left => -1.0,
        _ => 1.0,
    };
    if h.robot {
        let band = (top - 0.1, top - 0.03);
        r.cuboid((x - 0.165, x + 0.165), (y - 0.145, y + 0.145), band, STEEL);
        r.on_front(
            y + 0.146,
            (x - 0.165, x + 0.165),
            (band.1 - 0.02, band.1),
            light(STEEL),
        );
        if h.facing == Facing::Down {
            r.on_front(
                y + 0.15,
                (x - 0.02, x + 0.02),
                (band.0 + 0.015, band.1 - 0.015),
                GOLD,
            );
        }
        return;
    }
    match cover(h.hair) {
        Cover::Bare => {}
        Cover::Helm => helm(r, h, (x, y, top), toward),
        Cover::Hood(cloth) => hood(r, h, (x, y, top), cloth),
        Cover::Cap(cloth) => cap(r, (x, y, top), toward, cloth),
    }
}

/// A cloth hood with a pointed top. It covers the crown, the back and the
/// sides of the head and leaves the face open.
fn hood(r: &mut Raster, h: &Head, (x, y, top): (f32, f32, f32), cloth: Rgb) {
    let toward = if h.facing == Facing::Left { -1.0 } else { 1.0 };
    let low = top - 0.2;
    match h.facing {
        Facing::Up => {
            r.cuboid(
                (x - 0.19, x + 0.19),
                (y - 0.17, y + 0.17),
                (low, top + 0.06),
                cloth,
            );
            r.on_front(
                y + 0.175,
                (x - 0.19, x + 0.19),
                (low, low + 0.03),
                dark(cloth),
            );
            r.on_front(
                y + 0.176,
                (x - 0.012, x + 0.012),
                (low + 0.03, top + 0.05),
                dark(cloth),
            );
        }
        Facing::Down => {
            r.cuboid(
                (x - 0.19, x + 0.19),
                (y - 0.17, y + 0.09),
                (low + 0.06, top + 0.06),
                cloth,
            );
            for s in [-1.0, 1.0] {
                let sx = x + s * 0.18;
                r.cuboid(
                    (sx - 0.02, sx + 0.02),
                    (y - 0.15, y + 0.15),
                    (low, top + 0.04),
                    cloth,
                );
            }
            r.cuboid(
                (x - 0.19, x + 0.19),
                (y + 0.09, y + 0.17),
                (top - 0.05, top + 0.06),
                cloth,
            );
            r.on_front(
                y + 0.171,
                (x - 0.17, x + 0.17),
                (top - 0.065, top - 0.05),
                dark(cloth),
            );
        }
        Facing::Left | Facing::Right => {
            let back = (x - 0.19, x + 0.19);
            let (a, c) = if toward > 0.0 {
                (back.0, x + 0.05)
            } else {
                (x - 0.05, back.1)
            };
            r.cuboid((a, c), (y - 0.17, y + 0.17), (low, top + 0.06), cloth);
            let (a, c) = if toward > 0.0 {
                (x + 0.05, x + 0.19)
            } else {
                (x - 0.19, x - 0.05)
            };
            r.cuboid(
                (a, c),
                (y - 0.17, y + 0.17),
                (top - 0.05, top + 0.06),
                cloth,
            );
            let edge = x + toward * 0.05;
            r.cuboid(
                (
                    edge.min(edge - toward * 0.03),
                    edge.max(edge - toward * 0.03),
                ),
                (y - 0.17, y + 0.17),
                (low + 0.02, top - 0.05),
                dark(cloth),
            );
        }
    }
    // The point, tipping backwards when the head is seen from the side.
    let lean = match h.facing {
        Facing::Left | Facing::Right => -toward * 0.05,
        _ => 0.0,
    };
    r.cuboid(
        (x - 0.14 + lean, x + 0.14 + lean),
        (y - 0.12, y + 0.12),
        (top + 0.06, top + 0.12),
        cloth,
    );
    r.cuboid(
        (x - 0.085 + lean * 2.0, x + 0.085 + lean * 2.0),
        (y - 0.075, y + 0.075),
        (top + 0.12, top + 0.17),
        light(cloth),
    );
    r.cuboid(
        (x - 0.035 + lean * 3.0, x + 0.035 + lean * 3.0),
        (y - 0.035, y + 0.035),
        (top + 0.17, top + 0.22),
        cloth,
    );
}

/// An open steel helm with a nasal bar, cheek guards, a neck guard and a red
/// crest. The face shows between the guards.
fn helm(r: &mut Raster, h: &Head, (x, y, top): (f32, f32, f32), toward: f32) {
    let dome = (top - 0.09, top + 0.09);
    r.cuboid((x - 0.18, x + 0.18), (y - 0.16, y + 0.16), dome, STEEL);
    r.on_front(
        y + 0.162,
        (x - 0.18, x + 0.18),
        (dome.0, dome.0 + 0.04),
        dark(STEEL),
    );
    r.on_front(
        y + 0.164,
        (x - 0.18, x + 0.18),
        (dome.1 - 0.025, dome.1),
        light(STEEL),
    );
    let chin = top - 0.26;
    match h.facing {
        Facing::Down => {
            r.on_front(
                y + 0.17,
                (x - 0.018, x + 0.018),
                (dome.0 - 0.12, dome.0 + 0.03),
                dark(STEEL),
            );
            for s in [-1.0, 1.0] {
                let sx = x + s * 0.17;
                r.cuboid(
                    (sx - 0.02, sx + 0.02),
                    (y - 0.1, y + 0.16),
                    (chin, dome.0 + 0.02),
                    STEEL,
                );
            }
        }
        Facing::Up => {
            r.cuboid(
                (x - 0.18, x + 0.18),
                (y - 0.16, y + 0.17),
                (top - 0.2, dome.0 + 0.02),
                dark(STEEL),
            );
        }
        Facing::Left | Facing::Right => {
            let nose = x + toward * 0.17;
            let (a, c) = (
                nose.min(nose + toward * 0.03),
                nose.max(nose + toward * 0.03),
            );
            r.cuboid(
                (a, c),
                (y - 0.02, y + 0.02),
                (dome.0 - 0.12, dome.0 + 0.03),
                dark(STEEL),
            );
            let guard = (x - toward * 0.02, x + toward * 0.1);
            r.cuboid(
                (guard.0.min(guard.1), guard.0.max(guard.1)),
                (y - 0.17, y + 0.17),
                (chin + 0.04, dome.0 + 0.02),
                STEEL,
            );
            let back = x - toward * 0.18;
            r.cuboid(
                (back.min(back + toward * 0.1), back.max(back + toward * 0.1)),
                (y - 0.16, y + 0.16),
                (top - 0.2, dome.0 + 0.02),
                dark(STEEL),
            );
        }
    }
    let crest = (dome.1, dome.1 + 0.07);
    match h.facing {
        Facing::Left | Facing::Right => {
            r.cuboid((x - 0.1, x + 0.1), (y - 0.02, y + 0.02), crest, CLOTH_RED)
        }
        Facing::Down | Facing::Up => {
            r.cuboid((x - 0.02, x + 0.02), (y - 0.12, y + 0.12), crest, CLOTH_RED)
        }
    }
}

const CLOTH_RED: Rgb = (170, 48, 52);

/// A soft cap with a pale feather.
fn cap(r: &mut Raster, (x, y, top): (f32, f32, f32), toward: f32, cloth: Rgb) {
    r.cuboid(
        (x - 0.175, x + 0.175),
        (y - 0.155, y + 0.15),
        (top - 0.07, top + 0.06),
        cloth,
    );
    r.on_front(
        y + 0.152,
        (x - 0.175, x + 0.175),
        (top - 0.07, top - 0.04),
        dark(cloth),
    );
    let tail = (x - toward * 0.12, y);
    r.cuboid(
        (tail.0 - 0.07, tail.0 + 0.07),
        (y - 0.1, y + 0.1),
        (top + 0.06, top + 0.12),
        cloth,
    );
    let quill = (x - toward * 0.16, y + 0.1);
    let feather = (236, 232, 214);
    for step in 0..4 {
        let s = step as f32;
        let fx = quill.0 - toward * 0.02 * s;
        let (a, c) = (fx - 0.018, fx + 0.018);
        r.cuboid(
            (a, c),
            (quill.1 - 0.01, quill.1 + 0.01),
            (top + 0.04 + 0.04 * s, top + 0.08 + 0.04 * s),
            feather,
        );
    }
}
