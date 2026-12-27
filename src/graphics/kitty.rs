//! The Kitty protocol: images sent once, then placed, moved and removed.
//!
//! A room's background and overlays are sent once per floor. Each distinct
//! sprite is sent once and placed in any room. One too tall for its room's
//! picture is sent as the part that shows, and freed once it no longer does.
//! Each frame places every image at its cell, pixel offset and depth, and
//! writes only placements that changed. Output comes in a fixed order, so
//! equal frames write equal bytes.
//!
//! It's hand-rolled to keep animation cheap, since `ratatui-image` resends
//! the whole picture on every change and can't move a placement.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;

use base64::prelude::{BASE64_STANDARD, Engine};
use image::DynamicImage;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use ratatui::layout::{Rect, Size};

use crate::domain::room::Room;
use crate::graphics::FloorKey;
use crate::scene::avatar::draw::{Look, SPRITE_UP, Window, arrow, sprite};
use crate::scene::camera::{Camera, SUB, Scale, TILE_Z};
use crate::scene::game_table::{self, OnTable};
use crate::scene::render::{self, Overlay};
use crate::scene::room_frame::RoomFrame;

/// Sprites kept, and their pixels, before everything is sent again from
/// scratch. The pixels take 4 bytes each in the terminal, and Kitty keeps
/// 320 MB of images.
const MAX_SPRITES: usize = 2000;
const MAX_SPRITE_PIXELS: u64 = 32_000_000;

/// Image and placement ids start here, away from small ids other programs may use.
const FIRST_ID: u32 = 0x00A0_0000;

/// What a sprite shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum SpriteKind {
    Avatar(Look),
    Table(OnTable),
    Arrow,
}

/// Something placed in a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Background,
    Overlay(usize),
    Table(usize),
    Agent(u64),
    Arrow(u64),
}

type Slot = (Room, Part);

/// What a sent sprite was drawn for. `cut` is the room and window it was cut
/// to, or `None` for a whole sprite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SpriteKey {
    kind: SpriteKind,
    scale: Scale,
    cut: Option<(Room, Window)>,
}

/// A sent sprite: its image id, its anchor at the feet, and its size in pixels.
#[derive(Clone, Copy)]
struct Sent {
    image: u32,
    anchor: (i64, i64),
    size: (u32, u32),
}

/// One image placed: its cell, its pixel offset in the cell, its depth, and
/// the part of it shown as `(x, y, width, height)` when not all of it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placed {
    image: u32,
    placement: u32,
    cell: (u16, u16),
    offset: (u32, u32),
    z: i32,
    crop: Option<(u32, u32, u32, u32)>,
}

/// An overlay as sent: its image id, top-left corner, front and size.
type Layer = (u32, (i64, i64), f32, (u32, u32));

/// A room's floor as sent: what it was drawn for, its background, its
/// overlays.
struct Floor {
    key: FloorKey,
    background: u32,
    overlays: Vec<Layer>,
}

#[derive(Default)]
pub struct Kitty {
    /// The screen size in cells the images were placed on.
    pub screen: Option<Size>,
    floors: [Option<Floor>; Room::ALL.len()],
    sprites: HashMap<SpriteKey, Sent>,
    placed: BTreeMap<Slot, Placed>,
    last_id: u32,
}

impl Kitty {
    fn id(&mut self) -> u32 {
        self.last_id = self.last_id.max(FIRST_ID) + 1;
        self.last_id
    }

    /// Frees every image sent, so the next frame starts again.
    pub fn reset(&mut self, out: &mut Vec<u8>) {
        let mut images: Vec<u32> = self.sprites.values().map(|s| s.image).collect();
        for floor in self.floors.iter_mut().filter_map(Option::take) {
            images.push(floor.background);
            images.extend(floor.overlays.iter().map(|o| o.0));
        }
        images.sort_unstable();
        images.iter().for_each(|&id| delete_image(out, id));
        self.sprites.clear();
        self.placed.clear();
    }

