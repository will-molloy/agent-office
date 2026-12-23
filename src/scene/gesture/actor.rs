//! The acting agent a gesture is drawn for, and how it draws what it holds.

use crate::scene::acts::Act;
use crate::scene::camera::SUB;
use crate::scene::gesture::shape::{Fuz, Shape, forward};
use crate::scene::layout::{Drink, Facing};
use crate::scene::raster::{P3, Raster, Rgb};

const SLEEVE: Rgb = (160, 110, 64);
const COFFEE: Rgb = (110, 70, 40);
const WATER: Rgb = (150, 205, 240);

/// The acting agent a gesture is drawn for, with its upper body leaned.
pub struct Actor {
    pub x: f32,
    pub y: f32,
    pub neck: f32,
    pub facing: Facing,
    pub frame: u8,
    pub act: Act,
    pub shape: Shape,
    pub drink: Option<Drink>,
    pub skin: Rgb,
    pub sleeve: Rgb,
}

/// Which layer of the avatar a part of a gesture is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Before the body, for what the body stands in front of.
    Behind,

    /// After the body and arms, before the head.
    Body,

    /// After the head.
    Front,
}

impl Actor {
    pub fn at(&self, f: f32, u: f32, z: f32) -> P3 {
        let (fx, fy) = forward(self.facing);
        let (ux, uy) = match self.facing {
            Facing::Up | Facing::Down => (1.0, 0.0),
            Facing::Left | Facing::Right => (0.0, 1.0),
        };
        (self.x + f * fx + u * ux, self.y + f * fy + u * uy, z)
    }

    /// Its frame of the loop.
    pub fn f(&self) -> usize {
        usize::from(self.frame % 4)
    }

    /// Where its hand on the `u` side is.
    pub fn hand(&self) -> Fuz {
        self.shape.hands[0].unwrap_or((0.0, 0.0, 0.0))
    }

    pub fn side(&self) -> bool {
        matches!(self.facing, Facing::Left | Facing::Right)
    }

    /// How far its fixture's face is in front of it, in tiles.
    pub fn back(&self) -> f32 {
        f32::from(self.act.back) / SUB
    }

    /// Where its place is across from it, in tiles.
    pub fn across(&self) -> f32 {
        -f32::from(self.act.across) / SUB
    }

    /// A box spanning `f`, `u` and `z` in the agent's frame.
    pub fn block(&self, r: &mut Raster, f: (f32, f32), u: (f32, f32), z: (f32, f32), c: Rgb) {
        let (a, b) = (self.at(f.0, u.0, z.0), self.at(f.1, u.1, z.1));
        r.cuboid(
            (a.0.min(b.0), a.0.max(b.0)),
            (a.1.min(b.1), a.1.max(b.1)),
            z,
            c,
        );
    }

    /// A box `w` wide across the screen and `d` deep, centred on `(f, u)`.
    pub fn card(
        &self,
        r: &mut Raster,
        (f, u): (f32, f32),
        (w, d): (f32, f32),
        z: (f32, f32),
        c: Rgb,
    ) {
        let (x, y, _) = self.at(f, u, 0.0);
        r.cuboid((x - w / 2.0, x + w / 2.0), (y - d / 2.0, y + d / 2.0), z, c);
    }

    /// A chain of small cubes from `a` to `b`, `half` tiles from the line each way.
    pub fn rod(&self, r: &mut Raster, a: Fuz, b: Fuz, half: f32, c: Rgb) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        let length = ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2) + (q.2 - p.2).powi(2)).sqrt();
        let steps = (length / 0.02).ceil().max(1.0) as usize;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (x, y, z) = (
                p.0 + (q.0 - p.0) * t,
                p.1 + (q.1 - p.1) * t,
                p.2 + (q.2 - p.2) * t,
            );
            r.cuboid(
                (x - half, x + half),
                (y - half, y + half),
                (z - half, z + half),
                c,
            );
        }
    }

    /// A line one pixel or more wide from `a` to `b`, for something thin like a cue.
    pub fn line(&self, r: &mut Raster, a: Fuz, b: Fuz, c: Rgb) {
        let from = r.projection.project(self.at(a.0, a.1, a.2));
        let to = r.projection.project(self.at(b.0, b.1, b.2));
        let width = (r.projection.scale.px() * 1.2).round().max(1.0) as i64;
        r.line(from, to, width, c);
    }

    /// A cup held at `(f, u, z)`, its bottom at `z`.
    pub fn cup(&self, r: &mut Raster, (f, u, z): Fuz, drink: Drink) {
        let (x, y, _) = self.at(f, u, 0.0);
        let paper = r.palette.paper;
        match drink {
            Drink::Coffee => {
                self.card(r, (f, u), (0.1, 0.1), (z, z + 0.12), paper);
                self.card(r, (f, u), (0.11, 0.1), (z + 0.03, z + 0.07), SLEEVE);
                r.flat((x - 0.04, x + 0.04), (y - 0.04, y + 0.04), z + 0.12, COFFEE);
            }
            Drink::Water => {
                self.card(r, (f, u), (0.09, 0.09), (z, z + 0.13), paper);
                r.flat((x - 0.03, x + 0.03), (y - 0.03, y + 0.03), z + 0.13, WATER);
            }
        }
    }

    /// Draws an arm from its shoulder to `hand`: `which` is 0 for the hand
    /// on the `u` side and 1 for the other.
    pub fn arm(&self, r: &mut Raster, which: usize, hand: Fuz) {
        let sign = if which == 0 { 1.0 } else { -1.0 };
        let shoulder = match self.side() {
            true => (-0.04, 0.12 * sign, self.neck - 0.06),
            false => (0.0, 0.215 * sign, self.neck - 0.06),
        };
        self.rod(r, shoulder, hand, 0.035, self.sleeve);
        self.rod(r, hand, hand, 0.04, self.skin);
    }
}
