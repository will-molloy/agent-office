//! A room's picture: the layers its camera draws once, and a frame composed over them.
//!
//! The background holds the floor, the back wall and every piece of
//! furniture. Overlays hold the furniture that can stand in front of an
//! agent, so a frame draws agents and overlays in order of depth, nearest last.

use image::{Rgba, RgbaImage};

use crate::domain::room::{Department, Room};
use crate::scene::avatar::draw::{arrow, canvas, sprite};
use crate::scene::camera::{Camera, SLAB, SUB, WALL_Z};
use crate::scene::floor::Drawn;
use crate::scene::layout::idle::{CORNER_W, COUCH_D, COUCH_L};
use crate::scene::layout::{Furniture, Game, Layout, Piece};
use crate::scene::props;
use crate::scene::props::pool::{self, POOL_FRONT, RACK_HALF, RACK_UP};
use crate::scene::raster::{FRAME, GLASS, Raster, Rgb, blend, dark, light};
use crate::scene::tiers::{CROSSFADES, Crossfade};

const OUTSIDE: Rgb = (22, 20, 32);
pub const FLOOR: Rgb = (150, 132, 112);
const WALL: Rgb = (176, 180, 200);
const MAT: Rgb = (150, 60, 56);

/// A 4x4 ordered dither: each pixel's threshold out of 16.
const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The colour a room's floor leans towards.
fn accent(room: Room) -> Rgb {
    match room {
        Room::Department(Department::Research) => (80, 140, 230),
        Room::Department(Department::Design) => (240, 110, 190),
        Room::Department(Department::Dev) => (90, 200, 110),
        Room::Department(Department::Test) => (230, 200, 70),
        Room::Department(Department::Review) => (80, 200, 210),
        Room::Idle => (220, 140, 90),
    }
}

/// Furniture drawn again over the agents behind it, cut to its pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct Overlay {
    pub left: i64,
    pub top: i64,

    /// The front of its furniture, in tiles, to a sixteenth.
    pub front: f32,
    pub image: RgbaImage,
}

/// The parts of a picture that depend only on its camera and crossfade.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    pub background: RgbaImage,
    pub overlays: Vec<Overlay>,

    /// Each pool table's balls at rest, drawn over the overlays at their depth.
    pub tables: Vec<Overlay>,
}

/// `layout`'s layers. Part way through a crossfade, the old background shows
/// through the new one with an ordered dither, less of it at each step.
pub fn layers(layout: &Layout, fade: Option<Crossfade>) -> Layers {
    let mut layers = draw(layout);
    if let Some(from) = fade {
        let camera = layout.camera;
        let old = Camera::new(camera.room, from.tier, from.width, from.height);
        let old = draw(&Layout::new(old)).background;
        let keep =
            u32::from(CROSSFADES - from.step.min(CROSSFADES - 1)) * 16 / u32::from(CROSSFADES + 1);
        let s = camera.scale.block();
        for (x, y, pixel) in layers.background.enumerate_pixels_mut() {
            let shows = BAYER[((y / s) % 4) as usize][((x / s) % 4) as usize] < keep;
            if x < old.width() && y < old.height() && shows {
                *pixel = *old.get_pixel(x, y);
            }
        }
    }
    layers
}

fn draw(layout: &Layout) -> Layers {
    let camera = &layout.camera;
    let (r, g, b) = OUTSIDE;
    let mut background = RgbaImage::from_pixel(camera.width, camera.height, Rgba([r, g, b, 255]));
    let mut r = Raster::new(&mut background, camera.projection());
    floor(&mut r, layout);
    let mut order: Vec<&Piece> = layout.pieces.iter().collect();
    order.sort_by(|a, b| a.foot.y1.total_cmp(&b.foot.y1));
    for piece in order {
        props::draw(&mut r, camera.room, piece);
    }

    // One overlay per front: every occluding piece with that front.
    let mut groups: Vec<(i32, Vec<&Piece>)> = Vec::new();
    for piece in layout.pieces.iter().filter(|p| p.occludes) {
        let key = (piece.foot.y1 * 16.0).round() as i32;
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, group)) => group.push(piece),
            None => groups.push((key, vec![piece])),
        }
    }
    groups.sort_by_key(|(key, _)| *key);
    let mut scratch = RgbaImage::new(camera.width, camera.height);
    let mut overlays = Vec::new();
    for (key, group) in groups {
        let mut r = Raster::new(&mut scratch, camera.projection());
        group
            .iter()
            .for_each(|p| props::draw(&mut r, camera.room, p));
        let Some((left, top, right, bottom)) = r.touched else {
            continue;
        };
        let (w, h) = ((right - left) as u32, (bottom - top) as u32);
        let crop = image::imageops::crop_imm(&scratch, left as u32, top as u32, w, h);
        let image = crop.to_image();
        for y in top..bottom {
            for x in left..right {
                scratch.put_pixel(x as u32, y as u32, Rgba([0, 0, 0, 0]));
            }
        }
        let front = key as f32 / 16.0;
        overlays.push(Overlay {
            left,
            top,
            front,
            image,
        });
    }
    let tables = layout.pieces.iter().filter_map(|piece| {
        let Furniture::Table(Game::Pool) = piece.furniture else {
            return None;
        };
        let foot = piece.foot;
        let (x, y) = (foot.x1 - POOL_FRONT.0, foot.y1 + POOL_FRONT.1);
        let balls = canvas(camera.scale, (RACK_HALF, RACK_UP, 0.0), pool::balls);
        let (left, top) = balls.at(camera.pixel(x, y));
        let front = (foot.y1 * 16.0).round() / 16.0;
        let image = balls.image;
        Some(Overlay {
            left,
            top,
            front,
            image,
        })
    });
    Layers {
        background,
        overlays,
        tables: tables.collect(),
    }
}

