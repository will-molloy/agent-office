//! The office's rooms.

/// A department where agents work, in drawing order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Department {
    Research,
    Design,
    Dev,
    Test,
    Review,
}

/// A room an agent can be shown in. The order is the drawing and sort order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Room {
    Department(Department),
    Idle,
}

impl Room {
    /// Every room, in order.
    pub const ALL: [Room; 6] = [
        Room::Department(Department::Research),
        Room::Department(Department::Design),
        Room::Department(Department::Dev),
        Room::Department(Department::Test),
        Room::Department(Department::Review),
        Room::Idle,
    ];

    /// The name on the room's border and in the table.
    pub fn title(self) -> &'static str {
        match self {
            Room::Department(Department::Research) => "Research",
            Room::Department(Department::Design) => "Design",
            Room::Department(Department::Dev) => "Dev",
            Room::Department(Department::Test) => "Test",
            Room::Department(Department::Review) => "Review",
            Room::Idle => "Idle",
        }
    }

    /// Its position in `ALL`.
    pub fn index(self) -> usize {
        match self {
            Room::Department(department) => department as usize,
            Room::Idle => Room::ALL.len() - 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lists_the_rooms_in_sort_order() {
        assert!(Room::ALL.is_sorted());
        assert_eq!(Room::ALL.map(Room::index), [0, 1, 2, 3, 4, 5]);
        assert_eq!(
            Room::ALL.map(Room::title),
            ["Research", "Design", "Dev", "Test", "Review", "Idle"]
        );
    }
}
