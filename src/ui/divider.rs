//! The boundary between the office and the table, which the person can drag.

use ratatui::layout::{Position, Rect};

use crate::ui::ascii_office;
use crate::ui::office::ROOM_ROWS;

/// The office is never shorter than this, which is the least height that
/// shows a room box whole. The table is never shorter than `MIN_TABLE`.
pub const MIN_OFFICE: u16 = 11;
pub const MIN_TABLE: u16 = 5;

/// How the person split the frame's inner area between office and table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Split {
    /// The office takes the top half.
    #[default]
    Even,

    /// The office is this many rows tall, kept in range by `office_rows`.
    Office(u16),
}

impl Split {
    /// The office's height in an inner area `inner` rows tall, where
    /// `least` rows is the least that shows the office as pictures.
    ///
    /// It is a height `ascii_office::height` gives, so every room is the same
    /// height, and it leaves the table `MIN_TABLE` rows. A height the person
    /// picked is never below `least`, so dragging the divider up stops where
    /// the pictures would give way to boxes.
    pub fn office_rows(self, inner: u16, least: u16) -> u16 {
        let most = inner.saturating_sub(MIN_TABLE).max(MIN_OFFICE);
        let wanted = match self {
            Split::Even => (inner / 2).clamp(MIN_OFFICE, most),
            Split::Office(rows) => rows.clamp(least.clamp(MIN_OFFICE, most), most),
        };
        let rows = ascii_office::height(wanted);
        match rows <= most {
            true => rows,
            false => rows - ROOM_ROWS,
        }
    }
}

/// Where the divider was drawn, on the office's bottom edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divider {
    inner: Rect,
    office: u16,
    least: u16,
}

impl Divider {
    /// The divider of an office `office` rows tall at the top of `inner`,
    /// which `least` rows is the least of for pictures.
    pub fn new(inner: Rect, office: u16, least: u16) -> Divider {
        Divider {
            inner,
            office,
            least,
        }
    }

    /// Whether `point` is on the divider's row, across the whole width.
    pub fn grabs(self, point: Position) -> bool {
        let row = (self.inner.y + self.office).saturating_sub(1);
        Rect::new(self.inner.x, row, self.inner.width, 1).contains(point)
    }

    /// The split that puts the divider on screen row `row`.
    pub fn dragged_to(self, row: u16) -> Split {
        let rows = (row + 1).saturating_sub(self.inner.y);
        Split::Office(Split::Office(rows).office_rows(self.inner.height, self.least))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn office_rows_halves_the_area_by_default_and_gives_rooms_equal_heights() {
        let rows = |inner| Split::Even.office_rows(inner, 25);

        assert_eq!([20, 21, 22, 40, 41].map(rows), [11, 11, 11, 21, 21]);
    }

    #[test]
    fn office_rows_keeps_the_office_and_table_from_collapsing() {
        let rows = |wanted, inner| Split::Office(wanted).office_rows(inner, 11);

        assert_eq!([0, 11, 12, 30].map(|w| rows(w, 40)), [11, 11, 13, 31]);
        assert_eq!([34, 35, 99].map(|w| rows(w, 40)), [35, 35, 35]);
        assert_eq!(rows(99, 41), 35);
        assert_eq!(rows(99, 20), 15);
        assert_eq!(rows(0, 20), 11);
    }

    #[test]
    fn office_rows_keeps_a_picked_height_to_the_least_for_pictures() {
        let rows = |wanted, inner, least| Split::Office(wanted).office_rows(inner, least);

        assert_eq!(rows(0, 40, 21), 21);
        assert_eq!(rows(30, 40, 21), 31);
        assert_eq!(rows(0, 24, 21), 19);
    }

    #[test]
    fn grabs_only_the_offices_bottom_row_across_the_inner_width() {
        let divider = Divider::new(Rect::new(1, 1, 60, 30), 11, 11);
        let grabs = |x, y| divider.grabs(Position::new(x, y));

        assert!(grabs(1, 11));
        assert!(grabs(60, 11));
        assert!(!grabs(0, 11));
        assert!(!grabs(61, 11));
        assert!(!grabs(30, 10));
        assert!(!grabs(30, 12));
    }

    #[test]
    fn dragged_to_puts_the_divider_on_the_row_within_the_limits() {
        let divider = Divider::new(Rect::new(1, 1, 60, 38), 19, 15);
        let at = |row| divider.dragged_to(row);

        assert_eq!(at(20), Split::Office(21));
        assert_eq!(at(25), Split::Office(25));
        assert_eq!(at(1), Split::Office(15));
        assert_eq!(at(200), Split::Office(33));
    }
}
