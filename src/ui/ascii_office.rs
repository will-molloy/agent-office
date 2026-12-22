//! The office as six room boxes, each showing its agents.

mod occupants;
pub mod sprites;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Widget};

use crate::domain::room::Room;
use crate::ui::input::Hits;
use crate::ui::office::{ROOM_COLUMNS, ROOM_ROWS, room_title};
use crate::ui::rows::Row;
use crate::ui::state::Ui;
use crate::ui::theme::Tone;
use occupants::Occupants;

const BOLD: Style = Style::new().add_modifier(Modifier::BOLD);

/// The smallest office height of at least `at_least` that gives every room
/// the same inner height. Only the last row has a bottom border.
pub fn height(at_least: u16) -> u16 {
    at_least.saturating_sub(1).div_ceil(ROOM_ROWS) * ROOM_ROWS + 1
}

/// Draws the six rooms in two rows of three, with their agents at `beat`.
/// Each row gets an even share of the height, and the last also gets the line
/// its bottom border takes. The next row's top border closes a box, so only
/// the last row has a bottom border.
pub fn draw(rows: &[Row], ui: &Ui, beat: usize, area: Rect, buf: &mut Buffer, hits: &mut Hits) {
    let height = area.height.saturating_sub(1);
    let (share, spare) = (height / ROOM_ROWS, height % ROOM_ROWS);
    let heights = (0..ROOM_ROWS).map(|row| {
        let last = u16::from(row + 1 == ROOM_ROWS);
        Constraint::Length(share + u16::from(row < spare) + last)
    });
    let row_areas = Layout::vertical(heights).split(area);
    let columns = Layout::horizontal([Constraint::Ratio(1, ROOM_COLUMNS as u32); ROOM_COLUMNS]);
    let room_rows = Room::ALL.chunks(ROOM_COLUMNS).zip(row_areas.iter());
    for (row, (rooms, row_area)) in room_rows.enumerate() {
        let borders = match row + 1 == usize::from(ROOM_ROWS) {
            true => Borders::ALL,
            false => Borders::TOP | Borders::LEFT | Borders::RIGHT,
        };
        for (&room, &area) in rooms.iter().zip(columns.split(*row_area).iter()) {
            let block = Block::new().borders(borders);
            let inside: Vec<&Row> = rows
                .iter()
                .filter(|r| r.presence.room() == Some(room))
                .collect();
            let accent = ui.palette.style(Tone::Room(room));
            let inner = block.inner(area);
            block.border_style(accent).render(area, buf);
            let width = usize::from(area.width.saturating_sub(2));
            let title = room_title(room, inside.len(), 0, width);
            buf.set_string(area.x + 1, area.y, title, accent.patch(BOLD));
            Occupants { inside, room, beat }.draw(ui, inner, buf, hits);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_gives_every_room_the_same_inner_height() {
        assert_eq!([10, 11, 18, 19].map(height), [11, 11, 19, 19]);
    }
}
