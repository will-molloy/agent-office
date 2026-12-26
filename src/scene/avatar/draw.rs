//! How an avatar looks and holds itself, its sprite, and the ring and arrow
//! that mark the selected one.

use image::RgbaImage;

use crate::scene::acts::Act;
use crate::scene::avatar::pose::draw_avatar;
use crate::scene::camera::{Camera, Scale, TILE_D, TILE_W, TILE_Z};
use crate::scene::layout::{Drink, Facing, Game};
use crate::scene::raster::{DARK, HIGHLIGHT, METAL, P3, Projection, Raster, Rgb};

#[rustfmt::skip]
const HAIR: [Rgb; 6] = [(90, 58, 26), (34, 34, 40), (232, 192, 80), (200, 96, 42), (160, 160, 168), (59, 36, 18)];
#[rustfmt::skip]
const SHIRTS: [Rgb; 6] = [(74, 140, 255), (224, 72, 72), (60, 179, 113), (155, 89, 182), (255, 159, 64), (32, 178, 170)];
const SKINS: [Rgb; 4] = [
    (242, 192, 154),
    (198, 134, 66),
    (141, 85, 36),
    (255, 219, 172),
];
const ROBOT_SKIN: Rgb = (184, 192, 204);
const ROBOT_HAIR: Rgb = (122, 128, 144);
const ANTENNA_TIP: Rgb = (240, 90, 80);

/// An agent's height to the top of its hair, in tiles.
pub const AVATAR_Z: f32 = 1.42;

/// Sprite margins round the feet, in tiles: across, above and below. An
/// acting agent's sprite reaches further, for what it holds out, up to a
/// dart in the board from the throwing line.
const SPRITE_HALF: f32 = 0.75;
pub const SPRITE_UP: f32 = AVATAR_Z + 0.75;
const ACT_HALF: f32 = 1.05;
const ACT_UP: f32 = 1.3 + 1.5 + 0.1;
const SPRITE_DOWN: f32 = 0.6;

/// An avatar's colours. Subagents are robots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Colours {
    pub hair: Rgb,
    pub shirt: Rgb,
    pub skin: Rgb,
    pub robot: bool,
}

impl Colours {
    pub fn of(seed: u64, robot: bool) -> Colours {
        let pick = |n: usize, shift: u32| (seed >> shift) as usize % n;
        let shirt = SHIRTS[pick(SHIRTS.len(), 0)];
        let (hair, skin) = match robot {
            true => (ROBOT_HAIR, ROBOT_SKIN),
            false => (HAIR[pick(HAIR.len(), 8)], SKINS[pick(SKINS.len(), 16)]),
        };
        Colours {
            hair,
            shirt,
            skin,
            robot,
        }
    }
}

/// The head of an agent that looks like `look` and faces `facing`, on its
/// neck at `(x, y, neck)`, with its eyes `closed` or open.
pub fn head(r: &mut Raster, colours: Colours, facing: Facing, (x, y, neck): P3, closed: bool) {
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
    let (h0, h1) = (neck, neck + 0.3);
    r.cuboid(
        (x - 0.15, x + 0.15),
        (y - 0.13, y + 0.13),
        (h0, h1),
        colours.skin,
    );
    let face = y + 0.13;
    let e = (r.projection.scale.px() * 0.6).max(1.0) as i64;
    let mut eye = |ex: f32| {
        let (px, py) = r.projection.project((ex, face, h0 + 0.17));
        let (px, py) = (px.floor() as i64 - e / 2, py.floor() as i64);
        match closed {
            true => r.rect((px, py - e / 2), (e, (e / 2).max(1)), DARK),
            false => r.rect((px, py - e), (e, e + e / 2), DARK),
        }
    };
    match facing {
        Facing::Down => [x - 0.06, x + 0.07].into_iter().for_each(&mut eye),
        Facing::Left | Facing::Right => eye(x + 0.08 * toward),
        Facing::Up => {}
    }
    if colours.robot {
        let stalk = (h1, h1 + 0.14);
        r.cuboid((x - 0.02, x + 0.02), (y - 0.02, y + 0.02), stalk, METAL);
        let tip = (h1 + 0.14, h1 + 0.2);
        r.cuboid((x - 0.04, x + 0.04), (y - 0.04, y + 0.04), tip, ANTENNA_TIP);
        if facing == Facing::Up {
            r.on_front(face, (x - 0.1, x + 0.1), (h0 + 0.08, h0 + 0.22), METAL);
        }
        return;
    }
    let hair = (h1 - 0.07, h1 + 0.05);
    r.cuboid(
        (x - 0.16, x + 0.16),
        (y - 0.15, y + 0.14),
        hair,
        colours.hair,
    );
    let back = match facing {
        Facing::Down => None,
        Facing::Up => Some(((x - 0.16, x + 0.16), h0 + 0.02)),
        Facing::Left => Some(((x + 0.0, x + 0.16), h0 + 0.05)),
        Facing::Right => Some(((x - 0.16, x), h0 + 0.05)),
    };
    if let Some((xs, z)) = back {
        r.on_front(face + 0.01, xs, (z, h1 - 0.07), colours.hair);
    }
}

