//! A department's layout: a desk pair in each module, a back desk whose agent
//! faces the viewer and a front desk whose agent faces away.

use crate::scene::growth::{Cell, DESK_W, WORK_W, cell_at};
use crate::scene::layout::{Facing, Fixture, Furniture, Layout, Piece, Tiles};

/// A desk's depth front to back, and how far its seat is from its edge, in tiles.
pub const DESK_D: f32 = 0.6;
pub const SEAT_GAP: f32 = 0.35;

/// Where a desk pair's desks start from its module's back edge, in tiles.
const BACK_DESK_Y: f32 = 0.85;
const FRONT_DESK_Y: f32 = BACK_DESK_Y + DESK_D;

impl Layout {
    /// The desk pair in `cell`, back desk first, each with its chair before it.
    pub(super) fn desk_pair(&mut self, cell: Cell) {
        let (left, by) = cell_at(self.camera.room, cell);
        let x = left + (WORK_W - DESK_W) / 2.0;
        let middle = x + DESK_W / 2.0;
        let back = (by + BACK_DESK_Y, by + BACK_DESK_Y - SEAT_GAP, Facing::Down);
        let front_seat = by + FRONT_DESK_Y + DESK_D + SEAT_GAP;
        let front = (by + FRONT_DESK_Y, front_seat, Facing::Up);
        let (grid_x, grid_y) = (self.camera.left, self.camera.top);
        let first_piece = self.pieces.len();
        let seats = [back, front].map(|(y, seat_y, facing)| {
            let (x, y) = (grid_x + x, grid_y + y);
            let (sx, sy) = (grid_x + middle, grid_y + seat_y);
            let back_to_front = match facing {
                Facing::Up => (sy - 0.2, sy + 0.35),
                _ => (sy - 0.35, sy + 0.2),
            };
            let chair = Piece {
                occludes: facing == Facing::Up,
                ..Piece::new(
                    Furniture::Chair(facing),
                    (sx, sy),
                    Tiles::new((sx - 0.25, sx + 0.25), back_to_front),
                )
            };
            let foot = Tiles::new((x, x + DESK_W), (y, y + DESK_D));
            let desk = Piece::new(Furniture::Desk(facing), (x, y), foot);
            let piece = Some(self.pieces.len());
            self.pieces.extend([chair, desk]);
            (sx, sy, facing, piece)
        });
        let feet = self.pieces[first_piece..].iter().map(|piece| piece.foot);
        self.desk_pairs.extend(feet.reduce(Tiles::spanning));
        self.pair(Fixture::DeskPair, seats);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::{Department, Room};
    use crate::scene::camera::Camera;
    use crate::scene::props::big_screen;

    #[test]
    fn a_work_room_seats_a_facing_pair_at_each_desk_pair() {
        let layout = Layout::new(Camera::new(Room::Department(Department::Dev), 2, 592, 288));
        let seats: Vec<_> = layout.places.iter().map(|p| (p.x, p.y, p.facing)).collect();
        let furniture: Vec<_> = layout.pieces.iter().map(|p| p.furniture).collect();

        assert_eq!(
            seats,
            [
                (6.16875, 2.328125, Facing::Down),
                (6.16875, 4.228125, Facing::Up)
            ]
        );
        assert_eq!(layout.windows, [6.46875]);
        assert_eq!(
            furniture,
            [
                Furniture::Prop(&big_screen::PROP),
                Furniture::Chair(Facing::Down),
                Furniture::Desk(Facing::Down),
                Furniture::Chair(Facing::Up),
                Furniture::Desk(Facing::Up)
            ]
        );
    }
}
