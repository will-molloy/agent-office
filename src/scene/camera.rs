//! One room's camera: the scale and floor that show its tier in its panel.
//!
//! A room is a floor of tiles seen from the front and above, under a tall
//! back wall. The camera picks the largest scale, in quarter steps, at which
//! the tier's least floor fits the panel, then widens and deepens the floor
//! to fill it, so a room's picture changes only when its tier or panel does.

use image::RgbaImage;

use crate::domain::room::Room;
use crate::scene::avatar::draw::SPRITE_UP;
use crate::scene::growth::{Grid, Growth, back, grid_size, inset, least_floor, places};
use crate::scene::holiday::Dressing;
use crate::scene::palette::Palette;
use crate::scene::raster::{P3, Projection, Raster};
use crate::scene::theme::{self, Theme};
use crate::scene::view::View;

/// A tile's size in pixels at scale 1: across, front to back, and per tile of height.
pub const TILE_W: f32 = 16.0;
pub const TILE_D: f32 = 12.0;
pub const TILE_Z: f32 = 12.0;

/// Positions on the floor are kept in 64ths of a tile, so frames compare and hash.
pub const SUB: f32 = 64.0;

/// The back wall's height, and the floor slab's depth below the floor, in tiles.
pub const WALL_Z: f32 = 2.2;
pub const SLAB: f32 = 0.25;

/// How far in from the front edge walkers come in and leave, and how far
/// below it, past their sprite, they wait out of sight, in tiles.
const ENTRY: f32 = 0.3;
const OFFSTAGE_MARGIN: f32 = 0.25;

/// How big an art pixel is on screen, in sixteenths of a screen pixel.
///
/// From 1 up it goes in quarter steps, so a tile is a whole number of pixels
/// across and front to back. Below 1 it is only for rooms too crowded for
/// their panel, so they shrink instead of going blank.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Scale(pub u16);

impl Scale {
    pub const ONE: Scale = Scale(16);

    /// Screen pixels per art pixel.
    pub fn px(self) -> f32 {
        f32::from(self.0) / 16.0
    }

    /// The block size for dithering at this scale, in whole screen pixels.
    pub fn block(self) -> u32 {
        (self.px().round() as u32).max(1)
    }
}

/// Every scale tried, largest first: quarter steps from 8 down to 1, then sixteenths.
fn scales() -> impl Iterator<Item = Scale> {
    let quarter = Scale::ONE.0 / 4;
    let quarters = (4..=8 * Scale::ONE.0 / quarter)
        .rev()
        .map(move |n| n * quarter);
    quarters.chain((1..Scale::ONE.0).rev()).map(Scale)
}

/// The picture's margins at `scale` above the floor, for the back wall, and below it, in pixels.
fn margins(scale: Scale) -> (f32, f32) {
    let s = scale.px();
    (WALL_Z * TILE_Z * s + 2.0 * s, SLAB * TILE_Z * s + 2.0 * s)
}

/// A floor `w` by `d` tiles as a picture at `scale`, in pixels.
pub fn pixels_at(w: f32, d: f32, scale: Scale) -> (f32, f32) {
    let s = scale.px();
    let (top, bottom) = margins(scale);
    (w * TILE_W * s, d * TILE_D * s + top + bottom)
}

/// Rounds a distance to a whole number of `SUB`ths of a tile.
pub fn snap(v: f32) -> f32 {
    (v * SUB).round() / SUB
}

/// One room's camera: its tier, scale and floor in a panel `width` by `height` pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub room: Room,
    pub tier: usize,
    pub scale: Scale,

    /// The scale that fits the tier's least floor in the panel, which `scale`
    /// is when not zoomed.
    fit: Scale,
    pub view: View,

    /// The look the room is drawn in.
    pub theme: &'static Theme,

    /// The holiday the room is dressed for, over its theme.
    pub holiday: Option<Dressing>,
    pub width: u32,
    pub height: u32,

    /// The floor's width and depth, in tiles.
    pub floor_w: f32,
    pub depth: f32,

    /// Where the grid starts across and down the floor, in tiles, so it sits
    /// in the middle of the floor below the back wall.
    pub left: f32,
    pub top: f32,
    pub grid: Grid,

    /// Where floor corner `(0, 0)` lands, in pixels.
    origin: (f32, f32),
}