    /// Removes every placement, keeping the images.
    pub fn hide(&mut self, out: &mut Vec<u8>) {
        for (_, placed) in std::mem::take(&mut self.placed) {
            delete_placement(out, placed.image, placed.placement);
        }
    }

    /// Places `room`'s `frame` in `area`, in cells `font` pixels big.
    pub fn draw(
        &mut self,
        out: &mut Vec<u8>,
        (area, font): (Rect, (u16, u16)),
        room: Room,
        frame: &RoomFrame,
    ) {
        let camera = frame.layout.camera;
        let pixels = |sent: &Sent| u64::from(sent.size.0) * u64::from(sent.size.1);
        let kept: u64 = self.sprites.values().map(pixels).sum();
        if self.sprites.len() > MAX_SPRITES || kept > MAX_SPRITE_PIXELS {
            self.reset(out);
        }
        let key = (camera, frame.fade);
        if self.floors[room.index()]
            .as_ref()
            .is_none_or(|f| f.key != key)
        {
            self.send_floor(out, room, frame);
        }

        // Each image with its top-left corner, its depth, and a sprite's size, so it can be cut.
        let floor = self.floors[room.index()].as_ref().expect("just sent");
        let mut wanted = vec![((room, Part::Background), floor.background, (0, 0), 0, None)];
        for (i, &(image, corner, front, _)) in floor.overlays.iter().enumerate() {
            wanted.push((
                (room, Part::Overlay(i)),
                image,
                corner,
                depth(front, 0),
                None,
            ));
        }
        let mut stand = |kind: SpriteKind, part: Part, (x, y): (i64, i64), z: i32| {
            if let Some(sent) = self.sprite(out, &camera, kind, (x, y)) {
                let corner = (x - sent.anchor.0, y - sent.anchor.1);
                wanted.push(((room, part), sent.image, corner, z, Some(sent.size)));
            }
        };
        for (i, (table, on)) in frame.tables.iter().enumerate() {
            let Some(on) = *on else {
                continue;
            };
            let at = camera.pixel(table.anchor().0, table.anchor().1);
            let z = depth(table.front(), 1);
            stand(SpriteKind::Table(on), Part::Table(i), at, z);
        }
        for agent in &frame.agents {
            let feet = agent.feet(&camera);
            let z = depth(agent.y as f32 / SUB, 2);
            stand(
                SpriteKind::Avatar(agent.look),
                Part::Agent(agent.id),
                feet,
                z,
            );
            if agent.look.selected {
                stand(SpriteKind::Arrow, Part::Arrow(agent.id), feet, i32::MAX / 2);
            }
        }

        // A placement is not clipped, so a sprite shows only its part above the
        // floor's front edge, and one wholly below it is left out.
        let edge = camera.front_edge().clamp(0, i64::from(camera.height)) as u32;
        let mut seen = Vec::new();
        for (slot, image, (left, top), z, size) in wanted {
            let crop = match size {
                Some(size) => match visible((left, top), size, (camera.width, edge)) {
                    Some(crop) => crop,
                    None => continue,
                },
                None => None,
            };
            seen.push(slot);
            let (px, py) = (left.max(0) as u32, top.max(0) as u32);
            let (fw, fh) = (u32::from(font.0), u32::from(font.1));
            let column = (px / fw).min(u32::from(area.width.saturating_sub(1))) as u16;
            let row = (py / fh).min(u32::from(area.height.saturating_sub(1))) as u16;
            let offset = (px - u32::from(column) * fw, py - u32::from(row) * fh);
            let old = self.placed.get(&slot).copied();
            let placement = match old {
                Some(old) if old.image == image => old.placement,
                Some(old) => {
                    delete_placement(out, old.image, old.placement);
                    old.placement
                }
                None => self.id(),
            };
            let cell = (area.x + column, area.y + row);
            let new = Placed {
                image,
                placement,
                cell,
                offset,
                z,
                crop,
            };
            if old != Some(new) {
                place(out, &new);
                self.placed.insert(slot, new);
            }
        }
        self.placed.retain(|slot, old| {
            let keep = slot.0 != room || seen.contains(slot);
            if !keep {
                delete_placement(out, old.image, old.placement);
            }
            keep
        });
        self.free_cut_sprites(out, room);
    }

