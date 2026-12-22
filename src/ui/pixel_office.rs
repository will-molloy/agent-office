//! The office as six room panels, each round a picture drawn with the
//! terminal's graphics protocol.
//!
//! The panels are an even grid of three by two that depends only on the
//! office's size. Each room zooms out on its own as its tier grows, and the
//! person's zoom magnifies every room by the same factor on top of that,
//! about the same relative point in each.

use std::io::{self, Write};
use std::time::Duration;

use chrono::NaiveDate;
use image::RgbaImage;
use ratatui::buffer::Buffer;
use ratatui::layout::{Margin, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Widget};

use crate::domain::agent::Who;
use crate::domain::presence::{Presence, Status};
use crate::domain::room::Room;
use crate::graphics::{Graphics, Protocol};
use crate::scene::avatar::draw::bounds;
use crate::scene::camera::Camera;
use crate::scene::floor::{Floor, Wanted};
use crate::scene::holiday::Choice;
use crate::scene::theme::Theme;
use crate::ui::divider::MIN_OFFICE;
use crate::ui::input::Hits;
use crate::ui::office::{ROOM_COLUMNS, room_title};
use crate::ui::rows::Row;
use crate::ui::state::{Target, Ui};
use crate::ui::theme::Tone;

/// Says which terminals draw the office as pictures.
pub const NO_PICTURES: &str = "Pictures need Kitty, Ghostty, WezTerm, iTerm2 or Sixel";

const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);

/// Where the search for the least office height gives up, as when the
/// panels are too narrow for any height to fit a desk pair.
const MAX_LEAST: u16 = 400;

/// How often a frame is drawn while agents walk or a room crossfades, and
/// while agents are in the office, for their gestures' half-second beat.
const MOVING_FRAME: Duration = Duration::from_millis(66);
const BEAT_FRAME: Duration = Duration::from_millis(500);

/// The terminal's graphics, and the office it draws.
pub struct Pictures {
    graphics: Graphics,
    floor: Floor,

    /// What the person asked to dress the rooms for, which `follow` resolves
    /// on each date.
    holiday: Choice,
}

impl Pictures {
    /// Asks the terminal for a graphics protocol, before any key is read, and
    /// draws the rooms in `theme`, dressed for the holiday `holiday` gives on
    /// `today`.
    pub fn detect(theme: &'static Theme, holiday: Choice, today: NaiveDate) -> Option<Pictures> {
        let floor = Floor::new(theme, holiday.resolve(today));
        Graphics::detect().map(|graphics| Pictures {
            graphics,
            floor,
            holiday,
        })
    }

    /// Pictures in `theme`, dressed for the holiday `holiday` gives on
    /// `today`, with cells `font` pixels big, kept for `captured` instead of
    /// sent to a terminal.
    pub fn capture(
        font: (u16, u16),
        theme: &'static Theme,
        holiday: Choice,
        today: NaiveDate,
    ) -> Pictures {
        Pictures {
            graphics: Graphics::capture(font),
            floor: Floor::new(theme, holiday.resolve(today)),
            holiday,
        }
    }

    /// Dresses the rooms for the holiday the choice gives on `today`, which
    /// is how an office left open follows the date. Returns whether the
    /// rooms look different from now on.
    pub fn follow(&mut self, today: NaiveDate) -> bool {
        self.floor.dress(self.holiday.resolve(today))
    }

    /// The last frame's six rooms as one picture, or `None` when it didn't draw them.
    pub fn captured(&self) -> Option<RgbaImage> {
        self.graphics.captured()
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
    ///
    /// Only Kitty animates glows, so the other protocols draw them once.
    pub fn frame_interval(&self, agents: bool, clock: Duration) -> Option<Duration> {
        let glowing = self.graphics.protocol() == Protocol::Kitty && self.floor.glowing();
        match self.floor.moving(clock) {
            true => Some(MOVING_FRAME),
            false => (agents || glowing).then_some(BEAT_FRAME),
        }
    }

    /// The least height in rows an office `width` columns wide has for every
    /// panel to fit a desk pair at the terminal's cell size.
    pub(super) fn least_office_rows(&self, width: u16) -> u16 {
        let (fw, fh) = self.graphics.font();
        let picture_w = u32::from((width / ROOM_COLUMNS as u16).saturating_sub(2)) * u32::from(fw);

        // The top panels are the shorter ones.
        let fits = |rows: u16| {
            let picture_h = u32::from((rows / 2).saturating_sub(2)) * u32::from(fh);
            Camera::fits(picture_w, picture_h)
        };
        (MIN_OFFICE..=MAX_LEAST)
            .find(|&rows| fits(rows))
            .unwrap_or(MIN_OFFICE)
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
    let Pictures {
        graphics, floor, ..
    } = pictures;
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
    let Some(frames) = floor.frame(&wanted, sizes, ui.view, beat, clock) else {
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
        hits.pictures.push(picture);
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
    use ratatui_image::picker::{Picker, ProtocolType};

    use super::*;
    use crate::scene::holiday::fixture;
    use crate::scene::theme;

    fn date(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).unwrap()
    }

    #[test]
    fn an_office_left_open_follows_the_date_only_as_far_as_the_choice_does() {
        let named = Choice::Named(&fixture::JANUARY);
        let mut pictures = Pictures::capture((10, 20), theme::DEFAULT, named, date(3, 9));

        assert!(!pictures.follow(date(3, 9)));
        assert!(pictures.follow(date(3, 10)));
        assert!(!pictures.follow(date(3, 10)));

        let mut plain = Pictures::capture((10, 20), theme::DEFAULT, Choice::None, date(3, 9));
        assert!(!plain.follow(date(12, 25)));
    }

    #[test]
    fn an_office_on_auto_changes_its_holiday_when_the_date_does() {
        let mut pictures = Pictures::capture((10, 20), theme::DEFAULT, Choice::Auto, date(12, 17));
        let name = |pictures: &Pictures| pictures.floor.holiday().map(|d| d.holiday.name);

        assert_eq!(name(&pictures), None);
        assert!(!pictures.follow(date(12, 17)));
        assert!(pictures.follow(date(12, 18)));
        assert_eq!(name(&pictures), Some("christmas"));
        assert!(pictures.follow(date(12, 19)));
        assert_eq!(name(&pictures), Some("christmas"));
        assert!(pictures.follow(date(1, 12)));
        assert_eq!(name(&pictures), None);
        assert!(!pictures.follow(date(1, 13)));
    }

    #[test]
    fn least_office_rows_is_the_shortest_office_whose_panels_fit_a_desk_pair() {
        #[allow(deprecated)]
        let mut picker = Picker::from_fontsize((10, 20).into());
        picker.set_protocol_type(ProtocolType::Sixel);
        let graphics = Graphics::new(picker).expect("sixel");
        let pictures = Pictures {
            graphics,
            floor: Floor::default(),
            holiday: Choice::None,
        };

        assert_eq!(pictures.least_office_rows(158), 14);
        assert_eq!(pictures.least_office_rows(3), MIN_OFFICE);
    }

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
