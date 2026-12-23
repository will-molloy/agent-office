//! The chess table, its pieces and the geometry the players reach over.
//!
//! Ranks run along the table's length, away from the player of white, and
//! files across it, `a` farthest from the viewer. A table is its `TABLE_D`
//! deep front part, with `BAND` of floor behind it that its players' arms
//! and nobody else may use.

use super::board::{Board, GAME, Kind, PLIES, Piece, Side, Square, captured};
use super::timeline::{Scene, Spot, Step};
use crate::scene::avatar::draw::{Sprite, canvas};
use crate::scene::camera::Scale;
use crate::scene::desk::DESK_TOP;
use crate::scene::layout::{Facing, Tiles};
use crate::scene::raster::{Raster, Rgb, dark, light};
use crate::scene::theme::Theme;

/// A square's length along the table, and across it, in tiles.
pub const SQ_X: f32 = 0.14;
pub const SQ_Y: f32 = 0.1867;

/// The table around the board: the wood at each end and at the back, and the
/// strip in front where the taken pieces stand.
const MARGIN_X: f32 = 0.07;
const MARGIN_Y: f32 = 0.08;
const STRIP: f32 = 0.22;

pub const TABLE_W: f32 = 8.0 * SQ_X + 2.0 * MARGIN_X;
pub const TABLE_D: f32 = 8.0 * SQ_Y + MARGIN_Y + STRIP;

/// The floor behind the table that nobody walks on.
pub const BAND: f32 = 0.8;

/// How far a player stands from the table's end, in tiles.
pub const GAP: f32 = 0.17;

/// The tabletop's height, which the board lies on.
pub const TOP: f32 = DESK_TOP;

const LIGHT_SQUARE: Rgb = (222, 190, 132);
const DARK_SQUARE: Rgb = (116, 74, 46);
const WOOD: Rgb = (104, 60, 40);
const SURFACE: Rgb = (132, 82, 52);
const FRAME: Rgb = (66, 38, 28);
const GILT: Rgb = (214, 172, 80);
const WHITE: Rgb = (250, 242, 218);
const BLACK: Rgb = (46, 44, 66);
const WHITE_EDGE: Rgb = (118, 84, 58);
const BLACK_EDGE: Rgb = (104, 106, 140);

/// How far a piece's outline stands out from it, in tiles.
const EDGE: f32 = 0.011;

/// The table's whole footprint, in tiles across and deep.
pub const FOOT: (f32, f32) = (TABLE_W, TABLE_D + BAND);

/// Where the board's near-left corner is, for a table whose visible part has
/// its back-left corner at `(x0, yt)`.
fn corner(x0: f32, yt: f32) -> (f32, f32) {
    (x0 + MARGIN_X, yt + MARGIN_Y)
}

/// The middle of `square`, from the board's back-left corner.
fn centre((file, rank): Square, (bx, by): (f32, f32)) -> (f32, f32) {
    (
        bx + (f32::from(rank) + 0.5) * SQ_X,
        by + (f32::from(file) + 0.5) * SQ_Y,
    )
}

/// Where a player of `side`, standing at the middle of its table's end, reaches
/// for a point over `spot`: how far across it and how far forward, in tiles.
pub fn reach(side: Side, Spot(file, rank): Spot) -> (f32, f32) {
    let along = match side {
        Side::White => rank + 0.5,
        Side::Black => 7.5 - rank,
    };
    (
        -TABLE_D / 2.0 + MARGIN_Y + (file + 0.5) * SQ_Y,
        GAP + MARGIN_X + along * SQ_X,
    )
}

/// How much wider and how much lower than a real piece's proportions each
/// piece is drawn, so that a piece stays inside its square and does not hide
/// the squares behind it.
const WIDER: f32 = 1.2;
const LOWER: f32 = 0.85;

/// How tall a piece of `kind` stands, in tiles.
pub fn height(kind: Kind) -> f32 {
    LOWER
        * match kind {
            Kind::Pawn => 0.115,
            Kind::Rook => 0.15,
            Kind::Knight => 0.17,
            Kind::Bishop => 0.2,
            Kind::Queen => 0.225,
            Kind::King => 0.265,
        }
}