    /// Frees `room`'s cut sprites that are no longer placed, since each fits
    /// only one spot.
    fn free_cut_sprites(&mut self, out: &mut Vec<u8>, room: Room) {
        let placed: HashSet<u32> = self.placed.values().map(|p| p.image).collect();
        let mut freed = Vec::new();
        self.sprites.retain(|key, sent| {
            let cut_here = key.cut.is_some_and(|(r, _)| r == room);
            let keep = !cut_here || placed.contains(&sent.image);
            if !keep {
                freed.push(sent.image);
            }
            keep
        });
        freed.sort_unstable();
        freed.iter().for_each(|&id| delete_image(out, id));
    }

    /// Sends `room`'s floor for `frame`, freeing the one it replaces.
    fn send_floor(&mut self, out: &mut Vec<u8>, room: Room, frame: &RoomFrame) {
        // Placements of a deleted image go with it.
        if let Some(old) = self.floors[room.index()].take() {
            delete_image(out, old.background);
            old.overlays.iter().for_each(|o| delete_image(out, o.0));
        }
        let floor =
            |&(r, part): &Slot| r == room && matches!(part, Part::Background | Part::Overlay(_));
        self.placed.retain(|slot, _| !floor(slot));
        let layers = render::layers(frame.layout, frame.fade);
        let background = self.id();
        transmit(out, background, layers.background);
        let mut send = |sent: Vec<Overlay>| -> Vec<Layer> {
            let sent = sent.into_iter().map(|o| {
                let (id, size) = (self.id(), o.image.dimensions());
                transmit(out, id, o.image);
                (id, (o.left, o.top), o.front, size)
            });
            sent.collect()
        };
        let overlays = send(layers.overlays);
        let key = (frame.layout.camera, frame.fade);
        self.floors[room.index()] = Some(Floor {
            key,
            background,
            overlays,
        });
    }

    /// The sprite of `kind` with its anchor at `at` in `camera`'s picture, as
    /// sent, sending it first if it is new. `None` when it is cut and none of
    /// it shows.
    fn sprite(
        &mut self,
        out: &mut Vec<u8>,
        camera: &Camera,
        kind: SpriteKind,
        at: (i64, i64),
    ) -> Option<Sent> {
        let scale = camera.scale;
        let tall = SPRITE_UP * TILE_Z * scale.px() > camera.height as f32;
        let cut = tall.then(|| (camera.room, Window::of(camera, at)));
        let key = SpriteKey { kind, scale, cut };
        if let Some(&kept) = self.sprites.get(&key) {
            return Some(kept);
        }
        let window = cut.map_or(Window::ALL, |(_, window)| window);
        let sprite = match kind {
            SpriteKind::Avatar(look) => sprite(scale, &look, window),
            SpriteKind::Table(on) => game_table::sprite(scale, on, window),
            SpriteKind::Arrow => arrow(scale, window),
        };
        if sprite.image.is_empty() {
            return None;
        }
        let image = self.id();
        let sent = Sent {
            image,
            anchor: sprite.anchor,
            size: sprite.image.dimensions(),
        };
        transmit(out, image, sprite.image);
        self.sprites.insert(key, sent);
        Some(sent)
    }
}

/// The part of a `size` image at `corner` inside a `picture` sized area, as
/// `(x, y, width, height)` within the image: `Some(None)` when all of it is
/// inside, and `None` when none of it is.
fn visible(
    (left, top): (i64, i64),
    (w, h): (u32, u32),
    (width, height): (u32, u32),
) -> Option<Option<(u32, u32, u32, u32)>> {
    let (x0, y0) = (left.max(0), top.max(0));
    let x1 = (left + i64::from(w)).min(i64::from(width));
    let y1 = (top + i64::from(h)).min(i64::from(height));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let [x, y, w_shown, h_shown] = [x0 - left, y0 - top, x1 - x0, y1 - y0].map(|v| v as u32);
    let crop = (x, y, w_shown, h_shown);
    Some((crop != (0, 0, w, h)).then_some(crop))
}

