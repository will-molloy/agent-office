//! Small pictures that change from beat to beat over a room's cached layers.
//!
//! A theme says where a room has glows, and the room's layout lists them
//! once. Each frame draws every glow on the beat, so the cached background
//! and overlays stay still.

use std::hash::{Hash, Hasher};

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::Scale;
use crate::scene::raster::P3;
use crate::scene::theme::Theme;

/// How many beats it takes every glow's cycle to repeat. Each cycle's length
/// divides it.
pub const BEATS: u8 = 12;

/// What a glow shows, as a plain value a theme defines in its own folder. It
/// is identified by its name.
#[derive(Debug)]
pub struct Kind {
    name: &'static str,
    frames: u8,
    sprite: fn(&Theme, Scale, u8) -> Sprite,
}

impl Kind {
    /// A kind with `frames` frames, each drawn as `sprite` draws it, anchored
    /// on the glow's point. `frames` must divide `BEATS`.
    pub const fn new(
        name: &'static str,
        frames: u8,
        sprite: fn(&Theme, Scale, u8) -> Sprite,
    ) -> Kind {
        assert!(frames > 0 && BEATS.is_multiple_of(frames));
        Kind {
            name,
            frames,
            sprite,
        }
    }

    /// The frame of its cycle on `beat`, which repeats.
    pub fn frame(&self, beat: u8) -> u8 {
        beat % self.frames
    }

    /// Its picture on `beat`.
    pub fn sprite(&self, theme: &Theme, scale: Scale, beat: u8) -> Sprite {
        (self.sprite)(theme, scale, self.frame(beat))
    }
}

impl PartialEq for Kind {
    fn eq(&self, other: &Kind) -> bool {
        self.name == other.name
    }
}

impl Eq for Kind {}

impl Hash for Kind {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.hash(state);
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
