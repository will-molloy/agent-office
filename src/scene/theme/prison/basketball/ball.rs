//! The basketball: how it is drawn, and what a court shows of it on a frame.

use image::RgbaImage;

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::raster::{Projection, Raster, Rgb, dark, light};
use crate::scene::theme::Theme;

use super::court::{self, Pt, SIZE};
use super::flight::{Ball, FLOOR};

const ORANGE: Rgb = (240, 124, 34);
const SEAM: Rgb = (70, 34, 16);

/// How far the ball's middle is from its edge, in tiles.
const RADIUS: f32 = 0.11;

/// The finest step the ball's position is kept to, so a ball that moves
/// a little is still the same picture, in tiles.
const STEP: f32 = 32.0;

/// Where the ball is, in steps from the court's back-middle, and whether it
/// is among the net's strands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scene {
    x: i16,
    y: i16,
    z: i16,
    in_net: bool,
    spin: u8,
}

impl Scene {
    pub fn of(ball: Ball) -> Scene {
        let step = |v: f32| (v * STEP).round() as i16;
        Scene {
            x: step(ball.at.0),
            y: step(ball.at.1),
            z: step(ball.at.2),
            in_net: ball.in_net,
            spin: ball.spin,
        }
    }

    fn at(self) -> (f32, f32, f32) {
        let of = |v: i16| f32::from(v) / STEP;
        (of(self.x), of(self.y), of(self.z))
    }
}

/// Draws a ball with its middle at `(x, y, z)`, turned to `spin`.
pub fn draw(r: &mut Raster, (x, y, z): (f32, f32, f32), spin: u8) {
    let s = r.projection.scale.px();
    let radius = (RADIUS * 16.0 * s).round().max(2.0) as i64;
    let (cx, cy) = r.projection.project((x, y, z));
    let (cx, cy) = (cx.round() as i64, cy.round() as i64);
    let seam = if radius < 4 {
        0
    } else {
        (s * 0.35).round().max(1.0) as i64
    };
    for dy in -radius..=radius {
        let half = (((radius * radius - dy * dy) as f32).sqrt() + 0.4) as i64;
        for dx in -half..=half {
            let on_seam = match spin % 4 {
                0 => dx.abs() < seam || dy.abs() < seam,
                1 => (dx - dy).abs() < seam || (dx + dy).abs() < seam,
                2 => dx.abs() < seam || (dy.abs() - radius / 2).abs() < seam,
                _ => dy.abs() < seam || (dx.abs() - radius / 2).abs() < seam,
            };
            let lit = (dx + dy) * 3 < -radius;
            let shaded = (dx + dy) * 3 > radius;
            let colour = match (on_seam, lit, shaded) {
                (true, _, _) => SEAM,
                (_, true, _) => light(ORANGE),
                (_, _, true) => dark(ORANGE),
                _ => ORANGE,
            };
            r.rect((cx + dx, cy + dy), (1, 1), colour);
        }
    }
}

/// The ball over the court it plays on, with its shadow, anchored at the
/// middle of the court.
pub fn sprite(theme: &Theme, scale: Scale, scene: Scene) -> Sprite {
    let (x, y, z) = scene.at();
    let origin: Pt = (0.0, -SIZE.1 / 2.0);
    let s = scale.px();
    let reach = (RADIUS * 16.0 * s).ceil() + 3.0 * s;
    let flat = Projection {
        origin: (0.0, 0.0),
        scale,
    };
    let project = |p: (f32, f32, f32)| flat.project(court::at(origin, p));
    let mut points = vec![project((x, y, z)), project((x, y, 0.0))];
    if scene.in_net {
        let rim = (court::RIM.0, court::RIM.1);
        points.push(project((rim.0 - 0.2, rim.1 + 0.2, court::RIM_Z + 0.05)));
        points.push(project((
            rim.0 + 0.2,
            rim.1,
            court::RIM_Z - court::NET_LENGTH,
        )));
    }
    let fold = |f: fn(f32, f32) -> f32, start: f32, axis: fn(&(f32, f32)) -> f32| {
        points.iter().map(axis).fold(start, f)
    };
    let left = (fold(f32::min, f32::MAX, |p| p.0) - reach).floor();
    let right = fold(f32::max, f32::MIN, |p| p.0) + reach;
    let top = (fold(f32::min, f32::MAX, |p| p.1) - reach).floor();
    let bottom = fold(f32::max, f32::MIN, |p| p.1) + reach;
    let (sx, sy) = project((x, y, 0.0));
    let size = ((right - left).ceil() as u32, (bottom - top).ceil() as u32);
    let mut image = RgbaImage::new(size.0.max(1), size.1.max(1));
    let projection = Projection {
        origin: (-left, -top),
        scale,
    };
    let mut r = Raster::new(&mut image, projection, theme);
    let height = (z - FLOOR).max(0.0);
    let spread = (1.0 - height * 0.25).max(0.5);
    let w = (RADIUS * 16.0 * s * 1.1 * spread).round().max(2.0) as i64;
    let (px, py) = (sx - left, sy - top);
    for dy in -(w / 2)..=(w / 2) {
        let half = ((w * w - dy * dy * 4) as f32).max(0.0).sqrt() as i64;
        r.rect(
            (px as i64 - half, py as i64 + dy),
            (2 * half, 1),
            court::shadow(),
        );
    }
    draw(&mut r, court::at(origin, (x, y, z)), scene.spin);
    if scene.in_net {
        court::net(&mut r, origin, 0.0);
    }
    Sprite {
        image,
        anchor: ((-left) as i64, (-top) as i64),
    }
}
