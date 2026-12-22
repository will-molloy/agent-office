//! A desk and the things on it.
//!
//! Screens face their agent, so an agent at the front of a desk pair, with
//! its back to the viewer, shows its screens, and one at the back shows theirs
//! from behind.

pub mod work;

use crate::domain::room::Room;
use crate::scene::growth::DESK_W;
use crate::scene::layout::Facing;
use crate::scene::layout::department::DESK_D;
use crate::scene::raster::{
    BOOKS, CODE, DARK, FLASKS, METAL, ON, PAPER, PRINT, Raster, Rgb, SCREEN, WOOD, dark, light,
};

/// How high a desk's top is, in tiles. Every table and counter agents use is this high.
pub const DESK_TOP: f32 = 0.8;

const CHAIR: Rgb = (60, 64, 80);

/// How far either side of the seat a desk's side slot's middle is, and how far
/// to the agent's right of its seat the mouse is, in tiles.
const SIDE_SLOT: f32 = 0.66;
pub const MOUSE_ACROSS: f32 = 0.36;

const LEDS: [Rgb; 3] = [ON, ON, (240, 80, 70)];
const TABLET: Rgb = (90, 120, 200);
const MUG: Rgb = (210, 80, 70);
const COFFEE: Rgb = (90, 60, 40);

/// Something on or under a desk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Laptop,
    Monitor,
    Monitors,
    Keyboard,
    Mouse,

    /// A computer on the floor at the desk's edge, on the agent's left.
    Tower,
    Mug,
    Papers,
    Books,
    Flasks,
    Tablet,
    Device,
}

use Item::*;

/// Desk sets every room picks from, after its own.
const COMMON: [&[Item]; 8] = [
    &[Laptop, Mouse],
    &[Monitor, Keyboard, Mouse, Tower, Mug],
    &[Monitors, Keyboard, Mouse, Tower],
    &[Laptop, Mouse, Books],
    &[Laptop, Mouse, Papers],
    &[Monitor, Keyboard, Mouse, Tower, Papers],
    &[Monitor, Keyboard, Mouse, Tower, Books],
    &[Laptop, Mouse, Mug],
];

/// Each work room's own desk sets, by `Room::index`, picked from before the common ones.
#[rustfmt::skip]
const OWN: [[&[Item]; 2]; 5] = [
    [&[Laptop, Mouse, Flasks], &[Monitor, Keyboard, Mouse, Tower, Flasks]],
    [&[Monitor, Keyboard, Mouse, Tower, Tablet], &[Monitors, Keyboard, Mouse, Tower, Tablet]],
    [&[Monitors, Keyboard, Mouse, Tower, Mug], &[Monitor, Keyboard, Mouse, Tower]],
    [&[Monitor, Keyboard, Mouse, Tower, Device], &[Laptop, Mouse, Device]],
    [&[Laptop, Mouse, Papers], &[Monitor, Keyboard, Mouse, Tower, Books, Papers]],
];

/// The things on and under a desk, picked from where it stands, so a desk
/// keeps its look as others come and go. Each set has a computer in front of
/// the seat, then up to two things beside it.
fn items(room: Room, x: f32, y: f32) -> &'static [Item] {
    let own: &[&[Item]] = OWN.get(room.index()).map_or(&[], |sets| sets);
    let key = [(x * 4.0).round(), (y * 4.0).round(), room.index() as f32].map(|k| k as i64);
    let fnv = |h: u64, &k: &i64| (h ^ k as u64).wrapping_mul(0x0100_0000_01b3);
    let hash = key.iter().fold(0xcbf2_9ce4_8422_2325, fnv);
    let choice = (hash >> 7) as usize % (own.len() + COMMON.len());
    own.get(choice)
        .copied()
        .unwrap_or_else(|| COMMON[choice - own.len()])
}

/// A desk as its items are laid out on it.
struct Desk {
    /// Where its seat is across it, and which way across is the agent's right.
    middle: f32,
    right: f32,

    /// The height of its top.
    z: f32,

    /// Whether its agent faces away from the viewer, so its screens show.
    shown: bool,
    y0: f32,
    y1: f32,
}

impl Desk {
    /// The strip from `t0` to `t1` tiles in from the agent's edge.
    fn band(&self, t0: f32, t1: f32) -> (f32, f32) {
        match self.shown {
            true => (self.y1 - t1, self.y1 - t0),
            false => (self.y0 + t0, self.y0 + t1),
        }
    }
}

