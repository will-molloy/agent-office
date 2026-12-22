//! Sends the office to the terminal with the Kitty, iTerm2 or Sixel graphics protocol.
//!
//! Each room is its own picture. With Kitty its background and overlays go
//! up once per floor, and each agent is a small image placed over them, so a
//! frame where agents change only moves placements. iTerm2 and Sixel have no
//! placements, so a room's whole picture is composed and sent when it changes,
//! and the last two of each room are kept for a frame that repeats one. A new
//! Sixel picture paints over the one before, since blanking its cells first
//! makes the room flicker.

mod kitty;

use std::io::{self, Write};

use image::{DynamicImage, GenericImage, Rgba, RgbaImage};
use ratatui::buffer::Buffer;
use ratatui::layout::{Rect, Size};
use ratatui::widgets::Widget;
use ratatui_image::picker::{Capability, Picker, ProtocolType};
use ratatui_image::protocol::Protocol as Encoded;
use ratatui_image::protocol::sixel::Sixel;
use ratatui_image::{Image, Resize};

use crate::domain::room::Room;
use crate::graphics::kitty::Kitty;
use crate::scene::avatar::draw::Look;
use crate::scene::camera::Camera;
use crate::scene::game_table::OnTable;
use crate::scene::render::{self, Layers};
use crate::scene::room_frame::RoomFrame;
use crate::scene::tiers::Crossfade;

/// The graphics protocol the terminal speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    Kitty,
    Iterm2,
    Sixel,
}

/// A room's floor as drawn: its camera, and the picture it is crossfading from.
type FloorKey = (Camera, Option<Crossfade>);

/// A composed picture's camera, agents, what its game tables show, its size
/// and its glows' beat, which decide its pixels.
type ComposedKey = (
    Option<Crossfade>,
    Camera,
    Vec<(u64, Look, i32, i32)>,
    Vec<Option<OnTable>>,
    Size,
    u8,
);

enum Encoder {
    Kitty(Box<Kitty>),

    /// Each room's floor layers, and its last pictures with when each was last shown.
    Composed(Box<[ComposedRoom; Room::ALL.len()]>, u64),

    /// Each room's last picture and where it was drawn, kept instead of sent.
    Capture(Box<[Option<(Rect, RgbaImage)>; Room::ALL.len()]>),
}

#[derive(Default)]
struct ComposedRoom {
    floor: Option<(FloorKey, Layers)>,

    /// Each kept picture, the erase that clears its cells, and when it was last shown.
    kept: Vec<(ComposedKey, Encoded, String, u64)>,

    /// Where its last picture was drawn, while it is still on screen.
    on_screen: Option<Rect>,
}

pub struct Graphics {
    picker: Picker,
    encoder: Encoder,

    /// Escape sequences waiting to be written after the frame.
    out: Vec<u8>,
}

impl Graphics {
    /// Asks the terminal which graphics protocol it speaks, reading its reply
    /// from stdin, so it runs before any key is read. `None` when it speaks none.
    pub fn detect() -> Option<Graphics> {
        let mut picker = Picker::from_query_stdio().ok()?;

        // The picker turns Sixel off in Konsole, which draws it well enough for
        // a picture that changes as a whole, given the cell size it reported.
        let konsole = std::env::var("KONSOLE_VERSION").is_ok_and(|v| !v.is_empty());
        let sized = picker
            .capabilities()
            .iter()
            .any(|c| matches!(c, Capability::CellSize(Some(_))));
        if konsole && sized && picker.protocol_type() == ProtocolType::Halfblocks {
            picker.set_protocol_type(ProtocolType::Sixel);
        }
        Graphics::new(picker)
    }

    /// Graphics through `picker`, or `None` when it has no graphics protocol.
    pub fn new(picker: Picker) -> Option<Graphics> {
        let encoder = match picker.protocol_type() {
            ProtocolType::Halfblocks => return None,
            ProtocolType::Kitty => Encoder::Kitty(Box::default()),
            ProtocolType::Iterm2 | ProtocolType::Sixel => Encoder::Composed(Box::default(), 0),
        };
        Some(Graphics {
            picker,
            encoder,
            out: Vec::new(),
        })
    }

