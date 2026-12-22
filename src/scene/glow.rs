//! Small pictures that change from beat to beat over a room's cached layers.
//!
//! A room's layout lists its glows once. Each frame draws every glow on the
//! beat, so the cached background and overlays stay still.

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::flame;
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::room_shell;

/// How many beats a glow's animation takes to repeat, at most. Every glow's
/// cycle divides it.
pub const BEATS: u8 = 8;

/// What a glow shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A torch's flame, anchored on the wall at the middle of its cup.
    Flame,
}

impl Kind {
    /// The frame of this kind's cycle on `beat`, which repeats.
    pub fn frame(self, beat: u8) -> u8 {
        match self {
            Kind::Flame => beat % flame::FRAMES,
        }
    }

    /// This kind's picture on `beat`, anchored on its glow's point of the floor.
    pub fn sprite(self, palette: &Palette, scale: Scale, beat: u8) -> Sprite {
        match self {
            Kind::Flame => flame::sprite(palette, scale, self.frame(beat)),
        }
    }
}

/// One glow: what it shows, the point of the floor it is anchored on, in
/// tiles, and the front edge of what it belongs to, which orders it against
/// the agents and furniture around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub kind: Kind,
    pub at: (f32, f32),
    pub front: f32,
}

/// Every glow in `layout`'s room.
pub fn of(layout: &Layout) -> Vec<Glow> {
    room_shell::torches(layout)
        .into_iter()
        .map(|x| Glow {
            kind: Kind::Flame,
            at: (x, 0.0),
            front: 0.0,
        })
        .collect()
}
