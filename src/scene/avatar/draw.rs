//! An avatar drawn as boxes, and the ring and arrow that mark the selected
//! one.

use image::RgbaImage;

use crate::scene::camera::{Camera, Scale, TILE_D, TILE_W, TILE_Z};
use crate::scene::layout::{Facing, Game};
use crate::scene::raster::{DARK, HIGHLIGHT, METAL, Projection, Raster, Rgb, dark};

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
const PANTS: Rgb = (52, 60, 92);
const PADDLE: Rgb = (210, 60, 60);
const CUE: Rgb = (222, 164, 98);

/// An agent's height to the top of its hair, in tiles.
const AVATAR_Z: f32 = 1.42;

/// Sprite margins round the feet, in tiles: across, above and below. An
/// acting agent's sprite reaches further, for what it holds out.
const SPRITE_HALF: f32 = 0.75;
pub const SPRITE_UP: f32 = AVATAR_Z + 0.75;
const ACT_HALF: f32 = 1.05;
const ACT_UP: f32 = 1.3 + 1.5 + 0.1;
const SPRITE_DOWN: f32 = 0.6;

/// How far a typing agent's forearms reach towards its desk, in tiles.
const TYPING_REACH: f32 = 0.45;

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

/// How an agent holds itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    /// Sitting at a desk.
    Desk,

    /// Sitting sideways on a couch, facing the couch across the coffee table.
    Couch,
    Stand,

    /// Standing at a game table with its paddle or cue ready.
    Play(Game),

    /// Walking, stepping through the walk cycle's four frames.
    Walk,
}

/// A short loop of four frames an agent plays where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Type,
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
    pub act: Option<Gesture>,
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

/// A sprite at `scale` reaching `across` either side of its anchor, `up`
/// above it and `down` below it, in tiles, drawn about the anchor.
pub fn canvas(
    scale: Scale,
    (across, up, down): (f32, f32, f32),
    draw: impl FnOnce(&mut Raster),
) -> Sprite {
    let s = scale.px();
    let half = (across * TILE_W * s).ceil() as u32;
    let up = (up * TILE_Z * s).ceil() as u32;
    let down = (down * TILE_D * s).ceil() as u32;
    let mut image = RgbaImage::new(2 * half, up + down);
    let origin = (half as f32, up as f32);
    draw(&mut Raster::new(&mut image, Projection { origin, scale }));
    let anchor = (i64::from(half), i64::from(up));
    Sprite { image, anchor }
}