    /// Graphics for cells `font` pixels big that keep each room's picture
    /// instead of sending it, for `captured`. Agents are drawn as with Sixel,
    /// at the first beat.
    pub fn capture(font: (u16, u16)) -> Graphics {
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize(font.into());
        picker.set_protocol_type(ProtocolType::Sixel);
        Graphics {
            picker,
            encoder: Encoder::Capture(Box::default()),
            out: Vec::new(),
        }
    }

    /// The rooms' last pictures, each where it was drawn, on one picture of
    /// the cells between. `None` until every room has been drawn.
    pub fn captured(&self) -> Option<RgbaImage> {
        const GAP: Rgba<u8> = Rgba([24, 24, 24, 255]);

        let Encoder::Capture(rooms) = &self.encoder else {
            return None;
        };
        let (fw, fh) = self.font();
        let (fw, fh) = (u32::from(fw), u32::from(fh));
        let mut shown = rooms.iter().flatten();
        let first = shown.next()?.0;
        let all = shown.fold(first, |all, (area, _)| all.union(*area));
        let mut office =
            RgbaImage::from_pixel(u32::from(all.width) * fw, u32::from(all.height) * fh, GAP);
        for (area, picture) in rooms.iter().flatten() {
            let (x, y) = (
                u32::from(area.x - all.x) * fw,
                u32::from(area.y - all.y) * fh,
            );
            office.copy_from(picture, x, y).ok()?;
        }
        rooms.iter().all(Option::is_some).then_some(office)
    }

    pub fn protocol(&self) -> Protocol {
        match self.picker.protocol_type() {
            ProtocolType::Kitty => Protocol::Kitty,
            ProtocolType::Iterm2 => Protocol::Iterm2,
            _ => Protocol::Sixel,
        }
    }

    /// The terminal's cell size in pixels.
    pub fn font(&self) -> (u16, u16) {
        let size = self.picker.font_size();
        (size.width.max(1), size.height.max(1))
    }

    /// Takes on a new cell size, as when the font size changes, so the next
    /// frame is drawn again at it. Returns whether the size changed.
    pub fn set_font(&mut self, (width, height): (u16, u16)) -> bool {
        if (width, height) == self.font() || width == 0 || height == 0 {
            return false;
        }
        let protocol = self.picker.protocol_type();
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize((width, height).into());
        picker.set_protocol_type(protocol);
        self.picker = picker;
        self.reset();
        true
    }

    /// Drops everything sent, so the next frame sends it all again, as a
    /// terminal may free images when it clears the screen for a resize.
    pub fn reset(&mut self) {
        match &mut self.encoder {
            Encoder::Kitty(kitty) => kitty.reset(&mut self.out),
            Encoder::Composed(rooms, _) => **rooms = Default::default(),
            Encoder::Capture(rooms) => **rooms = Default::default(),
        }
    }

    /// Starts a frame on a screen of `size` cells, resetting on a new size.
    pub fn begin_frame(&mut self, size: Size) {
        if let Encoder::Kitty(kitty) = &mut self.encoder
            && kitty.screen != Some(size)
        {
            kitty.reset(&mut self.out);
            kitty.screen = Some(size);
        }
    }

    /// Takes the office off the screen for a frame that does not show it.
    pub fn hide(&mut self) {
        match &mut self.encoder {
            Encoder::Kitty(kitty) => kitty.hide(&mut self.out),
            Encoder::Composed(rooms, _) => rooms.iter_mut().for_each(|r| r.on_screen = None),
            Encoder::Capture(rooms) => **rooms = Default::default(),
        }
    }

