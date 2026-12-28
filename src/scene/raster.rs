//! Drawing primitives: shaded boxes and flat shapes on the floor, projected
//! through a projection onto a picture's pixels.
//!
//! Every piece of art is a box with a light top and a front face, lit from above.

use image::{Rgba, RgbaImage};

use crate::scene::camera::{Scale, TILE_D, TILE_W, TILE_Z};

pub type Rgb = (u8, u8, u8);

/// A point on the floor, in tiles, with height above it.
pub type P3 = (f32, f32, f32);

pub const WOOD: Rgb = (176, 124, 76);
pub const METAL: Rgb = (120, 126, 140);
pub const DARK: Rgb = (44, 46, 58);
pub const PAPER: Rgb = (238, 238, 232);
pub const GLASS: Rgb = (126, 176, 222);
pub const FRAME: Rgb = (70, 74, 96);
pub const BOOKS: [Rgb; 5] = [
    (200, 70, 70),
    (70, 110, 200),
    (230, 190, 70),
    (70, 160, 100),
    (160, 90, 180),
];
pub const FLASKS: [Rgb; 3] = [(90, 210, 220), (150, 230, 90), (230, 120, 200)];
#[rustfmt::skip]
pub const CODE: [Rgb; 4] = [(120, 200, 250), (240, 200, 90), (130, 220, 130), (230, 120, 200)];
pub const SCREEN: Rgb = (24, 36, 56);
pub const PRINT: Rgb = (200, 200, 196);

/// A lit status light.
pub const ON: Rgb = (90, 230, 120);
pub const FAIL: Rgb = (230, 80, 70);
pub const GREEN: Rgb = (90, 200, 110);
pub const MARQUEE: Rgb = (250, 200, 70);

/// A lit button or key.
pub const LIT: Rgb = (255, 230, 90);

pub const INK: [Rgb; 4] = [
    (90, 120, 200),
    (240, 110, 190),
    (90, 170, 110),
    (230, 150, 60),
];

/// The selection ring and arrow.
pub const HIGHLIGHT: Rgb = (96, 224, 72);

/// A box's top face.
pub fn light((r, g, b): Rgb) -> Rgb {
    let up = |v: u8| v + ((255 - u16::from(v)) * 2 / 7) as u8;
    (up(r), up(g), up(b))
}

/// A face away from the light.
pub fn dark((r, g, b): Rgb) -> Rgb {
    let down = |v: u8| (u16::from(v) * 7 / 10) as u8;
    (down(r), down(g), down(b))
}

/// `a` moved `tenths` tenths of the way to `b`.
pub fn blend(a: Rgb, b: Rgb, tenths: u16) -> Rgb {
    let mix = |a: u8, b: u8| ((u16::from(a) * (10 - tenths) + u16::from(b) * tenths) / 10) as u8;
    (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
}

/// Where floor corner `(0, 0)` lands in a picture, and how big an art pixel is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projection {
    pub origin: (f32, f32),
    pub scale: Scale,
}

impl Projection {
    /// Where a point lands in the picture, in pixels.
    pub fn project(self, (x, y, z): P3) -> (f32, f32) {
        let s = self.scale.px();
        (
            self.origin.0 + x * TILE_W * s,
            self.origin.1 + y * TILE_D * s - z * TILE_Z * s,
        )
    }
}

/// A picture being drawn, which remembers the pixels it wrote.
pub struct Raster<'a> {
    pub image: &'a mut RgbaImage,
    pub projection: Projection,

    /// The pixels written so far: left, top, right and bottom, exclusive.
    pub touched: Option<(i64, i64, i64, i64)>,
}

