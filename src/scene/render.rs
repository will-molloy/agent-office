//! A room's picture: the layers its camera draws once, and a frame composed over them.
//!
//! The background holds the floor, the back wall and every piece of
//! furniture. Overlays hold the furniture that can stand in front of an
//! agent, so a frame draws agents and overlays in order of depth, nearest last.

use std::collections::HashMap;

use image::{Rgba, RgbaImage};

use crate::scene::avatar::draw::{Sprite, arrow, sprite};
use crate::scene::camera::{Camera, SUB};
use crate::scene::game_table::{self, GameTable, OnTable};
use crate::scene::glow::{self, Glow};
use crate::scene::layout::{Layout, Piece};
use crate::scene::props;
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::room_shell;
use crate::scene::tiers::{CROSSFADES, Crossfade};

/// A 4x4 ordered dither: each pixel's threshold out of 16.
const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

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
}

/// `layout`'s layers. Part way through a crossfade, the old background shows
/// through the new one with an ordered dither, less of it at each step.
pub fn layers(layout: &Layout, fade: Option<Crossfade>) -> Layers {
    let mut layers = draw(layout);
    if let Some(from) = fade {
        let camera = layout.camera;
        let old = Camera::new(camera.room, from.tier, from.width, from.height)
            .themed(camera.theme)
            .dressed(camera.holiday)
            .zoomed(camera.view);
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

/// How far forward `piece`'s front edge is, in sixteenths of a tile, which
/// orders it against the pieces and agents around it.
fn front_key(piece: &Piece) -> i32 {
    (piece.foot.y1 * 16.0).round() as i32
}

/// Draws `piece` as `camera`'s room has it, with what its holiday adds to it.
fn paint(r: &mut Raster, camera: &Camera, piece: &Piece) {
    props::draw(r, camera.room, piece);
    if let Some(dressing) = camera.holiday {
        (dressing.holiday.dress.on_piece)(r, piece);
    }
}

/// Draws the floor, the walls and every piece back to front, then cuts each
/// group of occluding pieces into an overlay that leaves out the pixels of
/// the pieces in front of it.
fn draw(layout: &Layout) -> Layers {
    let camera = &layout.camera;
    let (r, g, b) = camera.palette().outside;
    let mut background = RgbaImage::from_pixel(camera.width, camera.height, Rgba([r, g, b, 255]));
    let mut r = camera.raster(&mut background);
    room_shell::draw(&mut r, layout);
    let mut order: Vec<&Piece> = layout.pieces.iter().collect();
    order.sort_by(|a, b| a.foot.y1.total_cmp(&b.foot.y1));
    for piece in order {
        paint(&mut r, camera, piece);
    }

    // One overlay per front: every occluding piece with that front.
    let mut groups: Vec<(i32, Vec<&Piece>)> = Vec::new();
    for piece in layout.pieces.iter().filter(|p| p.occludes) {
        let key = front_key(piece);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, group)) => group.push(piece),
            None => groups.push((key, vec![piece])),
        }
    }
    groups.sort_by_key(|(key, _)| *key);
    let mut scratch = RgbaImage::new(camera.width, camera.height);
    let mut cover = RgbaImage::new(camera.width, camera.height);
    let mut overlays = Vec::new();
    for (key, group) in groups {
        let mut r = camera.raster(&mut scratch);
        group.iter().for_each(|p| paint(&mut r, camera, p));
        let Some((left, top, right, bottom)) = r.touched else {
            continue;
        };

        // The pieces in front of the group stay over it.
        let mut r = camera.raster(&mut cover);
        let nearer = layout.pieces.iter().filter(|p| front_key(p) > key);
        nearer.for_each(|p| paint(&mut r, camera, p));
        let covered = r.touched;
        if let Some((cl, ct, cr, cb)) = covered {
            for y in ct.max(top)..cb.min(bottom) {
                for x in cl.max(left)..cr.min(right) {
                    if cover.get_pixel(x as u32, y as u32).0[3] > 0 {
                        scratch.put_pixel(x as u32, y as u32, Rgba([0, 0, 0, 0]));
                    }
                }
            }
            for y in ct..cb {
                for x in cl..cr {
                    cover.put_pixel(x as u32, y as u32, Rgba([0, 0, 0, 0]));
                }
            }
        }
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
    Layers {
        background,
        overlays,
    }
}