/// The z-index for something at `front` tiles. `tie` orders things at the same depth.
fn depth(front: f32, tie: i32) -> i32 {
    1 + (front.max(0.0) * 64.0) as i32 * 4 + tie
}

/// Sends an image as PNG, without showing it.
fn transmit(out: &mut Vec<u8>, id: u32, image: image::RgbaImage) {
    let mut png = Vec::new();
    let encoder = PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Sub);
    let encoded = DynamicImage::ImageRgba8(image).write_with_encoder(encoder);
    if encoded.is_err() {
        return;
    }
    let data = BASE64_STANDARD.encode(png);
    let chunks: Vec<&[u8]> = data.as_bytes().chunks(4096).collect();
    for (i, chunk) in chunks.iter().enumerate() {
        let more = u8::from(i + 1 < chunks.len());
        match i {
            0 => write!(out, "\x1b_Ga=t,f=100,i={id},q=2,m={more};"),
            _ => write!(out, "\x1b_Gm={more};"),
        }
        .ok();
        out.extend_from_slice(chunk);
        out.extend_from_slice(b"\x1b\\");
    }
}

/// Places an image, or the part of it in `crop`, at a cell, offset by pixels
/// within it, without moving the cursor.
fn place(out: &mut Vec<u8>, p: &Placed) {
    let ((column, row), (x, y)) = ((p.cell.0 + 1, p.cell.1 + 1), p.offset);
    let (image, placement, z) = (p.image, p.placement, p.z);
    write!(out, "\x1b[{row};{column}H").ok();
    write!(
        out,
        "\x1b_Ga=p,i={image},p={placement},X={x},Y={y},z={z},C=1,q=2"
    )
    .ok();
    if let Some((x, y, w, h)) = p.crop {
        write!(out, ",x={x},y={y},w={w},h={h}").ok();
    }
    out.extend_from_slice(b"\x1b\\");
}

fn delete_placement(out: &mut Vec<u8>, image: u32, placement: u32) {
    write!(out, "\x1b_Ga=d,d=i,i={image},p={placement},q=2\x1b\\").ok();
}

