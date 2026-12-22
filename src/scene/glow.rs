//! Small pictures that change from beat to beat over a room's cached layers.
//!
//! A room's layout lists its glows once. Each frame draws every glow on the
//! beat, so the cached background and overlays stay still.

mod flame;

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::P3;
use crate::scene::room_shell;

/// How many beats it takes every glow's cycle to repeat. Each cycle's length
/// divides it.
pub const BEATS: u8 = flame::FRAMES;

/// What a glow shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A torch's flame, burning up from the middle of its cup.
    Flame,
}

impl Kind {
    /// How many frames this kind's cycle has.
    fn frames(self) -> u8 {
        match self {
            Kind::Flame => flame::FRAMES,
        }
    }

    /// The frame of this kind's cycle on `beat`, which repeats.
    pub fn frame(self, beat: u8) -> u8 {
        beat % self.frames()
    }

    /// This kind's picture on `beat`, anchored on its glow's point.
    pub fn sprite(self, palette: &Palette, scale: Scale, beat: u8) -> Sprite {
        let frame = self.frame(beat);
        match self {
            Kind::Flame => flame::sprite(palette, scale, frame),
        }
    }
}

/// One glow: what it shows, the point it is anchored on, in tiles, and the
/// front edge of what it belongs to, which orders it against the agents and
/// furniture around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub kind: Kind,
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
