//! The office as six room panels, each round a picture drawn with the
//! terminal's graphics protocol.
//!
//! The panels are an even grid of three by two that depends only on the
//! office's size. Each room zooms out on its own as its tier grows.

use std::io::{self, Write};
use std::time::Duration;

use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Widget};

use crate::domain::agent::Who;
use crate::domain::presence::{Presence, Status};
use crate::domain::room::Room;
use crate::graphics::{Graphics, Protocol};
use crate::scene::avatar::draw::bounds;
use crate::scene::floor::{Floor, Wanted};
use crate::ui::input::Hits;
use crate::ui::office::{ROOM_COLUMNS, room_title};
use crate::ui::rows::Row;
use crate::ui::state::{Target, Ui};
use crate::ui::theme::Tone;

/// Says which terminals draw the office as pictures.
pub const NO_PICTURES: &str = "Pictures need Kitty, Ghostty, WezTerm, iTerm2 or Sixel";

const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);

/// How often a frame is drawn while agents walk or a room crossfades, with
/// Kitty and with a protocol that resends whole pictures, and how often Kitty
/// blinks agents.
const MOVING_FRAME: Duration = Duration::from_millis(66);
const MOVING_FRAME_COMPOSED: Duration = Duration::from_millis(200);
const KITTY_FRAME: Duration = Duration::from_millis(500);

/// The terminal's graphics, and the office it draws.
pub struct Pictures {
    graphics: Graphics,
    floor: Floor,
}

impl Pictures {
    /// Asks the terminal for a graphics protocol, before any key is read.
    pub fn detect() -> Option<Pictures> {
        let floor = Floor::default();
        Graphics::detect().map(|graphics| Pictures { graphics, floor })
    }

    pub fn protocol(&self) -> Protocol {
        self.graphics.protocol()
    }

    /// Takes on the cell size the terminal reports, which changes with the
    /// font size or the screen's density. Returns whether it changed.
    pub fn poll_font(&mut self) -> bool {
        let Ok(size) = ratatui::crossterm::terminal::window_size() else {
            return false;
        };
        let known = size.columns > 0 && size.rows > 0 && size.width > 0 && size.height > 0;
        known
            && self
                .graphics
                .set_font((size.width / size.columns, size.height / size.rows))
    }

    /// Drops every picture sent, for a terminal that cleared its screen to resize.
    pub fn reset(&mut self) {
        self.graphics.reset();
    }

    /// Writes the last frame's escape sequences.
    pub fn flush(&mut self, to: &mut impl Write) -> io::Result<()> {
        self.graphics.flush(to)
    }

    /// How long between frames at `clock`, or `None` while nothing animates.
    pub fn frame_interval(&self, agents: bool, clock: Duration) -> Option<Duration> {
        let kitty = self.protocol() == Protocol::Kitty;
        match (self.floor.moving(clock), kitty) {
            (true, true) => Some(MOVING_FRAME),
            (true, false) => Some(MOVING_FRAME_COMPOSED),
            (false, true) if agents => Some(KITTY_FRAME),
            (false, _) => None,
        }
    }

    pub(super) fn begin_frame(&mut self, area: Rect) {
        self.graphics.begin_frame(area.as_size());
    }

    pub(super) fn hide(&mut self) {
        self.graphics.hide();
    }
}