fn delete_image(out: &mut Vec<u8>, image: u32) {
    write!(out, "\x1b_Ga=d,d=I,i={image},q=2\x1b\\").ok();
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::domain::room::Department;
    use crate::scene::anchor::Anchor;
    use crate::scene::avatar::draw::{Colours, Pose};
    use crate::scene::layout::{Facing, Layout};
    use crate::scene::room_frame::Drawn;
    use crate::scene::view::View;
    use crate::scene::zoom::Zoom;

    fn text(out: &mut Vec<u8>) -> String {
        String::from_utf8_lossy(&std::mem::take(out)).into_owned()
    }

    #[test]
    fn a_frame_sends_each_image_once_moves_what_moved_and_resends_after_a_reset() {
        let room = Room::Department(Department::Dev);
        let layout = Layout::new(Camera::new(room, 2, 600, 300));
        let look = Look {
            colours: Colours::of(1, false),
            pose: Pose::Desk,
            facing: Facing::Down,
            frame: 0,
            selected: false,
            drink: None,
            act: None,
        };
        let frame = |x| RoomFrame {
            layout: &layout,
            fade: None,
            count: 1,
            more: 0,
            agents: vec![Drawn {
                path: Path::new("/a"),
                id: 7,
                look,
                x,
                y: 150,
                pool: None,
            }],
            tables: Vec::new(),
        };
        let (mut kitty, mut out) = (Kitty::default(), Vec::new());
        let area = (Rect::new(2, 3, 60, 15), (10, 20));

        kitty.draw(&mut out, area, room, &frame(400));
        let first = text(&mut out);
        kitty.draw(&mut out, area, room, &frame(400));
        let same = text(&mut out);
        kitty.draw(&mut out, area, room, &frame(464));
        let moved = text(&mut out);
        kitty.reset(&mut out);
        kitty.draw(&mut out, area, room, &frame(464));
        let again = text(&mut out);

        let sent = |text: &str| (text.matches("a=t,").count(), text.matches("a=p,").count());

        // The background, an overlay for the big screen, each desk and the front chair, and the agent.
        assert_eq!(sent(&first), (6, 6));
        assert_eq!(same, "");
        assert_eq!(sent(&moved), (0, 1));
        assert_eq!(sent(&again), sent(&first));
    }

    #[test]
    fn a_sprite_taller_than_the_picture_is_sent_cut_and_freed_once_it_moves() {
        let room = Room::Department(Department::Dev);
        let whole = Layout::new(Camera::new(room, 2, 600, 300));
        let place = whole.places[0];
        let share = |v: i64, of: u32| (v * 1000 / i64::from(of)) as u16;
        let (x, y) = whole.camera.pixel(place.x, place.y);
        let at = Anchor {
            x: share(x, 600),
            y: share(y, 300),
        };
        let layout = whole.zoomed(View::FIT.zoomed(Zoom::MAX, at));
        let (x, y) = ((place.x * SUB) as i32, (place.y * SUB) as i32);
        let look = Look {
            colours: Colours::of(1, false),
            pose: Pose::Stand,
            facing: Facing::Down,
            frame: 0,
            selected: false,
            drink: None,
            act: None,
        };
        let frame = |x| RoomFrame {
            layout: &layout,
            fade: None,
            count: 1,
            more: 0,
            agents: vec![Drawn {
                path: Path::new("/a"),
                id: 7,
                look,
                x,
                y,
                pool: None,
            }],
            tables: Vec::new(),
        };
        let (mut kitty, mut out) = (Kitty::default(), Vec::new());
        let area = (Rect::new(2, 3, 60, 15), (10, 20));
        let mut draw = |x| {
            kitty.draw(&mut out, area, room, &frame(x));
            let text = text(&mut out);
            let sizes: Vec<_> = kitty.sprites.values().map(|s| s.size).collect();
            let fits = sizes.iter().all(|&(w, h)| w <= 600 && h <= 300);
            let freed = text.matches("d=I,").count();
            (sizes.len(), fits, freed)
        };

        assert_eq!(draw(x), (1, true, 0));
        assert_eq!(draw(x + 1), (1, true, 1));
        assert_eq!(draw(x + 640), (0, true, 1));
    }

    #[test]
    fn a_new_zoom_sends_the_floor_again_and_a_repeated_one_sends_nothing() {
        let room = Room::Department(Department::Dev);
        let fit = Camera::new(room, 2, 600, 300);
        let deep = View::FIT.zoomed(Zoom::MAX, Anchor { x: 500, y: 500 });
        let layouts = [View::FIT, deep].map(|view| Layout::new(fit.zoomed(view)));
        let frame = |layout| RoomFrame {
            layout,
            fade: None,
            count: 0,
            more: 0,
            agents: Vec::new(),
            tables: Vec::new(),
        };
        let (mut kitty, mut out) = (Kitty::default(), Vec::new());
        let area = (Rect::new(2, 3, 60, 15), (10, 20));
        let mut sent = |layout| {
            kitty.draw(&mut out, area, room, &frame(layout));
            text(&mut out).matches("a=t,").count()
        };

        let first = sent(&layouts[0]);
        let repeated = sent(&layouts[0]);
        let zoomed = sent(&layouts[1]);

        // Every overlay is out of view at the deepest zoom, which leaves the background.
        assert_eq!((first, repeated, zoomed), (5, 0, 1));
    }
}
