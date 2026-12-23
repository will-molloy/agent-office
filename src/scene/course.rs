//! The games one player follows at a table over a stay, as the table's
//! company changes.

/// A game a player finishes before the next one takes over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lead<G> {
    pub game: G,

    /// The beat the next game takes over on.
    pub until: u64,
}

/// What a player follows: the `game` it plays now or next, and the game it is
/// still finishing, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Course<G> {
    pub lead: Option<Lead<G>>,
    pub game: G,
}

impl<G: Copy> Course<G> {
    pub fn new(game: G) -> Course<G> {
        Course { lead: None, game }
    }

    /// The game the player follows on `beat`.
    pub fn at(&self, beat: u64) -> G {
        match self.lead {
            Some(lead) if beat < lead.until => lead.game,
            _ => self.game,
        }
    }

    /// Whether the player is still finishing an earlier game on `beat`.
    pub fn leading(&self, beat: u64) -> bool {
        self.lead.is_some_and(|lead| beat < lead.until)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lead_game_runs_until_the_next_takes_over() {
        let course = Course {
            lead: Some(Lead { game: 1, until: 5 }),
            game: 2,
        };

        assert_eq!([4, 5].map(|b| course.at(b)), [1, 2]);
        assert_eq!([4, 5].map(|b| course.leading(b)), [true, false]);
    }
}