/// An agent's picture at `scale`, its anchor at its feet.
pub fn sprite(scale: Scale, look: &Look) -> Sprite {
    let (across, up) = match look.act {
        Some(_) => (ACT_HALF, ACT_UP),
        None => (SPRITE_HALF, SPRITE_UP),
    };
    canvas(scale, (across, up, SPRITE_DOWN), |r| {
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

/// The arrow over the selected agent, its anchor at the agent's feet.
pub fn arrow(scale: Scale) -> Sprite {
    let t = i64::from(scale.block()).max(2);
    let mut image = RgbaImage::new((5 * t) as u32, (3 * t) as u32);
    let origin = (0.0, 0.0);
    let mut r = Raster::new(&mut image, Projection { origin, scale });
    for (row, width) in [5, 3, 1].into_iter().enumerate() {
        let corner = ((5 - width) * t / 2, row as i64 * t);
        r.rect(corner, (width * t, t), HIGHLIGHT);
    }
    let lift = ((AVATAR_Z + 0.2) * TILE_Z * scale.px()) as i64;
    let anchor = (5 * t / 2, 3 * t + lift);
    Sprite { image, anchor }
}

/// The pixels a click on an agent with its feet at `feet` lands in: left, top, width and height.
pub fn bounds(camera: &Camera, (fx, fy): (i64, i64)) -> (i64, i64, i64, i64) {
    let s = camera.scale.px();
    let half = (0.3 * TILE_W * s) as i64;
    let up = ((AVATAR_Z + 0.05) * TILE_Z * s) as i64;
    let down = (0.15 * TILE_D * s) as i64;
    (fx - half, fy - up, 2 * half, up + down)
}

/// An agent standing or sitting with its feet at the origin.
fn draw_avatar(r: &mut Raster, look: &Look) {
    let Look {
        colours,
        pose,
        facing,
        frame,
        act,
        ..
    } = *look;
    let side = matches!(facing, Facing::Left | Facing::Right);
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };

    // A couch sitter's feet are at the seat's front edge, and it sits further back.
    let x = if pose == Pose::Couch {
        -0.35 * toward
    } else {
        0.0
    };
    let sitting = matches!(pose, Pose::Desk | Pose::Couch);

    // A walker bobs up on the walk's passing frames, and steps and swings its arms on the others.
    let frame = frame % 4;
    let walking = pose == Pose::Walk;
    let (bob, step) = match (walking, frame) {
        (true, 0) => (0.0, 1.0),
        (true, 2) => (0.0, -1.0),
        (true, _) => (0.03, 0.0),
        (false, _) => (0.0, 0.0),
    };
    let hips = if sitting { 0.45 } else { 0.5 } + bob;
    let thighs = (hips, hips + 0.14);
    match (pose, facing, side) {
        // Thighs along the seat towards the couch opposite, then shins down to the floor.
        (Pose::Couch, ..) => {
            let span = |a: f32, b: f32| (x + a * toward).min(x + b * toward);
            let (t0, s0) = (span(-0.1, 0.36), span(0.24, 0.38));
            r.cuboid((t0, t0 + 0.46), (-0.16, 0.16), thighs, PANTS);
            r.cuboid((s0, s0 + 0.14), (-0.15, 0.15), (0.0, hips), PANTS);
        }

        // Thighs towards the desk.
        (Pose::Desk, Facing::Up, _) => r.cuboid((-0.16, 0.16), (-0.22, 0.1), thighs, PANTS),
        (Pose::Desk, ..) => r.cuboid((-0.16, 0.16), (-0.1, 0.22), thighs, PANTS),
        (_, _, true) => {
            let stride = 0.09 * step;
            let far = (-0.08 - stride, 0.05 - stride);
            r.cuboid(far, (-0.05, 0.05), (0.0, hips), dark(PANTS));
            let near = (-0.05 + stride, 0.08 + stride);
            r.cuboid(near, (-0.02, 0.08), (0.0, hips), PANTS);
        }
        (_, _, false) => {
            let lift = |forward: f32| if step == forward { 0.06 } else { 0.0 };
            r.cuboid((-0.15, -0.02), (-0.07, 0.07), (lift(1.0), hips), PANTS);
            r.cuboid((0.02, 0.15), (-0.07, 0.07), (lift(-1.0), hips), PANTS);
        }
    }

    let chest = hips + if sitting { 0.14 } else { 0.0 };
    let neck = chest + 0.46;
    let sleeve = dark(colours.shirt);
    let typing = match (act, frame) {
        (Some(Gesture::Type), 1) => 0.03,
        (Some(Gesture::Type), 3) => -0.03,
        _ => 0.0,
    };
    let swing = 0.05 * step;
    let (lift, reach) = match (pose, facing) {
        (Pose::Desk, Facing::Up) => (typing, -TYPING_REACH),
        (Pose::Desk, _) => (typing, TYPING_REACH),
        (Pose::Walk, _) => (swing, 0.0),
        (Pose::Couch | Pose::Stand | Pose::Play(_), _) => (0.0, 0.0),
    };
    let arms = |r: &mut Raster| {
        for (xs, lift) in [((-0.25, -0.18), lift), ((0.18, 0.25), -lift)] {
            let ys = (-0.05 + reach.min(0.0), 0.05 + reach.max(0.0));
            r.cuboid(xs, ys, (neck - 0.3 + lift, neck - 0.04 + lift), sleeve);
        }
    };
    if side {
        // Only the near arm shows from the side.
        r.cuboid(
            (x - 0.14, x + 0.14),
            (-0.1, 0.1),
            (chest, neck),
            colours.shirt,
        );
        let ax = x - 0.04 * toward + swing * toward;
        let zs = (neck - 0.3, neck - 0.04);
        r.cuboid((ax - 0.04, ax + 0.04), (0.1, 0.14), zs, sleeve);
    } else {
        // Arms go behind a body facing the viewer, and in front of one facing away.
        if facing == Facing::Down {
            arms(r);
        }
        r.cuboid((-0.18, 0.18), (-0.1, 0.1), (chest, neck), colours.shirt);
        if facing == Facing::Up {
            arms(r);
        }
    }

    // A player waiting for a partner holds its paddle or cue ready.
    match pose {
        Pose::Play(Game::TableTennis) => {
            let (px, py) = (x + 0.24 * toward, 0.12);
            let zs = (neck - 0.15, neck + 0.05);
            r.cuboid((px - 0.07, px + 0.07), (py, py + 0.04), zs, PADDLE);
        }
        Pose::Play(Game::Pool) => {
            let ahead = if facing == Facing::Down { 1.0 } else { -1.0 };
            let from = r.projection.project((x + 0.15, 0.05 * ahead, neck - 0.3));
            let to = r.projection.project((x - 0.2, 0.5 * ahead, 0.76));
            let width = (r.projection.scale.px() / 2.0).max(1.0) as i64;
            r.line(from, to, width, CUE);
        }
        Pose::Desk | Pose::Couch | Pose::Stand | Pose::Walk => {}
    }

    let (h0, h1) = (neck, neck + 0.3);
    r.cuboid((x - 0.15, x + 0.15), (-0.13, 0.13), (h0, h1), colours.skin);
    let face = 0.13;
    let e = (r.projection.scale.px() * 0.6).max(1.0) as i64;
    let closed = !walking && frame == 3;
    let mut eye = |ex: f32| {
        let (px, py) = r.projection.project((ex, face, h0 + 0.17));
        let (px, py) = (px as i64 - e / 2, py as i64);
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
        r.cuboid((x - 0.02, x + 0.02), (-0.02, 0.02), (h1, h1 + 0.14), METAL);
        let tip = (h1 + 0.14, h1 + 0.2);
        r.cuboid((x - 0.04, x + 0.04), (-0.04, 0.04), tip, ANTENNA_TIP);
        if facing == Facing::Up {
            r.on_front(face, (x - 0.1, x + 0.1), (h0 + 0.08, h0 + 0.22), METAL);
        }
        return;
    }
    let hair = (h1 - 0.07, h1 + 0.05);
    r.cuboid((x - 0.16, x + 0.16), (-0.15, 0.14), hair, colours.hair);
    let back = match facing {
        Facing::Down => return,
        Facing::Up => ((x - 0.16, x + 0.16), h0 + 0.02),
        Facing::Left => ((x, x + 0.16), h0 + 0.05),
        Facing::Right => ((x - 0.16, x), h0 + 0.05),
    };
    r.on_front(face + 0.01, back.0, (back.1, h1 - 0.07), colours.hair);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robots_have_robot_skin_and_hair() {
        let robot = Colours::of(7, true);

        assert_eq!((robot.hair, robot.skin), (ROBOT_HAIR, ROBOT_SKIN));
        assert_eq!(Colours::of(0x0102_0304, false).hair, HAIR[3]);
    }
}
