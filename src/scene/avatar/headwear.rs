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

/// What the tests of each piece of headwear share: every look it is worn in,
/// and the pixels it adds to a look.
#[cfg(test)]
pub mod sample {
    use image::{Rgba, RgbaImage};

    use super::Headwear;
    use crate::scene::avatar::draw::{Colours, Look, Pose, sprite};
    use crate::scene::camera::Scale;
    use crate::scene::layout::{Facing, Game};
    use crate::scene::raster::Rgb;
    use crate::scene::theme::DEFAULT;

    const POSES: [Pose; 7] = [
        Pose::Desk,
        Pose::Couch,
        Pose::Stand,
        Pose::Play(Game::Pool),
        Pose::Play(Game::TableTennis),
        Pose::Walk,
        Pose::Grab,
    ];

    pub const FACINGS: [Facing; 4] = [Facing::Down, Facing::Up, Facing::Left, Facing::Right];

    /// Every pose and facing, for a person and for a robot, wearing `headwear`.
    pub fn looks(headwear: &'static Headwear) -> impl Iterator<Item = Look> {
        [false, true].into_iter().flat_map(move |robot| {
            POSES.into_iter().flat_map(move |pose| {
                FACINGS.into_iter().map(move |facing| Look {
                    colours: Colours::of(5, robot),
                    pose,
                    facing,
                    frame: 1,
                    selected: false,
                    drink: None,
                    act: None,
                    headwear: Some(headwear),
                })
            })
        })
    }

    /// A short description of `look`, for a failure message.
    pub fn what(look: &Look) -> String {
        format!(
            "{:?} {:?} robot {}",
            look.pose, look.facing, look.colours.robot
        )
    }

    /// `look` drawn large in the default theme.
    pub fn picture(look: &Look) -> RgbaImage {
        sprite(&DEFAULT.palette, Scale(64), look).image
    }

    pub fn colour(pixel: &Rgba<u8>) -> Rgb {
        (pixel.0[0], pixel.0[1], pixel.0[2])
    }

    /// Each of the headwear's pixels, which differ from the same look bare,
    /// as its row, column and colour.
    pub fn worn(look: &Look) -> Vec<(u32, u32, Rgb)> {
        let bare = picture(&Look {
            headwear: None,
            ..*look
        });
        let hatted = picture(look);
        hatted
            .enumerate_pixels()
            .filter(|(x, y, p)| *p != bare.get_pixel(*x, *y))
            .map(|(x, y, p)| (y, x, colour(p)))
            .collect()
    }

    /// The rows and columns of the pixels of `image` that are `colour`.
    pub fn found(image: &RgbaImage, wanted: Rgb) -> Vec<(u32, u32)> {
        let pixels = image.enumerate_pixels();
        let found = pixels.filter(|(.., p)| colour(p) == wanted);
        found.map(|(x, y, _)| (y, x)).collect()
    }
}