/// `agents` drawn over `layers` in order of depth, each cut off at the floor's
/// front edge, `tables` showing their balls and `glows` on `beat`, with the
/// selected agent's arrow over everything.
pub fn compose(
    layers: &Layers,
    camera: &Camera,
    agents: &[Drawn],
    tables: &[(GameTable, Option<OnTable>)],
    (glows, beat): (&[Glow], u8),
) -> RgbaImage {
    enum Item<'a> {
        Overlay(&'a Overlay),
        Glow(&'a Glow),
        Table(&'a GameTable, OnTable),
        Agent(&'a Drawn<'a>),
    }

    // At the same depth, furniture goes behind its glows and the balls on it,
    // and all of them behind an agent.
    let overlays = layers
        .overlays
        .iter()
        .map(|o| (o.front, 0, Item::Overlay(o)));
    let glowing = glows.iter().map(|g| (g.front, 1, Item::Glow(g)));
    let tables = tables.iter().filter_map(|(t, on)| {
        let on = (*on)?;
        Some((t.front(), 1, Item::Table(t, on)))
    });
    let agents_drawn = agents.iter().map(|a| (a.y as f32 / SUB, 2, Item::Agent(a)));
    let mut items: Vec<(f32, u8, Item)> = overlays
        .chain(glowing)
        .chain(tables)
        .chain(agents_drawn)
        .collect();
    items.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut image = layers.background.clone();
    let edge = camera.front_edge();

    // Every glow of a kind shows the same picture on a beat.
    let mut pictures: HashMap<&glow::Kind, Sprite> = HashMap::new();
    for (.., item) in items {
        match item {
            Item::Glow(g) => {
                let sprite = pictures
                    .entry(g.kind)
                    .or_insert_with(|| g.kind.sprite(camera.palette(), camera.scale, beat));
                let at = camera.pixel_at(g.at);
                blit(&mut image, &sprite.image, sprite.at(at), edge);
            }
            Item::Overlay(o) => blit(&mut image, &o.image, (o.left, o.top), i64::MAX),
            Item::Table(t, on) => {
                let sprite = game_table::sprite(camera.palette(), camera.scale, on);
                let (x, y) = t.anchor();
                blit(
                    &mut image,
                    &sprite.image,
                    sprite.at(camera.pixel(x, y)),
                    edge,
                );
            }
            Item::Agent(agent) => {
                let sprite = sprite(camera.palette(), camera.scale, &agent.look);
                blit(
                    &mut image,
                    &sprite.image,
                    sprite.at(agent.feet(camera)),
                    edge,
                );
            }
        }
    }
    let marker = arrow(camera.palette(), camera.scale);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;

    #[test]
    fn a_glow_changes_each_beat_of_its_cycle_and_nothing_around_it() {
        let layout = Layout::new(Camera::new(Room::Idle, 2, 900, 600));
        let camera = &layout.camera;
        let layers = layers(&layout, None);
        let flame = Glow {
            kind: &glow::flame::KIND,
            at: (3.0, 0.0, 1.5),
            front: 0.0,
        };
        let composed = |glows: &[Glow], beat| compose(&layers, camera, &[], &[], (glows, beat));
        let bare = composed(&[], 0);
        let cycle = flame.kind.frames;
        let frames: Vec<RgbaImage> = (0..cycle).map(|b| composed(&[flame], b)).collect();

        assert_eq!(composed(&[flame], cycle), frames[0]);
        for (i, frame) in frames.iter().enumerate() {
            assert!(frames[..i].iter().all(|earlier| earlier != frame));
        }
        let (x, y) = camera.pixel_at(flame.at);
        let reach = 12 * i64::from(camera.scale.block());
        for frame in &frames {
            for (px, py, pixel) in frame.enumerate_pixels() {
                let (dx, dy) = (i64::from(px) - x, y - i64::from(py));
                let near = dx.abs() <= reach && (0..=reach).contains(&dy);
                assert!(near || pixel == bare.get_pixel(px, py), "({px}, {py})");
            }
        }
    }

    /// The pixels `pieces` draw, as an image the size of `camera`'s picture.
    fn drawn(camera: &Camera, pieces: &[&Piece]) -> RgbaImage {
        let mut image = RgbaImage::new(camera.width, camera.height);
        let mut r = camera.raster(&mut image);
        pieces
            .iter()
            .for_each(|p| props::draw(&mut r, camera.room, p));
        image
    }

    #[test]
    fn an_overlay_leaves_the_pixels_of_every_piece_in_front_of_it_to_the_background() {
        for room in Room::ALL {
            for (tier, (w, h)) in [(2, (900, 600)), (4, (900, 600)), (12, (600, 1200))] {
                let layout = Layout::new(Camera::new(room, tier, w, h));
                let camera = &layout.camera;
                for overlay in layers(&layout, None).overlays {
                    let nearer: Vec<&Piece> = layout
                        .pieces
                        .iter()
                        .filter(|p| (p.foot.y1 * 16.0).round() / 16.0 > overlay.front)
                        .collect();
                    let cover = drawn(camera, &nearer);
                    for (x, y, pixel) in overlay.image.enumerate_pixels() {
                        let (px, py) = (overlay.left + i64::from(x), overlay.top + i64::from(y));
                        let covered = cover.get_pixel(px as u32, py as u32).0[3] > 0;
                        assert!(
                            pixel.0[3] == 0 || !covered,
                            "{room:?} tier {tier}: overlay at front {} covers a nearer piece at ({px}, {py})",
                            overlay.front
                        );
                    }
                }
            }
        }
    }
}