/// A desk with its back-left corner at `(x, y)`, for an agent facing `facing`.
pub fn desk(r: &mut Raster, room: Room, (x, y): (f32, f32), facing: Facing) {
    let (x0, x1, y0, y1) = (x + 0.04, x + DESK_W - 0.04, y, y + DESK_D);
    let top = DESK_TOP - 0.08;
    let shown = facing == Facing::Up;
    let middle = x + DESK_W / 2.0;
    let right = if shown { 1.0 } else { -1.0 };
    let desk = Desk {
        middle,
        right,
        z: top + 0.08,
        shown,
        y0,
        y1,
    };
    let items = items(room, x, y);

    // The tower stands partly under the desk, so the top hides it from above.
    if items.contains(&Tower) {
        tower(r, &desk);
    }
    for lx in [x0, x1 - 0.08] {
        for ly in [y0, y1 - 0.08] {
            r.cuboid((lx, lx + 0.08), (ly, ly + 0.08), (0.0, top), dark(WOOD));
        }
    }
    r.cuboid((x0, x1), (y0, y1), (top, top + 0.08), WOOD);
    let mut free = [middle - right * SIDE_SLOT, middle + right * SIDE_SLOT].into_iter();
    for &item in items {
        match item {
            Tower => {}
            Laptop | Monitor | Monitors | Keyboard | Mouse => thing(r, item, middle, &desk),
            _ => {
                if let Some(at) = free.next() {
                    thing(r, item, at, &desk);
                }
            }
        }
    }
}

/// A computer tower on the floor beside the agent's left leg: under the desk's
/// front edge when the agent faces away, and just behind the desk when it
/// faces the viewer, so the desk top hides only its foot.
fn tower(r: &mut Raster, desk: &Desk) {
    let tx = desk.middle - desk.right * 0.6;
    let ys = if desk.shown {
        desk.band(0.05, 0.35)
    } else {
        desk.band(-0.5, -0.2)
    };
    let h = 0.6;
    r.cuboid((tx - 0.1, tx + 0.1), ys, (0.0, h), DARK);
    r.on_front(ys.1, (tx - 0.06, tx + 0.06), (0.06, h - 0.2), light(DARK));
    r.on_front(ys.1, (tx - 0.03, tx + 0.03), (h - 0.12, h - 0.07), ON);
}

/// A screen's face towards the viewer: its picture when it faces them, its back otherwise.
fn screen(r: &mut Raster, face: f32, xs: (f32, f32), zs: (f32, f32), shown: bool) {
    let inner = ((xs.0 + 0.04, xs.1 - 0.04), (zs.0 + 0.04, zs.1 - 0.04));
    if !shown {
        r.on_front(face, inner.0, inner.1, light(DARK));
        return;
    }
    r.on_front(face, inner.0, inner.1, SCREEN);
    for (i, code) in CODE.into_iter().enumerate() {
        let lz = zs.1 - 0.1 - i as f32 * 0.08;
        if lz - 0.03 < zs.0 + 0.06 {
            break;
        }
        let end = (xs.0 + 0.14 + ((i * 3) % 4) as f32 * 0.06).min(xs.1 - 0.08);
        r.on_front(face, (xs.0 + 0.08, end), (lz - 0.03, lz), code);
    }
}

/// A monitor on a stand at the far side of the desk.
fn monitor(r: &mut Raster, mx: f32, desk: &Desk) {
    let z = desk.z;
    r.cuboid(
        (mx + 0.2, mx + 0.32),
        desk.band(0.42, 0.5),
        (z, z + 0.22),
        DARK,
    );
    let ys = desk.band(0.47, 0.55);
    r.cuboid((mx, mx + 0.52), ys, (z + 0.22, z + 0.62), DARK);
    screen(r, ys.1, (mx, mx + 0.52), (z + 0.22, z + 0.62), desk.shown);
}

