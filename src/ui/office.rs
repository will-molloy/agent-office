//! What both offices share: the grid of rooms and each room's title.

use crate::domain::room::Room;
use crate::text;

/// Rooms per row of the office, and rows of rooms.
pub const ROOM_COLUMNS: usize = 3;
pub const ROOM_ROWS: u16 = Room::ALL.len().div_ceil(ROOM_COLUMNS) as u16;

/// A room's border title, such as ` Dev · 3 working `, or ` Idle · 2 ` for the
/// Idle room, whose name already says what its agents do. When space is short
/// the unit goes first, then the dot, so the name and count stay whole until
/// the room is too narrow even for `Dev 3`.
pub fn room_title(room: Room, count: usize, more: usize, width: usize) -> String {
    let name = room.title();
    let unit = match room {
        Room::Idle => "",
        Room::Department(_) => " working",
    };
    let extra = match more {
        0 => String::new(),
        more => format!(" (+{more})"),
    };
    [
        format!(" {name} · {count}{unit}{extra} "),
        format!(" {name} · {count}{extra} "),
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
    fn room_title_drops_the_unit_then_the_extra_count_then_the_dot_then_cuts() {
        let title = |width| room_title(Room::Department(Department::Dev), 40, 3, width);
        let titles = [30, 15, 10, 8, 6, 4].map(title);

        assert_eq!(
            titles[..3],
            [" Dev · 40 working (+3) ", " Dev · 40 (+3) ", " Dev · 40 "]
        );
        assert_eq!(titles[3..], [" Dev 40 ", "Dev 40", "Dev…"]);
        assert_eq!(room_title(Room::Idle, 3, 0, 40), " Idle · 3 ");
    }
}
