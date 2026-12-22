//! Colours and small pixel pictures the pink theme's drawings share.

use crate::scene::raster::{Raster, Rgb};

pub const CREAM: Rgb = (252, 246, 240);
pub const WHITE: Rgb = (255, 255, 255);
pub const HOT: Rgb = (226, 52, 120);
pub const BERRY: Rgb = (168, 38, 96);
pub const BLUSH: Rgb = (250, 190, 208);
pub const MINT: Rgb = (140, 214, 186);
pub const TEAL: Rgb = (52, 156, 160);
pub const SKY: Rgb = (130, 190, 245);
pub const AQUA: Rgb = (112, 206, 216);
pub const LAVENDER: Rgb = (178, 152, 232);
pub const PLUM: Rgb = (92, 52, 104);
pub const BUTTER: Rgb = (250, 224, 122);
pub const GOLD: Rgb = (232, 178, 70);
pub const CHARCOAL: Rgb = (56, 48, 66);
pub const GLASS: Rgb = (200, 232, 244);

/// How wide and tall one art pixel is, in tiles.
pub const PX: (f32, f32) = (1.0 / 16.0, 1.0 / 12.0);

/// A heart three art pixels across.
pub const HEART_SMALL: &[&str] = &["#.#", "###", ".#."];

/// A heart five art pixels across.
pub const HEART: &[&str] = &[".#.#.", "#####", ".###.", "..#.."];

/// Draws `rows` of art pixels on the plane `y`, its top-left pixel at `(x, z)`,
/// where `z` is the top edge. Every `#` is drawn in `colour`.
pub fn pixels(r: &mut Raster, y: f32, (x, z): (f32, f32), rows: &[&str], colour: Rgb) {
    coloured(r, y, (x, z), rows, &[('#', colour)]);
}

/// Like `pixels`, but each character in `key` has its own colour and any
/// other character leaves its pixel alone.
pub fn coloured(r: &mut Raster, y: f32, (x, z): (f32, f32), rows: &[&str], key: &[(char, Rgb)]) {
    for (row, line) in rows.iter().enumerate() {
        let top = z - row as f32 * PX.1;
        let cells: Vec<char> = line.chars().collect();
        let mut col = 0;
        while col < cells.len() {
            let c = cells[col];
            let run = cells[col..].iter().take_while(|&&d| d == c).count();
            if let Some(&(_, colour)) = key.iter().find(|(k, _)| *k == c) {
                let x0 = x + col as f32 * PX.0;
                r.on_front(y, (x0, x0 + run as f32 * PX.0), (top - PX.1, top), colour);
            }
            col += run;
        }
    }
}

/// The width in tiles of `rows`.
pub fn width(rows: &[&str]) -> f32 {
    rows.iter().map(|row| row.len()).max().unwrap_or(0) as f32 * PX.0
}

/// A heart of `HEART_SMALL` or `HEART` on the plane `y`, centred on `x`, its
/// top at `z`.
pub fn heart(r: &mut Raster, y: f32, (x, z): (f32, f32), rows: &[&str], colour: Rgb) {
    pixels(r, y, (x - width(rows) / 2.0, z), rows, colour);
}

pub const LEAF: Rgb = (92, 182, 120);
pub const BOOKS: [Rgb; 5] = [
    (244, 142, 178),
    (140, 214, 186),
    (178, 152, 232),
    (250, 224, 122),
    (130, 190, 245),
];

/// A flower of three boxes at `(x, z)` on the plane `y`, `petal` round a butter heart.
pub fn bloom(r: &mut Raster, y: f32, (x, z): (f32, f32), petal: Rgb) {
    r.cuboid(
        (x - 0.05, x + 0.05),
        (y - 0.03, y + 0.03),
        (z - 0.03, z + 0.05),
        petal,
    );
    r.cuboid(
        (x - 0.02, x + 0.02),
        (y - 0.035, y + 0.035),
        (z, z + 0.03),
        BUTTER,
    );
}
