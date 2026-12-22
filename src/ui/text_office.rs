//! The office as six room boxes, each showing its agents.

mod occupants;
pub mod sprites;

use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Borders, Widget};

use crate::domain::room::Room;
use crate::text;
use crate::ui::input::Hits;
use crate::ui::rows::Row;
use crate::ui::state::Ui;
use crate::ui::theme::Tone;
use occupants::Occupants;

/// Rooms per row of the office, and rows of rooms.
const ROOM_COLUMNS: usize = 3;
const ROOM_ROWS: u16 = Room::ALL.len().div_ceil(ROOM_COLUMNS) as u16;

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
            let title = room_title(
                room,
                inside.len(),
                usize::from(area.width.saturating_sub(2)),
            );
            buf.set_string(area.x + 1, area.y, title, accent.patch(BOLD));
            Occupants { inside, room, beat }.draw(ui, inner, buf, hits);
        }
    }
}

/// A room's border title, such as ` Dev · 3 working `, or ` Idle · 2 ` for the
/// Idle room, whose name already says what its agents do. When space is short
/// the unit goes first, then the dot, so the name and count stay whole until
/// the room is too narrow even for `Dev 3`.
fn room_title(room: Room, count: usize, width: usize) -> String {
    let name = room.title();
    let unit = match room {
        Room::Idle => "",
        Room::Department(_) => " working",
    };
    [
        format!(" {name} · {count}{unit} "),
        format!(" {name} · {count} "),
        format!(" {name} {count} "),
        format!("{name} {count}"),
    ]
    .into_iter()
    .find(|title| text::width(title) <= width)
    .unwrap_or_else(|| text::fit(&format!("{name} {count}"), width))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;

    #[test]
    fn height_gives_every_room_the_same_inner_height() {
        assert_eq!([10, 11, 18, 19].map(height), [11, 11, 19, 19]);
    }

    #[test]
    fn room_title_drops_the_unit_then_the_dot_then_cuts() {
        let title = |width| room_title(Room::Department(Department::Dev), 40, width);
        let titles = [20, 10, 8, 6, 4].map(title);

        assert_eq!(
            titles[..3],
            [" Dev · 40 working ", " Dev · 40 ", " Dev 40 "]
        );
        assert_eq!(titles[3..], ["Dev 40", "Dev…"]);
        assert_eq!(room_title(Room::Idle, 3, 40), " Idle · 3 ");
    }
}