    /// Draws `room`'s `frame` to fill `area`. Returns `false` when it could not be encoded.
    pub fn draw(&mut self, buf: &mut Buffer, area: Rect, room: Room, frame: &RoomFrame) -> bool {
        if area.is_empty() {
            return true;
        }
        let font = self.font();
        let key = (frame.layout.camera, frame.fade);
        let (rooms, clock) = match &mut self.encoder {
            Encoder::Kitty(kitty) => {
                kitty.draw(&mut self.out, (area, font), room, frame);
                return true;
            }
            Encoder::Capture(rooms) => {
                let layers = render::layers(frame.layout, frame.fade);
                let camera = &frame.layout.camera;
                let glows = (frame.layout.glows.as_slice(), frame.glow_beat);
                let image = render::compose(&layers, camera, &frame.agents, &frame.tables, glows);
                rooms[room.index()] = Some((area, image));
                return true;
            }
            Encoder::Composed(rooms, clock) => (rooms, clock),
        };
        *clock += 1;
        let shown = &mut rooms[room.index()];
        let agents = frame
            .agents
            .iter()
            .map(|a| (a.id, a.look, a.x, a.y))
            .collect();
        let on_tables = frame.tables.iter().map(|&(_, on)| on).collect();
        let wanted = (
            frame.fade,
            frame.layout.camera,
            agents,
            on_tables,
            area.as_size(),
            frame.glow_beat,
        );
        let fresh = shown.on_screen != Some(area);
        shown.on_screen = Some(area);
        if let Some((_, encoded, erase, used)) = shown.kept.iter_mut().find(|(k, ..)| *k == wanted)
        {
            *used = *clock;
            put(encoded, erase, fresh, area, buf);
            return true;
        }
        if shown.floor.as_ref().is_none_or(|(k, _)| *k != key) {
            shown.floor = Some((key, render::layers(frame.layout, frame.fade)));
        }
        let (_, layers) = shown.floor.as_ref().expect("just drawn");
        let camera = &frame.layout.camera;
        let glows = (frame.layout.glows.as_slice(), frame.glow_beat);
        let image = render::compose(layers, camera, &frame.agents, &frame.tables, glows);
        let fit = Resize::Fit(None);
        let Ok(mut encoded) =
            self.picker
                .new_protocol(DynamicImage::ImageRgba8(image), area.as_size(), fit)
        else {
            return false;
        };
        let erase = split_erase(&mut encoded);
        if shown.kept.len() >= 2 {
            let oldest = shown
                .kept
                .iter()
                .enumerate()
                .min_by_key(|(_, (.., used))| *used);
            let oldest = oldest.map(|(i, _)| i).expect("two kept");
            shown.kept.remove(oldest);
        }
        put(&encoded, &erase, fresh, area, buf);
        shown.kept.push((wanted, encoded, erase, *clock));
        true
    }

    /// Writes the frame's escape sequences, keeping the cursor where it was.
    pub fn flush(&mut self, to: &mut impl Write) -> io::Result<()> {
        if self.out.is_empty() {
            return Ok(());
        }
        to.write_all(b"\x1b7")?;
        to.write_all(&std::mem::take(&mut self.out))?;
        to.write_all(b"\x1b8")?;
        to.flush()
    }
}

/// Takes off the erase `ratatui-image` writes before a Sixel picture, and
/// returns it. It is empty for other protocols, and inside tmux, where the
/// picture is wrapped whole.
fn split_erase(encoded: &mut Encoded) -> String {
    match encoded {
        Encoded::Sixel(sixel) if sixel.data.starts_with("\x1b[") => {
            match sixel.data.find("\x1bP") {
                Some(start) => sixel.data.drain(..start).collect(),
                None => String::new(),
            }
        }
        _ => String::new(),
    }
}