/// How an agent holds itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    /// Sitting at a desk.
    Desk,

    /// Sitting sideways on a couch, facing the couch across the coffee table.
    Couch,

    /// Standing, at a prop or a drinks machine.
    Stand,

    /// Standing at a game table, holding its paddle or cue ready while it waits for a partner.
    Play(Game),

    /// Walking, stepping through the walk cycle's four frames.
    Walk,

    /// Taking a drink from the coffee machine or the water cooler.
    Grab,
}

/// How an avatar looks in one frame, apart from where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    pub colours: Colours,
    pub pose: Pose,
    pub facing: Facing,

    /// Which of the four animation frames to show. Eyes close on the last.
    pub frame: u8,
    pub selected: bool,

    /// The cup or bottle in its hand.
    pub drink: Option<Drink>,

    /// What it does at its place, drawn over its pose.
    pub act: Option<Act>,
}

/// A small picture placed with its anchor pixel on a point of the floor.
pub struct Sprite {
    pub image: RgbaImage,
    pub anchor: (i64, i64),
}

impl Sprite {
    /// Its top-left corner with its anchor on `point`.
    pub fn at(&self, (x, y): (i64, i64)) -> (i64, i64) {
        (x - self.anchor.0, y - self.anchor.1)
    }
}

/// The pixels round a sprite's anchor that are worth drawing, with the right
/// and bottom exclusive. A sprite holds only its part inside its window, so
/// one drawn close up is no bigger than the panel it shows in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Window {
    left: i64,
    top: i64,
    right: i64,
    bottom: i64,
}

impl Window {
    /// All of a sprite.
    pub const ALL: Window = Window {
        left: i64::MIN,
        top: i64::MIN,
        right: i64::MAX,
        bottom: i64::MAX,
    };

    /// What `camera`'s picture shows, above the floor's front edge, of a
    /// sprite with its anchor at `(x, y)`.
    pub fn of(camera: &Camera, (x, y): (i64, i64)) -> Window {
        let bottom = camera.front_edge().min(i64::from(camera.height));
        Window {
            left: -x,
            top: -y,
            right: i64::from(camera.width) - x,
            bottom: bottom - y,
        }
    }

    /// The pixels in both windows.
    fn and(self, other: Window) -> Window {
        Window {
            left: self.left.max(other.left),
            top: self.top.max(other.top),
            right: self.right.min(other.right),
            bottom: self.bottom.min(other.bottom),
        }
    }

    /// The sprite `draw` draws about its anchor at `scale`, in this window.
    /// Its picture has no pixels when the window is empty.
    fn sprite(self, scale: Scale, draw: impl FnOnce(&mut Raster)) -> Sprite {
        let anchor = (-self.left, -self.top);
        if self.left >= self.right || self.top >= self.bottom {
            let image = RgbaImage::new(0, 0);
            return Sprite { image, anchor };
        }
        let (width, height) = (self.right - self.left, self.bottom - self.top);
        let mut image = RgbaImage::new(width as u32, height as u32);
        let origin = (anchor.0 as f32, anchor.1 as f32);
        draw(&mut Raster::new(&mut image, Projection { origin, scale }));
        Sprite { image, anchor }
    }
}

