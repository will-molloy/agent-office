//! What an avatar wears on its head, drawn over its hair for any pose.

use crate::scene::layout::Facing;
use crate::scene::raster::{P3, Raster};

/// A hat or pair of ears a holiday puts on every avatar.
///
/// It is identified by its name, so two are equal when their names are, and
/// a look that wears one hashes without walking its drawing. It is a plain
/// value in the file of the holiday that uses it.
#[derive(Debug)]
pub struct Headwear {
    pub name: &'static str,

    /// Draws it on a head facing the given way, whose middle is at `(x, y)`
    /// and whose crown, the top of its hair or of a robot's casing, is at `z`.
    /// It stands on the crown, so it fits whatever hair or head is under it.
    pub draw: fn(&mut Raster, Facing, P3),
}

impl PartialEq for Headwear {
    fn eq(&self, other: &Headwear) -> bool {
        self.name == other.name
    }
}

impl Eq for Headwear {}

impl std::hash::Hash for Headwear {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}
