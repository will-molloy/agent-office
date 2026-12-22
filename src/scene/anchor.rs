//! A place in a room's picture, as the mouse pointer points at it.

use ratatui::layout::{Position, Rect};

/// A point in a picture, in thousandths of its width and height from its
/// top-left corner, so it means the same place in a panel of any size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Anchor {
    pub x: u16,
    pub y: u16,
}

impl Anchor {
    /// The middle of the cell at `point`, in the picture drawn over `area`.
    /// A point outside `area` gives the nearest edge.
    pub fn of(point: Position, area: Rect) -> Anchor {
        let along = |at: u16, start: u16, len: u16| {
            let cells = u32::from(at.saturating_sub(start).min(len.saturating_sub(1)));
            ((2 * cells + 1) * 1000 / (2 * u32::from(len.max(1)))) as u16
        };
        Anchor {
            x: along(point.x, area.x, area.width),
            y: along(point.y, area.y, area.height),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn of_gives_the_middle_of_the_cell_as_a_share_of_the_area() {
        let area = Rect::new(10, 4, 40, 10);
        let at = |x, y| Anchor::of(Position::new(x, y), area);

        assert_eq!(at(10, 4), Anchor { x: 12, y: 50 });
        assert_eq!(at(30, 9), Anchor { x: 512, y: 550 });
        assert_eq!(at(49, 13), Anchor { x: 987, y: 950 });
        assert_eq!(at(60, 0), Anchor { x: 987, y: 50 });
    }
}