/// The table standing on `foot`, its visible part in front of the band.
pub fn table(r: &mut Raster, foot: Tiles) {
    let Tiles { x0, x1, y1, .. } = foot;
    let yt = y1 - TABLE_D;

    // Turned legs, the back ones first, and the apron between them.
    for (lx, ly) in [
        (x0 + 0.05, yt + 0.06),
        (x1 - 0.11, yt + 0.06),
        (x0 + 0.05, y1 - 0.12),
        (x1 - 0.11, y1 - 0.12),
    ] {
        let leg = |r: &mut Raster, inset: f32, zs: (f32, f32), c: Rgb| {
            r.cuboid(
                (lx + inset, lx + 0.06 - inset),
                (ly + inset, ly + 0.06 - inset),
                zs,
                c,
            );
        };
        leg(r, 0.0, (0.0, 0.04), dark(WOOD));
        leg(r, 0.012, (0.04, 0.3), WOOD);
        leg(r, 0.0, (0.3, 0.36), light(WOOD));
        leg(r, 0.012, (0.36, TOP - 0.1), WOOD);
    }
    r.cuboid(
        (x0 + 0.05, x1 - 0.05),
        (y1 - 0.1, y1 - 0.07),
        (TOP - 0.15, TOP - 0.08),
        dark(WOOD),
    );

    // The top, its gilt edge, and the framed board.
    r.cuboid((x0, x1), (yt, y1), (TOP - 0.08, TOP), WOOD);
    r.flat((x0, x1), (yt, y1), TOP, SURFACE);
    r.on_front(y1, (x0 + 0.01, x1 - 0.01), (TOP - 0.02, TOP - 0.01), GILT);
    let (bx, by) = corner(x0, yt);
    let (bw, bd) = (8.0 * SQ_X, 8.0 * SQ_Y);
    r.flat(
        (bx - 0.03, bx + bw + 0.03),
        (by - 0.03, by + bd + 0.03),
        TOP,
        FRAME,
    );
    for file in 0..8u8 {
        for rank in 0..8u8 {
            let colour = match (file + rank) % 2 {
                0 => DARK_SQUARE,
                _ => LIGHT_SQUARE,
            };
            let (cx, cy) = centre((file, rank), (bx, by));
            r.flat(
                (cx - SQ_X / 2.0, cx + SQ_X / 2.0),
                (cy - SQ_Y / 2.0, cy + SQ_Y / 2.0),
                TOP,
                colour,
            );
        }
    }
}

fn colour(side: Side) -> Rgb {
    match side {
        Side::White => WHITE,
        Side::Black => BLACK,
    }
}

