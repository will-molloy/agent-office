//! A Santa hat on every agent's head.
//!
//! The white brim wraps the crown, so it hides the top of the hair or a
//! robot's casing, and a red cone rises from it. The cone's tip droops to one
//! side with a white bobble, behind the head when it is turned and to the
//! viewer's right when it faces towards or away from the viewer.

use crate::scene::avatar::headwear::Headwear;
use crate::scene::layout::Facing;
use crate::scene::raster::{P3, Raster, Rgb};

/// The cone's front face and its top, which is lighter but still red.
const RED: Rgb = (200, 28, 36);
const RED_TOP: Rgb = (228, 52, 58);

/// The cone's drooping tip.
const TIP: Rgb = (166, 20, 30);
const TIP_TOP: Rgb = (198, 40, 46);

const WHITE: Rgb = (246, 246, 250);

pub static SANTA: Headwear = Headwear {
    name: "santa-hat",
    draw,
};

/// How far the brim reaches either side of the head's middle, in tiles, and
/// how far it reaches in front of and behind it.
const BRIM_X: f32 = 0.19;
const BRIM_Y: (f32, f32) = (-0.16, 0.145);

/// How far the brim sinks into the crown, and how tall it is.
const SINK: f32 = 0.04;
const BRIM_Z: f32 = 0.09;

/// The cone's steps, from the brim up: how tall each is, how far it reaches
/// either side of its middle and front to back, and how far along the droop
/// it sits, as a share of `DROOP`.
const STEPS: [(f32, f32, f32, f32); 3] = [
    (0.09, 0.14, 0.11, 0.0),
    (0.08, 0.1, 0.09, 0.45),
    (0.07, 0.065, 0.065, 1.0),
];

/// How far the tip droops to one side, in tiles.
const DROOP: f32 = 0.11;

/// Which way the hat droops, as a sign across the screen. A head turned to
/// one side droops behind it, and one turned to or from the viewer to the right.
fn lean(facing: Facing) -> f32 {
    match facing {
        Facing::Left => 1.0,
        Facing::Right => -1.0,
        Facing::Down | Facing::Up => 1.0,
    }
}

/// A box with its own colours for its front face and its top.
fn block(r: &mut Raster, xs: (f32, f32), ys: (f32, f32), zs: (f32, f32), (front, top): (Rgb, Rgb)) {
    r.on_front(ys.1, xs, zs, front);
    r.flat(xs, ys, zs.1, top);
}

fn draw(r: &mut Raster, facing: Facing, (x, y, crown): P3) {
    let lean = lean(facing);
    let base = crown - SINK;
    r.cuboid(
        (x - BRIM_X, x + BRIM_X),
        (y + BRIM_Y.0, y + BRIM_Y.1),
        (base, base + BRIM_Z),
        WHITE,
    );
    let mut z = base + BRIM_Z;
    for (i, (height, half_x, half_y, along)) in STEPS.into_iter().enumerate() {
        let middle = x + lean * DROOP * along;
        let colours = if i + 1 == STEPS.len() {
            (TIP, TIP_TOP)
        } else {
            (RED, RED_TOP)
        };
        let (xs, ys) = ((middle - half_x, middle + half_x), (y - half_y, y + half_y));
        block(r, xs, ys, (z, z + height), colours);
        z += height;
    }

    // The bobble hangs from the tip.
    let bobble = x + lean * DROOP * 1.9;
    let (xs, ys) = ((bobble - 0.055, bobble + 0.055), (y - 0.055, y + 0.055));
    r.cuboid(xs, ys, (z - 0.16, z - 0.04), WHITE);
}

#[cfg(test)]
mod tests {
    use image::RgbaImage;

    use super::*;
    use crate::scene::avatar::draw::{Colours, Look, Pose, sprite};
    use crate::scene::camera::Scale;
    use crate::scene::layout::Game;
    use crate::scene::raster::light;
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

    const FACINGS: [Facing; 4] = [Facing::Down, Facing::Up, Facing::Left, Facing::Right];

    fn picture(look: &Look) -> RgbaImage {
        sprite(&DEFAULT.palette, Scale(64), look).image
    }

    fn colour(pixel: &image::Rgba<u8>) -> Rgb {
        (pixel.0[0], pixel.0[1], pixel.0[2])
    }

    /// Each of the hat's pixels, which differ from the same look bare, as
    /// its row, column and colour.
    fn hat_pixels(look: &Look) -> Vec<(u32, u32, Rgb)> {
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

    fn looks() -> impl Iterator<Item = Look> {
        [false, true].into_iter().flat_map(|robot| {
            POSES.into_iter().flat_map(move |pose| {
                FACINGS.into_iter().map(move |facing| Look {
                    colours: Colours::of(5, robot),
                    pose,
                    facing,
                    frame: 1,
                    selected: false,
                    drink: None,
                    act: None,
                    headwear: Some(&SANTA),
                })
            })
        })
    }

    #[test]
    fn a_hat_is_red_with_a_white_brim_and_bobble_and_never_pink() {
        let palette = [RED, RED_TOP, TIP, TIP_TOP, WHITE, light(WHITE)];
        for look in looks() {
            let pixels = hat_pixels(&look);
            let colours: Vec<Rgb> = pixels.iter().map(|p| p.2).collect();
            let count = |c: Rgb| colours.iter().filter(|&&x| x == c).count();
            let what = format!(
                "{:?} {:?} robot {}",
                look.pose, look.facing, look.colours.robot
            );

            let odd: Vec<_> = colours.iter().filter(|c| !palette.contains(c)).collect();
            assert!(odd.is_empty(), "{what}: {odd:?}");
            let red = count(RED) + count(RED_TOP) + count(TIP) + count(TIP_TOP);
            let white = count(WHITE) + count(light(WHITE));
            assert!(red >= 150, "{what}: {red} red pixels");
            assert!(white >= 150, "{what}: {white} white pixels");
            assert!(
                red < white * 3,
                "{what}: the red is the body, not the whole hat"
            );
        }
    }

    #[test]
    fn a_hat_stands_above_the_eyes_and_leaves_them_showing() {
        let eyes = DEFAULT.palette.dark;
        for look in looks().filter(|l| l.facing != Facing::Up) {
            let bare = picture(&Look {
                headwear: None,
                ..look
            });
            let hatted = picture(&look);
            let dark = |image: &RgbaImage| {
                let found = image.enumerate_pixels().filter(|(.., p)| colour(p) == eyes);
                found.map(|(x, y, _)| (y, x)).collect::<Vec<_>>()
            };
            let top_eye = dark(&bare).into_iter().map(|(y, _)| y).min().unwrap();
            let lowest_hat = hat_pixels(&look).iter().map(|p| p.0).max().unwrap();

            let what = format!(
                "{:?} {:?} robot {}",
                look.pose, look.facing, look.colours.robot
            );
            assert!(lowest_hat < top_eye, "{what}: hat down to row {lowest_hat}");
            assert_eq!(dark(&hatted), dark(&bare), "{what}");
        }
    }
}
