//! Small pictures that change from beat to beat over a room's cached layers.
//!
//! A room's layout lists its glows once. Each frame draws every glow on the
//! beat, so the cached background and overlays stay still.

use image::RgbaImage;

use crate::scene::avatar::draw::Sprite;
use crate::scene::camera::{Scale, TILE_W, TILE_Z};
use crate::scene::flame;
use crate::scene::holiday::christmas;
use crate::scene::layout::Layout;
use crate::scene::palette::Palette;
use crate::scene::raster::{Projection, Raster};
use crate::scene::room_shell;

/// How many beats a glow's animation takes to repeat, at most. Every glow's
/// cycle divides it.
pub const BEATS: u8 = 8;

/// What a glow shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A torch's flame, anchored on the wall at the middle of its cup.
    Flame,

    /// The fairy lights of one swag of the Christmas garland, anchored on the
    /// wall at the swag's middle.
    Bulbs,

    /// Snow falling past a window, anchored on the wall at the window's middle.
    Flakes,

    /// The lights on the Christmas tree, anchored at the middle of its foot.
    TreeLights,
}

impl Kind {
    /// How many frames this kind's cycle has.
    fn frames(self) -> u8 {
        match self {
            Kind::Flame => flame::FRAMES,
            Kind::Bulbs | Kind::TreeLights => christmas::LIGHT_FRAMES,
            Kind::Flakes => christmas::FLAKE_FRAMES,
        }
    }

    /// The frame of this kind's cycle on `beat`, which repeats.
    pub fn frame(self, beat: u8) -> u8 {
        beat % self.frames()
    }

    /// This kind's picture on `beat`, anchored on its glow's point of the floor.
    pub fn sprite(self, palette: &Palette, scale: Scale, beat: u8) -> Sprite {
        let frame = self.frame(beat);
        match self {
            Kind::Flame => flame::sprite(palette, scale, frame),
            Kind::Bulbs => christmas::bulbs(palette, scale, frame),
            Kind::Flakes => christmas::flakes(palette, scale, frame),
            Kind::TreeLights => christmas::tree_lights(palette, scale, frame),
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
    let flames = room_shell::torches(layout).into_iter().map(|x| Glow {
        kind: Kind::Flame,
        at: (x, 0.0),
        front: 0.0,
    });
    let holiday = layout.camera.holiday.map(|h| h.glows(layout));
    flames.chain(holiday.into_iter().flatten()).collect()
}

/// A sprite of the strip of wall between heights `z0` and `z1`, `across`
/// tiles either side of its anchor, which is on the floor line below the
/// strip's middle. `draw` draws in tiles about the anchor.
pub fn band(
    palette: &Palette,
    scale: Scale,
    across: f32,
    (z0, z1): (f32, f32),
    draw: impl FnOnce(&mut Raster),
) -> Sprite {
    let s = scale.px();
    let half = (across * TILE_W * s).ceil() as u32;
    let top = (z1 * TILE_Z * s).ceil() as u32;
    let height = (top as f32 - z0 * TILE_Z * s).ceil() as u32 + 1;
    let mut image = RgbaImage::new(2 * half, height);
    let origin = (half as f32, top as f32);
    let projection = Projection { origin, scale };
    draw(&mut Raster::new(&mut image, projection, palette));
    Sprite {
        image,
        anchor: (i64::from(half), i64::from(top)),
    }
}