/// A piece standing on the board at `(x, y)` with its base at height `z`,
/// `scale` times its full size, its knight's head turned to `facing`.
pub fn piece(r: &mut Raster, (x, y): (f32, f32), z: f32, p: Piece, facing: Facing, scale: f32) {
    let c = colour(p.side);
    let edge = match p.side {
        Side::White => WHITE_EDGE,
        Side::Black => BLACK_EDGE,
    };
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
    let slab = |r: &mut Raster, dx: f32, half: f32, (z0, z1): (f32, f32), c: Rgb| {
        let half = half * WIDER * scale;
        let x = x + dx * WIDER * scale;
        let (z0, z1) = (z + z0 * LOWER * scale, z + z1 * LOWER * scale);
        let rim = EDGE * scale;
        r.cuboid(
            (x - half - rim, x + half + rim),
            (y - half * 0.9 - rim, y + half * 0.9 + rim),
            (z0 - rim * 0.5, z1),
            edge,
        );
        r.cuboid(
            (x - half, x + half),
            (y - half * 0.9, y + half * 0.9),
            (z0, z1),
            c,
        );
    };
    match p.kind {
        Kind::Pawn => {
            slab(r, 0.0, 0.036, (0.0, 0.03), c);
            slab(r, 0.0, 0.02, (0.03, 0.08), c);
            slab(r, 0.0, 0.03, (0.08, 0.115), c);
        }
        Kind::Rook => {
            slab(r, 0.0, 0.04, (0.0, 0.035), c);
            slab(r, 0.0, 0.028, (0.035, 0.115), c);
            slab(r, 0.0, 0.04, (0.115, 0.15), c);
            slab(r, 0.0, 0.012, (0.15, 0.16), dark(c));
        }
        Kind::Knight => {
            slab(r, 0.0, 0.04, (0.0, 0.035), c);
            slab(r, 0.0, 0.028, (0.035, 0.1), c);
            slab(r, 0.01 * toward, 0.03, (0.1, 0.16), c);
            slab(r, 0.038 * toward, 0.02, (0.1, 0.135), c);
            slab(r, -0.01 * toward, 0.012, (0.16, 0.18), dark(c));
        }
        Kind::Bishop => {
            slab(r, 0.0, 0.04, (0.0, 0.035), c);
            slab(r, 0.0, 0.022, (0.035, 0.12), c);
            slab(r, 0.0, 0.032, (0.12, 0.17), c);
            slab(r, 0.0, 0.012, (0.17, 0.2), c);
        }
        Kind::Queen => {
            slab(r, 0.0, 0.042, (0.0, 0.035), c);
            slab(r, 0.0, 0.03, (0.035, 0.11), c);
            slab(r, 0.0, 0.022, (0.11, 0.17), c);
            slab(r, 0.0, 0.042, (0.17, 0.2), c);
            slab(r, 0.0, 0.018, (0.2, 0.225), GILT);
        }
        Kind::King => {
            slab(r, 0.0, 0.042, (0.0, 0.035), c);
            slab(r, 0.0, 0.03, (0.035, 0.12), c);
            slab(r, 0.0, 0.022, (0.12, 0.18), c);
            slab(r, 0.0, 0.038, (0.18, 0.205), c);
            slab(r, 0.0, 0.008, (0.205, 0.265), GILT);
            slab(r, 0.0, 0.024, (0.232, 0.25), GILT);
        }
    }
}

/// The player of `side` in `facing`, holding a knight while it waits.
pub fn ready(r: &mut Raster, facing: Facing, (x, y, neck): (f32, f32, f32)) {
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
    let side = match facing {
        Facing::Left => Side::Black,
        _ => Side::White,
    };
    let knight = Piece {
        side,
        kind: Kind::Knight,
    };
    piece(
        r,
        (x + 0.22 * toward, y + 0.16),
        neck - 0.4,
        knight,
        facing,
        1.0,
    );
}

/// The pieces `scene` shows, its taken pieces beside the board, anchored at
/// the middle of the table's footprint.
pub fn sprite(theme: &Theme, scale: Scale, scene: Scene) -> Sprite {
    canvas(theme, scale, (TABLE_W / 2.0 + 0.2, 1.7, 0.6), |r| {
        let (x0, yt) = (-TABLE_W / 2.0, FOOT.1 / 2.0 - TABLE_D);
        let origin = corner(x0, yt);
        let plies = usize::from(scene.plies);
        let mut board = Board::after(plies);
        let mv = GAME.get(plies).filter(|_| plies < PLIES);
        if let (Some(m), Step::Lifted | Step::Taken) = (mv, scene.step) {
            board = board.without(m.from);
            if scene.step == Step::Taken {
                board = board.without(m.to);
            }
        }
        for (sq, p) in board.pieces() {
            let facing = match p.side {
                Side::White => Facing::Right,
                Side::Black => Facing::Left,
            };
            piece(r, centre(sq, origin), TOP, p, facing, 1.0);
        }

        // The taken pieces, white's from the left end and black's from the right.
        let taken = usize::from(scene.step == Step::Taken && mv.is_some());
        let lost = captured(plies + taken);
        let row = origin.1 + 8.0 * SQ_Y + STRIP / 2.0 + 0.02;
        for (side, kinds) in [Side::White, Side::Black].into_iter().zip(&lost) {
            for (i, kind) in kinds.iter().enumerate() {
                let step = 0.09;
                let x = match side {
                    Side::White => origin.0 + 0.04 + i as f32 * step,
                    Side::Black => origin.0 + 8.0 * SQ_X - 0.04 - i as f32 * step,
                };
                let p = Piece { side, kind: *kind };
                piece(r, (x, row), TOP, p, Facing::Right, 0.65);
            }
        }
    })
}