impl Camera {
    /// `room` at the tier with a place for each of `tier` agents, in a panel
    /// `width` by `height` pixels. A tier too large for the panel even at the
    /// least scale gives way to the largest that fits, so the picture never
    /// spills out of its panel.
    pub fn new(room: Room, tier: usize, width: u32, height: u32) -> Camera {
        let growth = Growth::new(room, width, height);
        let wanted = growth.tier_for(tier);
        let fits = |(w, d): (f32, f32), scale: Scale| {
            let (x, y) = pixels_at(w, d, scale);
            x <= width as f32 && y <= height as f32
        };
        let grid = growth
            .grids()
            .take_while(|&grid| {
                grid == Grid::ONE
                    || places(room, grid) <= wanted && fits(least_floor(room, grid), Scale(1))
            })
            .last()
            .expect("the least grid always fits");
        let (least_w, least_d) = least_floor(room, grid);
        let scale = scales()
            .find(|&s| fits((least_w, least_d), s))
            .unwrap_or(Scale(1));
        let s = scale.px();
        let (top, bottom) = margins(scale);
        let floor_w = (width as f32 / (TILE_W * s)).max(least_w);
        let depth = ((height as f32 - top - bottom) / (TILE_D * s)).max(least_d);
        let (w, d) = grid_size(room, grid);
        Camera {
            room,
            tier: places(room, grid),
            scale,
            fit: scale,
            view: View::FIT,
            theme: theme::DEFAULT,
            holiday: None,
            width,
            height,
            floor_w,
            depth,
            left: snap((floor_w - w) / 2.0 + inset(room)) - inset(room),
            top: back(room) + snap((depth - back(room) - d) / 2.0),
            grid,
            origin: (0.0, top.round()),
        }
    }

    /// This camera magnified to `view`, over the same floor and grid, so
    /// every tile position means what it did.
    ///
    /// The picture, which is the floor with the back wall above and the slab
    /// below it, is placed by the view's pan and held to cover the panel, so
    /// the view never passes the picture's edges. Zoomed in, the places
    /// outside the panel are cut off. At `View::FIT` it is the camera as
    /// `Camera::new` made it.
    pub fn zoomed(self, view: View) -> Camera {
        let scale = view.zoom.scale(self.fit);
        let s = scale.px();
        let (top, bottom) = margins(scale);
        let content_w = self.floor_w * TILE_W * s;
        let content_h = self.depth * TILE_D * s + top + bottom;
        let place = |thousandths: i32, panel: u32, content: f32| {
            let most = (content - panel as f32).floor().max(0.0);
            (thousandths as f32 * panel as f32 / 1000.0)
                .round()
                .clamp(-most, 0.0)
        };
        let (x, y) = (
            place(view.pan.x, self.width, content_w),
            place(view.pan.y, self.height, content_h),
        );
        Camera {
            scale,
            view,
            origin: (x, top.round() + y),
            ..self
        }
    }

    /// This camera drawing in `theme`, over the same floor, grid and view.
    pub fn themed(self, theme: &'static Theme) -> Camera {
        Camera { theme, ..self }
    }

    /// This camera dressed for `holiday`, over the same floor, grid and view.
    pub fn dressed(self, holiday: Option<Dressing>) -> Camera {
        Camera { holiday, ..self }
    }

    /// Whether a panel `width` by `height` pixels shows a desk pair at full size.
    pub fn fits(width: u32, height: u32) -> bool {
        let dev = Room::Department(crate::domain::room::Department::Dev);
        let (w, d) = least_floor(dev, Grid::ONE);
        let (x, y) = pixels_at(w, d, Scale::ONE);
        x <= width as f32 && y <= height as f32
    }

    pub fn projection(&self) -> Projection {
        Projection {
            origin: self.origin,
            scale: self.scale,
        }
    }