/// Draws `encoded` in `area`, after `erase` when the cells are `fresh` and may
/// still hold text.
fn put(encoded: &Encoded, erase: &str, fresh: bool, area: Rect, buf: &mut Buffer) {
    match encoded {
        Encoded::Sixel(sixel) if fresh && !erase.is_empty() => {
            let data = format!("{erase}{}", sixel.data);
            let erased = Encoded::Sixel(Sixel {
                data,
                ..sixel.clone()
            });
            Image::new(&erased).render(area, buf);
        }
        _ => Image::new(encoded).render(area, buf),
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::room::Department;
    use crate::scene::anchor::Anchor;
    use crate::scene::holiday::{Dressing, fixture};
    use crate::scene::layout::Layout;
    use crate::scene::theme::THEMES;
    use crate::scene::view::View;
    use crate::scene::zoom::Zoom;

    #[test]
    fn split_erase_takes_the_erase_off_a_sixel_picture() {
        let data = "\x1b[4X\x1b[1B\x1b[4X\x1b[1B\x1b[2A\x1bPq#0~\x1b\\".to_owned();
        let mut encoded = Encoded::Sixel(Sixel {
            data,
            ..Sixel::default()
        });

        let erase = split_erase(&mut encoded);

        let Encoded::Sixel(sixel) = encoded else {
            unreachable!()
        };
        assert_eq!(erase, "\x1b[4X\x1b[1B\x1b[4X\x1b[1B\x1b[2A");
        assert_eq!(sixel.data, "\x1bPq#0~\x1b\\");
    }

    #[test]
    fn a_composed_picture_is_not_reused_across_zooms_or_pans() {
        let room = Room::Department(Department::Dev);
        let fit = Camera::new(room, 2, 600, 300);
        let views =
            [(0, 0), (1000, 1000)].map(|(x, y)| View::FIT.zoomed(Zoom::MAX, Anchor { x, y }));
        let layouts = views.map(|view| Layout::new(fit.zoomed(view)));
        let frame = |layout| RoomFrame {
            layout,
            fade: None,
            count: 0,
            more: 0,
            agents: Vec::new(),
            tables: Vec::new(),
            glow_beat: 0,
        };
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize((10, 20).into());
        picker.set_protocol_type(ProtocolType::Sixel);
        let mut graphics = Graphics::new(picker).expect("sixel");
        let area = Rect::new(0, 0, 60, 15);
        let mut buf = Buffer::empty(area);
        let kept = |graphics: &Graphics| match &graphics.encoder {
            Encoder::Composed(rooms, _) => rooms[room.index()].kept.len(),
            Encoder::Kitty(_) | Encoder::Capture(_) => unreachable!(),
        };

        graphics.draw(&mut buf, area, room, &frame(&layouts[0]));
        graphics.draw(&mut buf, area, room, &frame(&layouts[0]));
        assert_eq!(kept(&graphics), 1);
        graphics.draw(&mut buf, area, room, &frame(&layouts[1]));
        assert_eq!(kept(&graphics), 2);
    }

    #[test]
    fn a_composed_picture_is_not_reused_across_holidays() {
        let room = Room::Department(Department::Dev);
        let fit = Camera::new(room, 2, 600, 300);
        let dressing = Dressing {
            holiday: &fixture::JANUARY,
            date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        };
        let layouts = [None, Some(dressing)].map(|holiday| Layout::new(fit.dressed(holiday)));
        let frame = |layout| RoomFrame {
            layout,
            fade: None,
            count: 0,
            more: 0,
            agents: Vec::new(),
            tables: Vec::new(),
            glow_beat: 0,
        };
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize((10, 20).into());
        picker.set_protocol_type(ProtocolType::Sixel);
        let mut graphics = Graphics::new(picker).expect("sixel");
        let area = Rect::new(0, 0, 60, 15);
        let mut buf = Buffer::empty(area);

        for layout in &layouts {
            graphics.draw(&mut buf, area, room, &frame(layout));
        }

        let Encoder::Composed(rooms, _) = &graphics.encoder else {
            unreachable!()
        };
        assert_eq!(rooms[room.index()].kept.len(), 2);
    }

    #[test]
    fn a_composed_picture_is_not_reused_across_themes() {
        let room = Room::Department(Department::Dev);
        let fit = Camera::new(room, 2, 600, 300);
        let layouts: Vec<Layout> = THEMES
            .iter()
            .map(|theme| Layout::new(fit.themed(theme)))
            .collect();
        let frame = |layout| RoomFrame {
            layout,
            fade: None,
            count: 0,
            more: 0,
            agents: Vec::new(),
            tables: Vec::new(),
            glow_beat: 0,
        };
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize((10, 20).into());
        picker.set_protocol_type(ProtocolType::Sixel);
        let mut graphics = Graphics::new(picker).expect("sixel");
        let area = Rect::new(0, 0, 60, 15);
        let mut buf = Buffer::empty(area);

        // Each room keeps its last two pictures, so two themes show whether
        // one is served for the other.
        for layout in layouts.iter().take(2) {
            graphics.draw(&mut buf, area, room, &frame(layout));
        }

        let Encoder::Composed(rooms, _) = &graphics.encoder else {
            unreachable!()
        };
        assert_eq!(rooms[room.index()].kept.len(), THEMES.len().min(2));
    }
}
