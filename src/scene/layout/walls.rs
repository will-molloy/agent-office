//! The props each room stands along its walls, and where they stand.
//!
//! Each column of the back wall takes the next prop of its room's list, which
//! repeats once every prop stands. The Idle room's drinks columns take none.
//! A room three or more rows deep also stands a side-on prop against each
//! side wall at every row, from the props of its list that read side on. The
//! right wall starts half the list on, so a row's two walls differ.

use crate::domain::room::Room;
use crate::scene::camera::{Camera, snap};
use crate::scene::growth::{MODULE_D, cell_at, module};
use crate::scene::layout::{
    End, Facing, Fixture, Furniture, Layout, Piece, Place, Slot, Tiles, WALL_ALONG, pair,
};
use crate::scene::props::{Prop, Side};
use crate::scene::uses::uses;

/// From how many rows deep a room stands props along its side walls.
const SIDE_ROWS: usize = 3;

/// How far a back-wall prop's stops keep left of the desks below it, in tiles.
const BESIDE_SEAT: f32 = 0.6;

/// The props along `camera`'s back wall with their columns, each in the middle
/// of its column's span in `slots`, skipping the Idle room's drinks columns.
pub fn back_wall(camera: &Camera, slots: &[Slot]) -> Vec<(usize, Piece)> {
    let mut list = camera
        .theme
        .rooms
        .of(camera.room)
        .back
        .iter()
        .copied()
        .cycle();
    let last = camera.grid.cols - 1;
    let drinks = |col| col == 0 || col == last && camera.grid.drinks_stations() == 2;
    let columns = slots.iter().enumerate();
    let columns = columns.filter(|&(col, _)| camera.room != Room::Idle || !drinks(col));
    let along = WALL_ALONG;
    columns
        .zip(&mut list)
        .map(|((col, slot), prop)| {
            let (w, d) = prop.size;
            let x = snap((slot.prop.0 + slot.prop.1 - w) / 2.0);
            let foot = Tiles::new((x, x + w), (along, along + d));
            (col, Piece::new(Furniture::Prop(prop), prop.at(foot), foot))
        })
        .collect()
}

/// Where agents stand at `layout`'s props, with its back wall's pieces in
/// `wall`: the back wall's column by column, then the side walls' row by
/// row. Each place is on the prop's face at one of its stops, facing it. At
/// the back wall only the stops left of the desks below are used. A prop's
/// two places, when it has two, are partners.
pub fn prop_stops(layout: &Layout, wall: &[(usize, Piece)]) -> Vec<Place> {
    let camera = &layout.camera;
    let mut out = Vec::new();
    let mut add = |prop: &'static Prop, at: &dyn Fn(f32) -> Option<End>| {
        let fixture = Fixture::Prop(prop);
        let found: Vec<End> = uses(fixture).stops.iter().filter_map(|&s| at(s)).collect();
        match <[End; 2]>::try_from(found) {
            Ok(ends) => out.extend(pair(fixture, out.len(), ends)),
            Err(found) => out.extend(found.into_iter().map(|(x, y, facing, piece)| Place {
                x,
                y,
                facing,
                fixture,
                piece,
                partner: None,
            })),
        }
    };
    let desks = layout
        .places
        .iter()
        .filter(|p| p.fixture == Fixture::DeskPair);
    let seats: Vec<f32> = desks.map(|p| p.x).collect();
    for &(col, piece) in wall {
        let Furniture::Prop(prop) = piece.furniture else {
            continue;
        };
        let left = camera.left + cell_at(camera.room, (col, 0)).0;
        let right = left + module(camera.room).0;
        let seat = seats.iter().copied().find(|&s| left <= s && s <= right);
        let face = snap(WALL_ALONG + prop.size.1);
        add(prop, &|stop| {
            let x = snap(piece.foot.x0 + stop);
            let clear = seat.is_none_or(|seat| x <= seat - BESIDE_SEAT);
            clear.then_some((x, face, Facing::Up, None))
        });
    }
    for piece in &layout.pieces {
        let Furniture::Side(prop, side) = piece.furniture else {
            continue;
        };
        let foot = piece.foot;
        let (x, facing) = match side {
            Side::Left => (foot.x1, Facing::Left),
            Side::Right => (foot.x0, Facing::Right),
        };
        add(prop.prop(), &|stop| {
            Some((snap(x), snap(foot.y0 + stop), facing, None))
        });
    }
    out
}

/// The props against `camera`'s side walls, row by row, left then right, each
/// level with the middle of its row.
pub fn side_walls(camera: &Camera) -> Vec<Piece> {
    let list = camera.theme.rooms.of(camera.room).sides;
    if camera.grid.rows < SIDE_ROWS || list.is_empty() {
        return Vec::new();
    }
    let half = list.len() / 2;
    let mut pieces = Vec::new();
    for row in 0..camera.grid.rows {
        let middle = camera.top + cell_at(camera.room, (0, row)).1 + MODULE_D / 2.0;
        for (side, n) in [(Side::Left, 0), (Side::Right, half)] {
            let prop = list[(row + n) % list.len()];
            let (along, out) = prop.view().size;
            let xs = match side {
                Side::Left => (0.0, out),
                Side::Right => (camera.floor_w - out, camera.floor_w),
            };
            let foot = Tiles::new(xs, (middle - along / 2.0, middle + along / 2.0));
            let furniture = Furniture::Side(prop, side);
            pieces.push(Piece::new(furniture, (xs.0, foot.y0), foot));
        }
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;
    use crate::scene::props::{
        Sided, arcade, big_screen, cabinets, dartboard, fish_tank, plant, printer, rack,
        reading_table,
    };

    fn furniture(room: Room, tier: usize, (w, h): (u32, u32)) -> Vec<Furniture> {
        let camera = Camera::new(room, tier, w, h);
        let layout = crate::scene::layout::Layout::new(camera);
        let props = layout.pieces.iter().map(|p| p.furniture);
        props
            .filter(|f| matches!(f, Furniture::Prop(_) | Furniture::Side(..)))
            .collect()
    }

    #[test]
    fn each_column_takes_the_next_prop_and_the_idle_room_skips_its_drinks_columns() {
        let dev = furniture(Room::Department(Department::Dev), 20, (3000, 300));
        let idle = furniture(Room::Idle, 28, (3000, 300));

        let dev_props = [
            &big_screen::PROP,
            &rack::PROP,
            &printer::PROP,
            &plant::PROP,
            &big_screen::PROP,
        ];
        assert_eq!(dev, dev_props.map(Furniture::Prop));
        let idle_props = [
            &arcade::PROP,
            &fish_tank::PROP,
            &plant::PROP,
            &dartboard::PROP,
        ];
        assert_eq!(idle, idle_props.map(Furniture::Prop));
    }

    #[test]
    fn a_room_three_rows_deep_stands_side_props_with_the_right_wall_half_a_list_on() {
        let all = furniture(Room::Department(Department::Review), 12, (300, 1200));
        let sides: Vec<_> = all
            .into_iter()
            .filter(|f| matches!(f, Furniture::Side(..)))
            .collect();

        let rows = [
            (&reading_table::PROP, Side::Left),
            (&cabinets::PROP, Side::Right),
            (&cabinets::PROP, Side::Left),
            (&plant::PROP, Side::Right),
            (&plant::PROP, Side::Left),
            (&reading_table::PROP, Side::Right),
        ];
        let rows = rows.map(|(prop, side)| Furniture::Side(Sided::new(prop), side));
        assert_eq!(sides, rows);
    }
}
