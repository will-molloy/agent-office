//! A jack-o'-lantern whose carved face flickers on the beat.
//!
//! One stands against the back wall at each end of every room, in the first
//! clear spot from the end. The carving is dark in the pumpkin's own picture
//! and lit by a glow over it, so the light flickers while the pumpkin stays
//! put.

use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::glow::{Glow, Kind};
use crate::scene::holiday::Decor;
use crate::scene::holiday::spots::{End, along_back};
use crate::scene::layout::{Furniture, Layout, Piece, Tiles};
use crate::scene::palette::Palette;
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::room_shell::grain::{PX_X, PX_Z};

const SKIN: Rgb = (206, 96, 22);
const STEM: Rgb = (84, 126, 56);
const HOLLOW: Rgb = (52, 24, 10);

pub static PUMPKIN: Decor = Decor {
    name: "jack-o-lantern",
    draw,
};

/// The pumpkin's rows, top first. A body pixel is an `o`, a stem pixel an `s`,
/// and a carved eye, nose or mouth pixel an `e`, `n` or `m`.
#[rustfmt::skip]
const ART: [&str; 10] = [
    ".....ss.....",
    "..oooooooo..",
    ".oooooooooo.",
    "oooooooooooo",
    "ooeeooooeeoo",
    "oeeeooooeeeo",
    "ooooonnooooo",
    "ommoommoommo",
    "oommmmmmmmoo",
    ".oooooooooo.",
];

/// The pumpkin's width, in art pixels, and its size on the floor, across and
/// front to back, in tiles.
const WIDTH: i32 = 12;
const SIZE: (f32, f32) = (0.8, 0.4);

/// How tall the pumpkin stands, in tiles.
const HEIGHT: f32 = 0.9;

/// How far from the front of the foot the face stands, in tiles.
const FACE: f32 = 0.06;

/// How far along the back wall the search for a clear spot reaches, in tiles.
const REACH: f32 = 4.0;

/// The light in the carving on each frame of its flicker.
const LIGHT: [Rgb; 4] = [
    (255, 214, 80),
    (250, 160, 50),
    (255, 228, 110),
    (238, 124, 40),
];

/// The brightest spark of the flame, which moves about the carving from frame
/// to frame.
const SPARK: Rgb = (255, 246, 176);

/// The flicker of the carved face, anchored on the foot of the face's middle.
static FLICKER: Kind = Kind {
    name: "pumpkin-light",
    frames: LIGHT.len() as u8,
    draw: flicker,
};

/// A pumpkin at each end of the back wall, where the floor is clear. The
/// second keeps clear of the first.
pub fn pieces(layout: &Layout) -> Vec<Piece> {
    let apart = |a: &Tiles, b: &Tiles| a.x1 <= b.x0 || b.x1 <= a.x0;
    let mut feet: Vec<Tiles> = Vec::new();
    for end in [End::Left, End::Right] {
        let found = along_back(layout, SIZE, HEIGHT, end, REACH);
        feet.extend(found.filter(|foot| feet.iter().all(|f| apart(f, foot))));
    }
    feet.into_iter()
        .map(|foot| {
            let at = ((foot.x0 + foot.x1) / 2.0, (foot.y0 + foot.y1) / 2.0);
            Piece::new(Furniture::Decor(PUMPKIN), at, foot)
        })
        .collect()
}

/// The glow over each pumpkin's face.
pub fn glows(layout: &Layout) -> Vec<Glow> {
    let pumpkins = layout
        .pieces
        .iter()
        .filter(|p| p.furniture == Furniture::Decor(PUMPKIN));
    pumpkins
        .map(|piece| Glow {
            kind: &FLICKER,
            at: (piece.at.0, piece.foot.y1 - FACE, 0.0),
            front: (piece.foot.y1 * 16.0).round() / 16.0,
        })
        .collect()
}

/// The art's pixel at `(row, col)`, or a blank outside it.
fn at(row: i32, col: i32) -> char {
    let line = usize::try_from(row).ok().and_then(|r| ART.get(r));
    let c = usize::try_from(col).ok().and_then(|c| line?.chars().nth(c));
    c.unwrap_or('.')
}

/// Whether the pixel is part of the carving.
fn carved(c: char) -> bool {
    matches!(c, 'e' | 'n' | 'm')
}