/// The checkered floor and its front slab, then the back wall with its windows.
fn floor(r: &mut Raster, layout: &Layout) {
    let camera = layout.camera;
    let (w, d) = (camera.floor_w, camera.depth);
    let base = blend(FLOOR, accent(camera.room), 3);
    for ty in 0..d.ceil() as u32 {
        for tx in 0..w.ceil() as u32 {
            let colour = match (tx + ty) % 2 {
                0 => base,
                _ => blend(base, (255, 255, 255), 1),
            };
            let (x, y) = (tx as f32, ty as f32);
            r.flat((x, (x + 1.0).min(w)), (y, (y + 1.0).min(d)), 0.0, colour);
        }
    }
    for &(x, y) in &layout.rugs {
        let xs = (x + 0.15 + COUCH_D + 0.1, x + CORNER_W - 0.25 - COUCH_D);
        let ys = (y + 0.15, y + COUCH_L - 0.15);
        r.flat(xs, ys, 0.0, blend(accent(Room::Idle), MAT, 4));
    }
    r.on_front(d, (0.0, w), (-SLAB, 0.0), dark(FLOOR));
    r.on_front(0.0, (0.0, w), (0.0, WALL_Z), WALL);
    r.flat((0.0, w), (-0.15, 0.0), WALL_Z, light(WALL));
    for &x in &layout.windows {
        r.on_front(0.0, (x - 0.06, x + 1.66), (1.2, 2.0), FRAME);
        r.on_front(0.0, (x, x + 1.6), (1.26, 1.94), GLASS);
        r.on_front(0.0, (x + 0.77, x + 0.83), (1.26, 1.94), FRAME);
        r.on_front(0.0, (x + 0.15, x + 0.4), (1.6, 1.88), light(GLASS));
    }
    r.on_front(0.0, (0.0, w), (0.0, 0.1), dark(WALL));
}

/// `agents` drawn over `layers` in order of depth, each cut off at the floor's
/// front edge, with the selected agent's arrow over everything.
pub fn compose(layers: &Layers, camera: &Camera, agents: &[Drawn]) -> RgbaImage {
    enum Item<'a> {
        Overlay(&'a Overlay),
        Table(&'a Overlay),
        Agent(&'a Drawn<'a>),
    }

    // At the same depth, furniture goes behind the balls on it, and both behind an agent.
    let overlays = layers
        .overlays
        .iter()
        .map(|o| (o.front, 0, Item::Overlay(o)));
    let tables = layers.tables.iter().map(|t| (t.front, 1, Item::Table(t)));
    let agents_drawn = agents.iter().map(|a| (a.y as f32 / SUB, 2, Item::Agent(a)));
    let mut items: Vec<(f32, u8, Item)> = overlays.chain(tables).chain(agents_drawn).collect();
    items.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut image = layers.background.clone();
    let edge = camera.front_edge();
    for (.., item) in items {
        match item {
            Item::Overlay(o) => blit(&mut image, &o.image, (o.left, o.top), i64::MAX),
            Item::Table(t) => blit(&mut image, &t.image, (t.left, t.top), edge),
            Item::Agent(agent) => {
                let sprite = sprite(camera.scale, &agent.look);
                blit(
                    &mut image,
                    &sprite.image,
                    sprite.at(agent.feet(camera)),
                    edge,
                );
            }
        }
    }
    let marker = arrow(camera.scale);
    for agent in agents.iter().filter(|a| a.look.selected) {
        blit(
            &mut image,
            &marker.image,
            marker.at(agent.feet(camera)),
            edge,
        );
    }
    image
}

/// Copies the opaque pixels of `from` onto `to` with its top-left corner at
/// `(x, y)`, in the rows above `bottom`.
fn blit(to: &mut RgbaImage, from: &RgbaImage, (x, y): (i64, i64), bottom: i64) {
    let (w, h) = (i64::from(to.width()), i64::from(to.height()).min(bottom));
    for (fx, fy, pixel) in from.enumerate_pixels() {
        let (px, py) = (x + i64::from(fx), y + i64::from(fy));
        if pixel.0[3] > 0 && px >= 0 && py >= 0 && px < w && py < h {
            to.put_pixel(px as u32, py as u32, *pixel);
        }
    }
}