/// Draws the office's panels in `area` at `clock`. Returns `false` when a
/// panel is too small for a desk pair, drawing nothing, or when a picture
/// could not be encoded.
pub fn draw(
    rows: &[Row],
    ui: &Ui,
    pictures: &mut Pictures,
    clock: Duration,
    area: Rect,
    buf: &mut Buffer,
    hits: &mut Hits,
) -> bool {
    let Pictures { graphics, floor } = pictures;
    let (fw, fh) = graphics.font();
    let panels = panels(area);
    let sizes = panels.map(|p| {
        let picture = p.inner(Margin::new(1, 1));
        (
            u32::from(picture.width) * u32::from(fw),
            u32::from(picture.height) * u32::from(fh),
        )
    });
    let wanted: Vec<Wanted> = rows
        .iter()
        .map(|r| Wanted {
            id: &r.agent.id,
            room: match r.presence {
                Presence::Desk { room, .. } => Room::Department(room),
                Presence::IdleRoom { .. } => Room::Idle,
                Presence::Home { room, .. } => room,
            },
            home: matches!(r.presence, Presence::Home { .. }),
            working: matches!(
                r.presence,
                Presence::Desk {
                    status: Status::Active,
                    ..
                }
            ),
            robot: matches!(r.agent.who, Who::Subagent { .. }),
            selected: ui.selected.as_ref() == Some(&r.agent.id),
        })
        .collect();

    // Agents blink on a half-second beat where the terminal can animate them cheaply.
    let beat = match graphics.protocol() {
        Protocol::Kitty => clock.as_millis() as u64 / 500,
        Protocol::Iterm2 | Protocol::Sixel => 0,
    };
    let Some(frames) = floor.frame(&wanted, sizes, beat, clock) else {
        graphics.hide();
        return false;
    };
    let mut shown = true;
    for ((room, panel), frame) in Room::ALL.into_iter().zip(panels).zip(&frames) {
        let accent = ui.palette.style(Tone::Room(room));
        Block::bordered().border_style(accent).render(panel, buf);
        let width = usize::from(panel.width.saturating_sub(2));
        let title = room_title(room, frame.count, frame.more, width);
        buf.set_string(panel.x + 1, panel.y, title, accent.patch(BOLD));
        let picture = panel.inner(Margin::new(1, 1));
        let camera = &frame.layout.camera;
        for agent in &frame.agents {
            let rect = cells_over(picture, (fw, fh), bounds(camera, agent.feet(camera)));
            hits.targets
                .push((rect, Target::Agent(agent.path.to_path_buf())));
        }
        shown &= graphics.draw(buf, picture, room, frame);
    }
    shown
}

/// The six panels of `area`: two rows of three, the top row `height / 2`
/// tall, with spare columns going to the leftmost panels.
fn panels(area: Rect) -> [Rect; Room::ALL.len()] {
    let top = area.height / 2;
    let heights = [(area.y, top), (area.y + top, area.height - top)];
    let columns = ROOM_COLUMNS as u16;
    std::array::from_fn(|i| {
        let (row, col) = (i / ROOM_COLUMNS, (i % ROOM_COLUMNS) as u16);
        let (share, spare) = (area.width / columns, area.width % columns);
        let x = area.x + col * share + col.min(spare);
        let (y, height) = heights[row];
        Rect::new(x, y, share + u16::from(col < spare), height)
    })
}

/// The cells covering `(x, y, w, h)` pixels of a picture drawn at `area`, clipped to it.
fn cells_over(area: Rect, (fw, fh): (u16, u16), (x, y, w, h): (i64, i64, i64, i64)) -> Rect {
    let (fw, fh) = (i64::from(fw), i64::from(fh));
    let left = x.div_euclid(fw).clamp(0, i64::from(area.width));
    let top = y.div_euclid(fh).clamp(0, i64::from(area.height));

    // Exclusive ends: one past the cell holding the last pixel.
    let right = ((x + w - 1).div_euclid(fw) + 1).clamp(left, i64::from(area.width));
    let bottom = ((y + h - 1).div_euclid(fh) + 1).clamp(top, i64::from(area.height));
    let (left, top) = (left as u16, top as u16);
    Rect::new(
        area.x + left,
        area.y + top,
        right as u16 - left,
        bottom as u16 - top,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_split_evenly_and_give_spare_cells_to_the_top_and_left() {
        let panels = panels(Rect::new(1, 1, 62, 21));
        let rects = panels.map(|r| (r.x, r.y, r.width, r.height));

        assert_eq!(
            rects,
            [
                (1, 1, 21, 10),
                (22, 1, 21, 10),
                (43, 1, 20, 10),
                (1, 11, 21, 11),
                (22, 11, 21, 11),
                (43, 11, 20, 11)
            ]
        );
    }

    #[test]
    fn cells_over_covers_every_cell_a_sprite_touches_and_clips_to_the_picture() {
        let area = Rect::new(5, 3, 8, 6);

        assert_eq!(
            cells_over(area, (10, 20), (15, 25, 10, 20)),
            Rect::new(6, 4, 2, 2)
        );
        assert_eq!(
            cells_over(area, (10, 20), (-5, -5, 10, 10)),
            Rect::new(5, 3, 1, 1)
        );
    }
}