/// Whether the pixel is skin that touches the carving, which is cut in shade.
fn cut(row: i32, col: i32) -> bool {
    let beside = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    at(row, col) == 'o' && beside.iter().any(|(dr, dc)| carved(at(row + dr, col + dc)))
}

/// Draws the pumpkin standing at `piece`'s middle, with its carving dark.
fn draw(r: &mut Raster, piece: &Piece) {
    let left = piece.at.0 - WIDTH as f32 / 2.0 * PX_X;
    let y = piece.foot.y1 - FACE;
    let rows = ART.len() as i32;
    for (row, line) in ART.iter().enumerate() {
        let z = (ART.len() - 1 - row) as f32 * PX_Z;
        for (col, c) in line.chars().enumerate() {
            let (row, col) = (row as i32, col as i32);

            // The left of the pumpkin catches the light, the right and the
            // underside are in shade, and the cuts have dark edges.
            let colour = match c {
                's' => STEM,
                'o' if cut(row, col) || row == rows - 1 => dark(SKIN),
                'o' if col >= WIDTH - 2 => dark(SKIN),
                'o' if col <= 2 && (2..=4).contains(&row) => light(SKIN),
                'o' => SKIN,
                'e' | 'n' | 'm' => HOLLOW,
                _ => continue,
            };
            let x = left + col as f32 * PX_X;
            r.on_front(y, (x, x + PX_X), (z, z + PX_Z), colour);
        }
    }
}

/// The carving, lit as it is on `frame`.
fn flicker(palette: &Palette, scale: Scale, frame: u8) -> Sprite {
    let glow = LIGHT[usize::from(frame) % LIGHT.len()];
    let up = ART.len() as f32 * PX_Z;
    canvas(palette, scale, (0.5, up, 0.1), |r| {
        let left = -(WIDTH as f32) / 2.0 * PX_X;
        for (row, line) in ART.iter().enumerate() {
            let z = (ART.len() - 1 - row) as f32 * PX_Z;
            for (col, c) in line.chars().enumerate() {
                if !carved(c) {
                    continue;
                }
                let spark = (row * 3 + col + usize::from(frame)) % 5 == 0;
                let colour = if spark { SPARK } else { glow };
                let x = left + col as f32 * PX_X;
                r.on_front(0.0, (x, x + PX_X), (z, z + PX_Z), colour);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;
    use crate::scene::holiday::Dressing;
    use crate::scene::holiday::halloween::HOLIDAY;

    #[test]
    fn every_room_has_a_pumpkin_at_each_end_of_the_back_wall_and_a_glow_for_each() {
        let date = NaiveDate::from_ymd_opt(2026, 10, 31).unwrap();
        let dressing = Dressing {
            holiday: &HOLIDAY,
            date,
        };
        for room in Room::ALL {
            for size in [(900, 600), (1400, 700), (592, 288), (300, 200)] {
                let bare = Layout::new(Camera::new(room, 2, size.0, size.1));
                let dressed = Layout::new(bare.camera.dressed(Some(dressing)));
                let pumpkins = &dressed.pieces[bare.pieces.len()..];
                let glows = glows(&dressed);

                let what = format!("{room:?} {size:?}");
                assert_eq!(pumpkins.len(), 2, "{what}");
                assert_eq!(glows.len(), 2, "{what}");
                let (a, b) = (pumpkins[0].foot, pumpkins[1].foot);
                assert!(a.x1 <= b.x0, "{what}: the pumpkins overlap");
                assert_eq!(a.y0, b.y0, "{what}");
            }
        }
    }

    #[test]
    fn the_glow_lights_only_the_carving_and_looks_different_on_each_frame() {
        let palette = &crate::scene::theme::DEFAULT.palette;
        let carving = ART
            .iter()
            .flat_map(|line| line.chars())
            .filter(|&c| carved(c))
            .count();
        let frames: Vec<_> = (0..FLICKER.frames)
            .map(|frame| flicker(palette, Scale(64), frame).image)
            .collect();

        for (i, image) in frames.iter().enumerate() {
            let drawn = image.pixels().filter(|p| p.0[3] > 0).count();
            assert_eq!(drawn, carving * 16, "frame {i}");
            assert!(frames[..i].iter().all(|earlier| earlier != image), "{i}");
        }
        assert!(ART.iter().all(|line| line.len() == WIDTH as usize));
    }
}
