//! Small pictures that change from beat to beat over a room's cached layers.
//!
//! A room's layout lists its glows once. Each frame draws every glow on the
//! beat, so the cached background and overlays stay still.

pub mod flame;

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::P3;
use crate::scene::room_shell;

/// How many beats it takes every glow's cycle to repeat. Each kind's frame
/// count divides it, so a new kind with another count raises it.
pub const BEATS: u8 = 8;

/// What a glow shows: a cycle of pictures that its glows step through on the
/// beat.
///
/// A kind is identified by its name, so two kinds are equal when their names
/// are. A kind is a plain value in the file of the art that uses it, and
/// nothing else lists the kinds.
#[derive(Debug)]
pub struct Kind {
    pub name: &'static str,

    /// How many frames the cycle has, which divides `BEATS`.
    pub frames: u8,

    /// Draws one frame, anchored on its glow's point.
    pub draw: fn(&Palette, Scale, u8) -> Sprite,
}

impl PartialEq for Kind {
    fn eq(&self, other: &Kind) -> bool {
        self.name == other.name
    }
}

impl Eq for Kind {}

impl std::hash::Hash for Kind {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl Kind {
    /// The frame of this kind's cycle on `beat`, which repeats.
    pub fn frame(&self, beat: u8) -> u8 {
        beat % self.frames
    }

    /// This kind's picture on `beat`, anchored on its glow's point.
    pub fn sprite(&self, palette: &Palette, scale: Scale, beat: u8) -> Sprite {
        (self.draw)(palette, scale, self.frame(beat))
    }
}

/// One glow: what it shows, the point it is anchored on, in tiles, and the
/// front edge of what it belongs to, which orders it against the agents and
/// furniture around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub kind: &'static Kind,
    pub at: P3,
    pub front: f32,
}

/// Every glow in `layout`'s room, the shell's then its holiday's.
pub fn of(layout: &Layout) -> Vec<Glow> {
    let mut glows = room_shell::glows(layout);
    if let Some(dressing) = layout.camera.holiday {
        glows.extend((dressing.holiday.dress.glows)(layout));
    }
    glows
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;
    use crate::domain::room::Room;
    use crate::scene::camera::Camera;
    use crate::scene::holiday::{Dressing, HOLIDAYS};
    use crate::scene::theme::THEMES;

    #[test]
    fn every_kind_in_use_has_a_cycle_that_divides_the_beats() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 25).unwrap();
        let dressings = HOLIDAYS.iter().map(|&holiday| Dressing { holiday, date });
        let dressings: Vec<Option<Dressing>> =
            std::iter::once(None).chain(dressings.map(Some)).collect();
        for theme in THEMES {
            for dressing in &dressings {
                for room in Room::ALL {
                    let camera = Camera::new(room, 2, 900, 600)
                        .themed(theme)
                        .dressed(*dressing);
                    for glow in Layout::new(camera).glows {
                        let kind = glow.kind;
                        assert!(
                            kind.frames > 0 && BEATS.is_multiple_of(kind.frames),
                            "{} in {} on {room:?}",
                            kind.name,
                            theme.name
                        );
                    }
                }
            }
        }
    }
}