impl<'a> Raster<'a> {
    pub fn new(image: &'a mut RgbaImage, projection: Projection) -> Raster<'a> {
        Raster {
            image,
            projection,
            touched: None,
        }
    }

    fn put(&mut self, px: i64, py: i64, (r, g, b): Rgb) {
        let (w, h) = (
            i64::from(self.image.width()),
            i64::from(self.image.height()),
        );
        if px < 0 || py < 0 || px >= w || py >= h {
            return;
        }
        self.image
            .put_pixel(px as u32, py as u32, Rgba([r, g, b, 255]));
        self.touched = Some(match self.touched {
            None => (px, py, px + 1, py + 1),
            Some((l, t, r, b)) => (l.min(px), t.min(py), r.max(px + 1), b.max(py + 1)),
        });
    }

    /// Fills a convex polygon of pixel points: every pixel whose centre is inside.
    pub fn polygon(&mut self, points: &[(f32, f32)], colour: Rgb) {
        let bound = |f: fn(f32, f32) -> f32, start: f32, axis: fn(&(f32, f32)) -> f32| {
            points.iter().map(axis).fold(start, f)
        };
        let min_x = bound(f32::min, f32::MAX, |p| p.0).floor() as i64;
        let max_x = bound(f32::max, f32::MIN, |p| p.0).ceil() as i64;
        let min_y = bound(f32::min, f32::MAX, |p| p.1).floor() as i64;
        let max_y = bound(f32::max, f32::MIN, |p| p.1).ceil() as i64;
        let edges = || (0..points.len()).map(|i| (points[i], points[(i + 1) % points.len()]));
        let area: f32 = edges().map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
        if area.abs() < f32::EPSILON {
            return;
        }
        let sign = area.signum();
        let (w, h) = (
            i64::from(self.image.width()),
            i64::from(self.image.height()),
        );
        for py in min_y.max(0)..max_y.min(h) {
            for px in min_x.max(0)..max_x.min(w) {
                let (cx, cy) = (px as f32 + 0.5, py as f32 + 0.5);
                let inside = edges().all(|(a, b)| {
                    ((b.0 - a.0) * (cy - a.1) - (b.1 - a.1) * (cx - a.0)) * sign >= 0.0
                });
                if inside {
                    self.put(px, py, colour);
                }
            }
        }
    }

    pub fn quad(&mut self, corners: [P3; 4], colour: Rgb) {
        let points = corners.map(|p| self.projection.project(p));
        self.polygon(&points, colour);
    }

    /// A shaded box from `(x0, y0, z0)` to `(x1, y1, z1)`: its front face, then its light top.
    pub fn cuboid(
        &mut self,
        (x0, x1): (f32, f32),
        (y0, y1): (f32, f32),
        (z0, z1): (f32, f32),
        colour: Rgb,
    ) {
        self.on_front(y1, (x0, x1), (z0, z1), colour);
        self.flat((x0, x1), (y0, y1), z1, light(colour));
    }

    /// A rectangle on the plane `y`, from `x0` to `x1` and `z0` to `z1`.
    pub fn on_front(&mut self, y: f32, (x0, x1): (f32, f32), (z0, z1): (f32, f32), colour: Rgb) {
        self.quad([(x0, y, z1), (x1, y, z1), (x1, y, z0), (x0, y, z0)], colour);
    }

    /// A rectangle on the floor or a box top, at height `z`.
    pub fn flat(&mut self, (x0, x1): (f32, f32), (y0, y1): (f32, f32), z: f32, colour: Rgb) {
        self.quad([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], colour);
    }

    /// A rectangle of pixels.
    pub fn rect(&mut self, (x, y): (i64, i64), (w, h): (i64, i64), colour: Rgb) {
        let right = (x + w).min(i64::from(self.image.width()));
        let bottom = (y + h).min(i64::from(self.image.height()));
        for py in y.max(0)..bottom {
            for px in x.max(0)..right {
                self.put(px, py, colour);
            }
        }
    }

    /// A line of `width` pixel squares between two pixel points.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: i64, colour: Rgb) {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1.0) as i64;
        let mut last: Option<(i64, i64)> = None;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let (x, y) = (x.floor() as i64, y.floor() as i64);
            match last {
                // Only the edges the square moved into are new, which keeps a wide line cheap.
                Some((lx, ly)) if (x - lx).abs() < width && (y - ly).abs() < width => {
                    let (dx, dy) = (x - lx, y - ly);
                    let left = if dx > 0 { x + width - dx } else { x };
                    let top = if dy > 0 { y + width - dy } else { y };
                    self.rect((left, y), (dx.abs(), width), colour);
                    self.rect((x, top), (width, dy.abs()), colour);
                }
                _ => self.rect((x, y), (width, width), colour),
            }
            last = Some((x, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_shade_from_light_to_dark() {
        let colour = (100, 120, 140);

        assert_eq!(light(colour), (144, 158, 172));
        assert_eq!(dark(colour), (70, 84, 98));
        assert_eq!(blend((0, 0, 0), (100, 200, 50), 5), (50, 100, 25));
    }

    #[test]
    fn line_fills_every_square_along_it_in_every_direction() {
        let (colour, width) = ((1, 2, 3), 4);
        let projection = Projection {
            origin: (0.0, 0.0),
            scale: Scale::ONE,
        };
        for to in [(30.0, 17.0), (3.0, 30.0), (16.0, 2.0), (2.0, 9.0)] {
            let from = (16.0, 16.0);
            let (mut line, mut squares) = (RgbaImage::new(40, 40), RgbaImage::new(40, 40));
            Raster::new(&mut line, projection).line(from, to, width, colour);
            let mut r = Raster::new(&mut squares, projection);
            let steps = f32::max((to.0 - from.0).abs(), (to.1 - from.1).abs()) as i64;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let along = |a: f32, b: f32| (a + (b - a) * t).floor() as i64;
                let corner = (along(from.0, to.0), along(from.1, to.1));
                r.rect(corner, (width, width), colour);
            }

            assert!(line == squares, "to {to:?}");
        }
    }

    #[test]
    fn cuboid_fills_the_pixels_whose_centres_its_faces_cover() {
        let mut image = RgbaImage::new(8, 16);
        let projection = Projection {
            origin: (0.0, 12.0),
            scale: Scale::ONE,
        };
        let mut r = Raster::new(&mut image, projection);
        r.cuboid((0.0, 0.25), (0.0, 0.25), (0.0, 0.25), (100, 120, 140));

        assert_eq!(r.touched, Some((0, 9, 4, 15)));
        assert_eq!(image.get_pixel(0, 12).0, [100, 120, 140, 255]);
        assert_eq!(image.get_pixel(0, 9).0, [144, 158, 172, 255]);
    }
}