    /// The colours the room is drawn in: its theme's, unless its holiday
    /// recolours them.
    pub fn palette(&self) -> &'static Palette {
        match self.holiday {
            Some(dressing) => (dressing.holiday.dress.palette)(self.theme),
            None => &self.theme.palette,
        }
    }

    /// `image` to draw on through this camera, in its palette.
    pub fn raster<'a>(&self, image: &'a mut RgbaImage) -> Raster<'a> {
        Raster::new(image, self.projection(), self.palette())
    }

    /// Where a point on the floor lands, rounded to a pixel.
    pub fn pixel(&self, x: f32, y: f32) -> (i64, i64) {
        self.pixel_at((x, y, 0.0))
    }

    /// Where a point `z` tiles above the floor lands, rounded to a pixel.
    pub fn pixel_at(&self, point: P3) -> (i64, i64) {
        let (px, py) = self.projection().project(point);
        (px.round() as i64, py.round() as i64)
    }

    /// The first pixel row of the slab below the floor's tiles. Agents are cut off there.
    pub fn front_edge(&self) -> i64 {
        // A row is slab when its pixel centre is on or below the edge.
        let (_, y) = self.projection().project((0.0, self.depth, 0.0));
        (y - 0.5).ceil() as i64
    }

    /// How far front to back walkers come in and leave by.
    pub fn door_depth(&self) -> f32 {
        self.depth - ENTRY
    }

    /// How far front to back a walker stands, below the front edge, for its
    /// whole sprite to be cut off there.
    pub fn offstage(&self) -> f32 {
        let s = self.scale.px();
        let up = (SPRITE_UP * TILE_Z * s).ceil();
        self.depth + up / (TILE_D * s) + OFFSTAGE_MARGIN
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;
    use crate::scene::view::Pan;
    use crate::scene::zoom::Zoom;

    #[test]
    fn scales_go_in_quarter_steps_down_to_one_then_in_sixteenths() {
        let all: Vec<u16> = scales().map(|s| s.0).collect();

        assert_eq!(all[..3], [128, 124, 120]);
        assert_eq!(all[28..31], [16, 15, 14]);
        assert_eq!(all.len(), 44);
    }

    #[test]
    fn new_picks_the_largest_scale_and_centres_the_grid_on_a_floor_that_fills_the_panel() {
        let camera = Camera::new(Room::Department(Department::Dev), 3, 592, 288);

        assert_eq!((camera.tier, camera.grid), (4, Grid { cols: 2, rows: 1 }));
        assert_eq!(camera.scale, Scale(48));
        assert_eq!((camera.floor_w, camera.depth), (12.333333, 5.216666));
        assert_eq!((camera.left, camera.top), (2.61875, 1.828125));
        assert_eq!(camera.front_edge(), 273);
    }

    fn view(levels: u8, (x, y): (i32, i32)) -> View {
        let zoom = (0..levels).fold(Zoom::FIT, |zoom, _| zoom.deeper());
        View {
            zoom,
            pan: Pan { x, y },
        }
    }

    #[test]
    fn zoomed_keeps_the_floor_and_shows_the_picture_from_the_pan() {
        let room = Room::Department(Department::Dev);
        let fit = Camera::new(room, 3, 592, 288);
        let top_left = fit.zoomed(view(2, (0, 0)));

        assert_eq!(fit.zoomed(View::FIT), fit);
        assert_eq!(top_left.scale, Scale(96));
        assert_eq!(
            (
                top_left.floor_w,
                top_left.depth,
                top_left.left,
                top_left.top
            ),
            (fit.floor_w, fit.depth, fit.left, fit.top)
        );

        // The back wall's top is the picture's top, 170 pixels above the floor.
        assert_eq!(top_left.pixel(0.0, 0.0), (0, 170));
        assert_eq!(top_left.front_edge(), 546);
    }

    #[test]
    fn zoomed_holds_the_picture_over_the_panel_at_every_pan() {
        let room = Room::Department(Department::Dev);
        let fit = Camera::new(room, 3, 592, 288);
        let far = fit.zoomed(view(2, (-1000, -1000)));
        let over = fit.zoomed(view(2, (-5000, 300)));

        assert_eq!(far.pixel(0.0, 0.0), (-592, -118));
        assert_eq!(far.pixel(far.floor_w, far.depth), (592, 258));
        assert_eq!(over.pixel(0.0, 0.0), (-592, 170));
    }

    #[test]
    fn zoomed_never_shows_past_the_picture_even_at_the_deepest_zoom() {
        let room = Room::Idle;
        let camera = Camera::new(room, 500, 592, 288).zoomed(view(4, (-9000, -9000)));
        let (_, front) = camera.pixel(camera.floor_w, camera.depth);

        assert_eq!(camera.scale, Scale(16));
        assert_eq!(camera.pixel(camera.floor_w, 0.0).0, 593);
        assert_eq!(front, 283);
    }

    #[test]
    fn new_zooms_out_below_one_for_a_crowded_room() {
        let camera = Camera::new(Room::Idle, 500, 592, 288);

        assert_eq!(
            (camera.tier, camera.grid),
            (508, Grid { cols: 18, rows: 14 })
        );
        assert_eq!(camera.scale, Scale(6));
    }
}