/// One thing on a desk, in the slot whose middle is `at` tiles across.
fn thing(r: &mut Raster, item: Item, at: f32, desk: &Desk) {
    let z = desk.z;
    let band = |t0, t1| desk.band(t0, t1);
    match item {
        Laptop => {
            let (sx, w) = (at - 0.3, 0.6);
            r.cuboid((sx, sx + w), band(0.04, 0.32), (z, z + 0.03), METAL);
            let keys = (sx + 0.06, sx + w - 0.06);
            r.flat(keys, band(0.08, 0.24), z + 0.03, dark(METAL));
            let lid = band(0.32, 0.37);
            r.cuboid((sx, sx + w), lid, (z + 0.03, z + 0.36), light(METAL));
            match desk.shown {
                true => screen(r, lid.1, (sx, sx + w), (z + 0.03, z + 0.36), true),
                false => r.on_front(lid.1, (at - 0.05, at + 0.05), (z + 0.17, z + 0.25), PAPER),
            }
        }
        Monitor => monitor(r, at - 0.26, desk),
        Monitors => {
            monitor(r, at - 0.55, desk);
            monitor(r, at + 0.03, desk);
        }
        Keyboard => {
            r.cuboid(
                (at - 0.24, at + 0.24),
                band(0.06, 0.2),
                (z, z + 0.025),
                DARK,
            );
            for row in 0..2 {
                let ys = band(0.08 + row as f32 * 0.06, 0.12 + row as f32 * 0.06);
                r.flat((at - 0.21, at + 0.21), ys, z + 0.025, light(DARK));
            }
        }
        Mouse => {
            let mx = at + desk.right * MOUSE_ACROSS;
            r.cuboid(
                (mx - 0.04, mx + 0.04),
                band(0.08, 0.18),
                (z, z + 0.035),
                light(METAL),
            );
        }
        Tower => {}
        Mug => {
            let (m0, m1) = band(0.12, 0.26);
            let mx = at - 0.08;
            r.cuboid((mx, mx + 0.14), (m0, m1), (z, z + 0.16), MUG);
            let handle = (m0 + 0.04, m1 - 0.04);
            r.cuboid((mx + 0.14, mx + 0.18), handle, (z + 0.04, z + 0.12), MUG);
            r.flat(
                (mx + 0.02, mx + 0.12),
                (m0 + 0.02, m1 - 0.02),
                z + 0.16,
                COFFEE,
            );
        }
        Papers => {
            for (i, height) in [0.12, 0.22].into_iter().enumerate() {
                let ys = band(0.1, 0.4);
                let px = at - 0.19 + i as f32 * 0.2;
                r.cuboid((px, px + 0.18), ys, (z, z + height), PAPER);
                let line = (z + height * 0.5, z + height * 0.5 + 0.02);
                r.on_front(ys.1, (px, px + 0.18), line, PRINT);
            }
        }
        Books => {
            let ys = band(0.12, 0.42);
            for (i, &cover) in BOOKS[..3].iter().enumerate() {
                let bz = z + i as f32 * 0.07;
                let shift = (i % 2) as f32 * 0.04;
                let xs = (at - 0.17 + shift, at + 0.13 + shift);
                r.cuboid(xs, ys, (bz, bz + 0.07), cover);
            }
        }
        Flasks => {
            for (i, &liquid) in FLASKS[..2].iter().enumerate() {
                let (f0, f1) = band(0.15, 0.31);
                let fx = at - 0.17 + i as f32 * 0.2;
                r.cuboid((fx, fx + 0.14), (f0, f1), (z, z + 0.16), liquid);
                let neck = (f0 + 0.04, f1 - 0.04);
                r.cuboid((fx + 0.03, fx + 0.11), neck, (z + 0.16, z + 0.3), PAPER);
            }
        }
        Tablet => {
            let (t0, t1) = band(0.08, 0.4);
            r.cuboid((at - 0.2, at + 0.2), (t0, t1), (z, z + 0.03), DARK);
            r.flat(
                (at - 0.16, at + 0.16),
                (t0 + 0.04, t1 - 0.04),
                z + 0.03,
                TABLET,
            );
        }
        Device => {
            let ys = band(0.12, 0.42);
            r.cuboid((at - 0.18, at + 0.18), ys, (z, z + 0.2), DARK);
            for (i, led) in LEDS.into_iter().enumerate() {
                let lx = at - 0.12 + i as f32 * 0.09;
                r.on_front(ys.1, (lx, lx + 0.06), (z + 0.08, z + 0.14), led);
            }
        }
    }
}

/// An office chair whose sitter faces `facing`, so its back is behind them.
pub fn chair(r: &mut Raster, (x, y): (f32, f32), facing: Facing) {
    let behind = if facing == Facing::Up { -1.0 } else { 1.0 };
    let span = |a: f32, b: f32| {
        let (a, b) = (y - a * behind, y - b * behind);
        (a.min(b), a.max(b))
    };
    r.cuboid((x - 0.2, x + 0.2), span(-0.15, 0.05), (0.0, 0.05), DARK);
    r.cuboid(
        (x - 0.03, x + 0.03),
        span(-0.08, -0.02),
        (0.05, 0.38),
        METAL,
    );
    let seat = (span(-0.15, 0.25), (0.38, 0.45));
    let back = (span(0.25, 0.35), (0.4, 1.05));

    // Farther first, so the nearer part covers it.
    let parts = if facing == Facing::Up {
        [seat, back]
    } else {
        [back, seat]
    };
    for (ys, zs) in parts {
        r.cuboid((x - 0.22, x + 0.22), ys, zs, CHAIR);
    }
}
