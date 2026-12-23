//! Drawing primitives: shaded boxes and flat shapes on the floor, projected
//! through a projection onto a picture's pixels.
//!
//! Every piece of art is a box with a light top and a front face, lit from above.

use image::{Rgba, RgbaImage};

use crate::scene::camera::{Scale, TILE_D, TILE_W, TILE_Z};
use crate::scene::palette::Palette;
use crate::scene::theme::Theme;

pub type Rgb = (u8, u8, u8);

/// A point on the floor, in tiles, with height above it.
pub type P3 = (f32, f32, f32);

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

/// The bounds `(left, top, right, bottom)` of `corners` when they are the
/// corners of a rectangle with horizontal and vertical sides, in order.
fn upright(corners: [(f32, f32); 4]) -> Option<(f32, f32, f32, f32)> {
    let [a, b, c, d] = corners;
    let sides = a.1 == b.1 && b.0 == c.0 && c.1 == d.1 && d.0 == a.0;
    let (left, right) = (a.0.min(c.0), a.0.max(c.0));
    let (top, bottom) = (a.1.min(c.1), a.1.max(c.1));
    (sides && left < right && top < bottom).then_some((left, top, right, bottom))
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

/// A picture being drawn in a theme, which remembers the pixels it wrote.
pub struct Raster<'a> {
    pub image: &'a mut RgbaImage,
    pub projection: Projection,
    pub theme: &'a Theme,

    /// The theme's palette.
    pub palette: &'a Palette,

    /// The pixels written so far: left, top, right and bottom, exclusive.
    pub touched: Option<(i64, i64, i64, i64)>,
}

impl<'a> Raster<'a> {
    pub fn new(
        image: &'a mut RgbaImage,
        projection: Projection,
        theme: &'a Theme,
    ) -> Raster<'a> {
        Raster {
            image,
            projection,
            theme,
            palette: &theme.palette,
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
        match upright(points) {
            Some(bounds) => self.upright(bounds, colour),
            None => self.polygon(&points, colour),
        }
    }

    /// Fills the pixels whose centres are inside `(left, top, right, bottom)`,
    /// the same ones `polygon` fills for those four corners.
    fn upright(&mut self, (left, top, right, bottom): (f32, f32, f32, f32), colour: Rgb) {
        let (w, h) = (
            i64::from(self.image.width()),
            i64::from(self.image.height()),
        );
        let first = |edge: f32| (edge - 0.5).ceil() as i64;
        let last = |edge: f32| (edge - 0.5).floor() as i64;
        for py in first(top).max(0)..=last(bottom).min(h - 1) {
            for px in first(left).max(0)..=last(right).min(w - 1) {
                self.put(px, py, colour);
            }
        }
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
        for py in y..y + h {
            for px in x..x + w {
                self.put(px, py, colour);
            }
        }
    }

    /// A line of `width` pixel squares between two pixel points.
    pub fn line(&mut self, from: (f32, f32), to: (f32, f32), width: i64, colour: Rgb) {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1.0) as i64;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            self.rect((x as i64, y as i64), (width, width), colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::theme::DEFAULT;

    #[test]
    fn faces_shade_from_light_to_dark() {
        let colour = (100, 120, 140);

        assert_eq!(light(colour), (144, 158, 172));
        assert_eq!(dark(colour), (70, 84, 98));
        assert_eq!(blend((0, 0, 0), (100, 200, 50), 5), (50, 100, 25));
    }

    #[test]
    fn cuboid_fills_the_pixels_whose_centres_its_faces_cover() {
        let mut image = RgbaImage::new(8, 16);
        let projection = Projection {
            origin: (0.0, 12.0),
            scale: Scale::ONE,
        };
        let mut r = Raster::new(&mut image, projection, DEFAULT);
        r.cuboid((0.0, 0.25), (0.0, 0.25), (0.0, 0.25), (100, 120, 140));

        assert_eq!(r.touched, Some((0, 9, 4, 15)));
        assert_eq!(image.get_pixel(0, 12).0, [100, 120, 140, 255]);
        assert_eq!(image.get_pixel(0, 9).0, [144, 158, 172, 255]);
    }

    #[test]
    fn an_upright_quad_fills_the_pixels_a_polygon_of_its_corners_fills() {
        let projection = Projection {
            origin: (0.3, 5.7),
            scale: Scale(20),
        };
        let spans = [(0.0, 1.0), (0.25, 0.5), (0.1, 0.9), (1.5, 3.0), (-1.0, 0.4)];
        for (x0, x1) in spans {
            for (z0, z1) in spans {
                let corners = [(x0, 1.0, z1), (x1, 1.0, z1), (x1, 1.0, z0), (x0, 1.0, z0)];
                let mut quad = RgbaImage::new(40, 40);
                let mut polygon = RgbaImage::new(40, 40);
                let points = corners.map(|p| projection.project(p));
                Raster::new(&mut quad, projection, DEFAULT).quad(corners, (9, 9, 9));
                Raster::new(&mut polygon, projection, DEFAULT).polygon(&points, (9, 9, 9));

                assert_eq!(quad, polygon, "{x0}..{x1} by {z0}..{z1}");
            }
        }
    }
}