/// The part in `window` of a sprite at `scale` reaching `across` either side
/// of its anchor, `up` above it and `down` below it, in tiles, drawn about
/// the anchor.
pub fn canvas(
    scale: Scale,
    (across, up, down): (f32, f32, f32),
    window: Window,
    draw: impl FnOnce(&mut Raster),
) -> Sprite {
    let s = scale.px();
    let half = (across * TILE_W * s).ceil() as i64;
    let whole = Window {
        left: -half,
        top: -((up * TILE_Z * s).ceil() as i64),
        right: half,
        bottom: (down * TILE_D * s).ceil() as i64,
    };
    whole.and(window).sprite(scale, draw)
}

/// An agent's picture at `scale`, its anchor at its feet, as far as `window` shows it.
pub fn sprite(scale: Scale, look: &Look, window: Window) -> Sprite {
    let (across, up) = match look.act {
        Some(_) => (ACT_HALF, ACT_UP),
        None => (SPRITE_HALF, SPRITE_UP),
    };
    canvas(scale, (across, up, SPRITE_DOWN), window, |r| {
        if look.selected {
            let (outer, inner) = (0.42, 0.33);
            r.flat((-outer, outer), (-outer, -inner), 0.0, HIGHLIGHT);
            r.flat((-outer, outer), (inner, outer), 0.0, HIGHLIGHT);
            r.flat((-outer, -inner), (-outer, outer), 0.0, HIGHLIGHT);
            r.flat((inner, outer), (-outer, outer), 0.0, HIGHLIGHT);
        }
        draw_avatar(r, look);
    })
}

/// The arrow over the selected agent, its anchor at the agent's feet, as far
/// as `window` shows it.
pub fn arrow(scale: Scale, window: Window) -> Sprite {
    let t = i64::from(scale.block()).max(2);
    let lift = ((AVATAR_Z + 0.2) * TILE_Z * scale.px()) as i64;
    let (left, top) = (-(5 * t / 2), -(3 * t + lift));
    let whole = Window {
        left,
        top,
        right: left + 5 * t,
        bottom: top + 3 * t,
    };
    let seen = whole.and(window);
    seen.sprite(scale, |r| {
        for (row, width) in [5, 3, 1].into_iter().enumerate() {
            let x = left + (5 - width) * t / 2 - seen.left;
            let y = top + row as i64 * t - seen.top;
            r.rect((x, y), (width * t, t), HIGHLIGHT);
        }
    })
}

/// The pixels a click on an agent with its feet at `feet` lands in: left, top, width and height.
pub fn bounds(camera: &Camera, (fx, fy): (i64, i64)) -> (i64, i64, i64, i64) {
    let s = camera.scale.px();
    let half = (0.3 * TILE_W * s) as i64;
    let up = ((AVATAR_Z + 0.05) * TILE_Z * s) as i64;
    let down = (0.15 * TILE_D * s) as i64;
    (fx - half, fy - up, 2 * half, up + down)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_cuts_a_sprite_to_the_pixels_the_whole_one_has_there() {
        let look = Look {
            colours: Colours::of(1, false),
            pose: Pose::Stand,
            facing: Facing::Down,
            frame: 0,
            selected: true,
            drink: None,
            act: None,
        };
        let window = Window {
            left: -70,
            top: -400,
            right: 90,
            bottom: 20,
        };
        let scale = Scale(200);
        let drawn = |window| [sprite(scale, &look, window), arrow(scale, window)];

        for (whole, cut) in drawn(Window::ALL).iter().zip(drawn(window)) {
            let (x, y) = (
                (whole.anchor.0 - cut.anchor.0) as u32,
                (whole.anchor.1 - cut.anchor.1) as u32,
            );
            let (w, h) = cut.image.dimensions();
            let there = image::imageops::crop_imm(&whole.image, x, y, w, h).to_image();
            assert!(w > 0 && h > 0 && cut.image == there);
        }
    }

    #[test]
    fn robots_have_robot_skin_and_hair() {
        let robot = Colours::of(7, true);

        assert_eq!((robot.hair, robot.skin), (ROBOT_HAIR, ROBOT_SKIN));
        assert_eq!(Colours::of(0x0102_0304, false).hair, HAIR[3]);
    }
}
