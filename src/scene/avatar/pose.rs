//! An avatar drawn as boxes about its feet, doing its act.

use crate::scene::avatar::draw::{Look, Pose, head};
use crate::scene::avatar::outfit::Body;
use crate::scene::desk::work;
use crate::scene::gesture::CHAT;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::forward;
use crate::scene::gesture::{draw as draw_gesture, shape};
use crate::scene::layout::{Drink, Facing};
use crate::scene::raster::{Raster, Rgb, dark};

/// How far a typing agent's forearms reach towards its desk, in tiles.
const TYPING_REACH: f32 = 0.45;

/// How far a kneeling agent's shins trail behind its knees, in tiles.
const SHIN: f32 = 0.2;

/// An agent standing or sitting with its feet at the origin.
pub fn draw_avatar(r: &mut Raster, look: &Look) {
    let Look {
        colours,
        pose,
        facing,
        frame,
        act,
        drink,
        ..
    } = *look;
    let side = matches!(facing, Facing::Left | Facing::Right);
    let toward = if facing == Facing::Left { -1.0 } else { 1.0 };
    let pants = r.theme.outfit.trousers;

    // A couch sitter's feet are at the seat's front edge, and it sits further back.
    let couch = pose == Pose::Couch;
    let (x, y) = (if couch { -0.35 * toward } else { 0.0 }, 0.0);
    let frame = frame % 4;
    let walking = pose == Pose::Walk;
    let sitting = matches!(pose, Pose::Desk | Pose::Couch);

    // An act may lean the upper body forward and down, crouch, and move the hands.
    let shape = act.map(|a| shape(a, facing, frame, sitting));
    let bob = if walking && frame % 2 == 1 { 0.03 } else { 0.0 };
    let crouch = shape.map_or(0.0, |s| s.crouch);
    let hips = if sitting { 0.45 } else { 0.5 } + bob - crouch;
    let thighs = (hips, hips + 0.14);
    match (pose, facing) {
        // Thighs along the seat towards the couch opposite, then shins down to the floor.
        (Pose::Couch, _) => {
            let span = |a: f32, b: f32| (x + a * toward).min(x + b * toward);
            let (t0, s0) = (span(-0.1, 0.36), span(0.24, 0.38));
            r.cuboid((t0, t0 + 0.46), (y - 0.16, y + 0.16), thighs, pants);
            r.cuboid((s0, s0 + 0.14), (y - 0.15, y + 0.15), (0.0, hips), pants);
        }

        // Thighs towards the desk.
        (Pose::Desk, Facing::Up) => {
            r.cuboid((x - 0.16, x + 0.16), (y - 0.22, y + 0.1), thighs, pants)
        }
        (Pose::Desk, _) => r.cuboid((x - 0.16, x + 0.16), (y - 0.1, y + 0.22), thighs, pants),
        _ if crouch > 0.0 => kneel(r, facing, hips, pants),
        _ if side => {
            let stride = match (walking, frame) {
                (true, 0) => 0.09,
                (true, 2) => -0.09,
                _ => 0.0,
            };
            let far = (x - 0.08 - stride, x + 0.05 - stride);
            r.cuboid(far, (y - 0.05, y + 0.05), (0.0, hips), dark(pants));
            let near = (x - 0.05 + stride, x + 0.08 + stride);
            r.cuboid(near, (y - 0.02, y + 0.08), (0.0, hips), pants);
        }
        _ => {
            let lift = |leg: u8| if walking && frame == leg { 0.06 } else { 0.0 };
            r.cuboid(
                (x - 0.15, x - 0.02),
                (y - 0.07, y + 0.07),
                (lift(0), hips),
                pants,
            );
            r.cuboid(
                (x + 0.02, x + 0.15),
                (y - 0.07, y + 0.07),
                (lift(2), hips),
                pants,
            );
        }
    }

    let chest = hips + if sitting { 0.14 } else { 0.0 };
    let (lean, stoop) = shape.map_or((0.0, 0.0), |s| s.lean);
    let (fx, fy) = forward(facing);
    let (x, y) = (x + fx * lean, y + fy * lean);
    let neck = chest + 0.46 - stoop;
    let sleeve = dark(colours.shirt);
    let ctx = act.zip(shape).map(|(act, shape)| Actor {
        x,
        y,
        neck,
        facing,
        frame,
        act,
        shape,
        drink,
        skin: colours.skin,
        sleeve,
    });
    let dress = |r: &mut Raster, at: (f32, f32), half: (f32, f32)| {
        if let Some(over) = r.theme.outfit.over {
            let body = Body {
                facing,
                at,
                chest,
                neck,
                half,
                shirt: colours.shirt,
                robot: colours.robot,
            };
            over(r, &body);
        }
    };
    let hand = |i: usize| ctx.as_ref().and_then(|c| Some((c, c.shape.hands[i]?)));
    if let Some(c) = &ctx {
        draw_gesture(c, r, Layer::Behind);
    }
    let swing = match (walking, frame) {
        (true, 0) => 0.05,
        (true, 2) => -0.05,
        _ => 0.0,
    };
    let typing = match (act.map(|a| a.gesture), frame) {
        (Some(g), 1) if g == work::TYPE => 0.03,
        (Some(g), 3) if g == work::TYPE => -0.03,
        _ => 0.0,
    };
    let reaching = if matches!(frame, 1 | 2) { 0.2 } else { 0.08 };
    let (left_lift, right_lift, reach) = match (pose, facing) {
        (Pose::Desk, Facing::Up) => (typing, -typing, -TYPING_REACH),
        (Pose::Desk, _) => (typing, -typing, TYPING_REACH),
        (Pose::Walk, _) => (swing, -swing, 0.0),
        (Pose::Grab, _) => (0.0, reaching, -0.2),
        (Pose::Couch | Pose::Stand | Pose::Play(_), _) => (0.0, 0.0, 0.0),
    };
    let arm = |r: &mut Raster, left: bool, lift: f32| {
        let xs = if left {
            (x - 0.25, x - 0.18)
        } else {
            (x + 0.18, x + 0.25)
        };
        let ys = (y - 0.05 + reach.min(0.0), y + 0.05 + reach.max(0.0));
        r.cuboid(xs, ys, (neck - 0.3 + lift, neck - 0.04 + lift), sleeve);
    };
    if side {
        // Only the near arm shows from the side, unless an act reaches out with the far one.
        if let Some((c, h)) = hand(1) {
            c.arm(r, 1, h);
        }
        r.cuboid(
            (x - 0.14, x + 0.14),
            (y - 0.1, y + 0.1),
            (chest, neck),
            colours.shirt,
        );
        dress(r, (x, y), (0.14, 0.1));
        match hand(0) {
            Some((c, h)) => c.arm(r, 0, h),
            None => {
                let ax = x - 0.04 * toward + swing * toward;
                let zs = (neck - 0.3, neck - 0.04);
                r.cuboid((ax - 0.04, ax + 0.04), (y + 0.1, y + 0.14), zs, sleeve);
            }
        }
    } else {
        // An act's hands, screen right then screen left, replace the arms
        // they belong to, and reach out in front of the body.
        let sides = [(1, true, left_lift), (0, false, right_lift)];
        for &(i, left, lift) in &sides {
            if facing == Facing::Down && hand(i).is_none() {
                arm(r, left, lift);
            }
        }
        r.cuboid(
            (x - 0.18, x + 0.18),
            (y - 0.1, y + 0.1),
            (chest, neck),
            colours.shirt,
        );
        dress(r, (x, y), (0.18, 0.1));
        for &(i, left, lift) in &sides {
            match hand(i) {
                Some((c, h)) => c.arm(r, i, h),
                None if facing == Facing::Up => arm(r, left, lift),
                None => {}
            }
        }
    }
    if let Some(c) = &ctx {
        draw_gesture(c, r, Layer::Body);
    }
    let shows_drink = act.is_none_or(|a| a.gesture == CHAT);
    if let Some(drink) = drink.filter(|_| shows_drink) {
        let (hx, hy) = match facing {
            Facing::Left | Facing::Right => (x + 0.1 * toward, y + 0.16),
            Facing::Down => (x + 0.22, y + 0.1),
            Facing::Up => (x + 0.22, y - 0.12),
        };
        let z = neck - 0.34;
        let around = |d: f32| ((hx - d, hx + d), (hy - d, hy + d));
        match drink {
            Drink::Coffee => {
                let (xs, ys) = around(0.05);
                r.cuboid(xs, ys, (z, z + 0.13), r.palette.paper);
                let (xs, ys) = around(0.04);
                r.flat(xs, ys, z + 0.13, (110, 70, 40));
            }
            Drink::Water => {
                let (xs, ys) = around(0.04);
                r.cuboid(xs, ys, (z, z + 0.18), (150, 205, 240));
                let (xs, ys) = around(0.02);
                r.cuboid(xs, ys, (z + 0.18, z + 0.22), (60, 120, 210));
            }
        }
    }

    // A player waiting for a partner holds its paddle or cue ready.
    if let (Pose::Play(game), None) = (pose, act) {
        let at = (x, y, neck);
        game.ready(r, facing, at);
    }

    // An act may turn the head, which shifts it across.
    let x = x + shape.map_or(0.0, |s| s.head);
    head(r, colours, facing, (x, y, neck), !walking && frame == 3);
    if let Some(c) = &ctx {
        draw_gesture(c, r, Layer::Front);
    }
}

/// The legs of an agent facing `facing` with its feet at the origin,
/// kneeling with its hips at `hips`: thighs upright, shins flat behind.
fn kneel(r: &mut Raster, facing: Facing, hips: f32, pants: Rgb) {
    let (fx, fy) = forward(facing);
    let (ux, uy) = (fy.abs(), fx.abs());
    let shoe = r.palette.dark;

    // A box from `a` to `b` along the facing, `c` to `d` across it.
    let mut leg = |(a, b): (f32, f32), (c, d): (f32, f32), z: (f32, f32), colour| {
        let p = |f: f32, u: f32| (f * fx + u * ux, f * fy + u * uy);
        let (p0, p1) = (p(a, c), p(b, d));
        r.cuboid(
            (p0.0.min(p1.0), p0.0.max(p1.0)),
            (p0.1.min(p1.1), p0.1.max(p1.1)),
            z,
            colour,
        );
    };
    for across in [(-0.15, -0.02), (0.02, 0.15)] {
        leg((-0.07, 0.07), across, (0.08, hips), pants);
        leg((-SHIN, 0.0), across, (0.0, 0.08), dark(pants));
        leg((-SHIN, 0.05 - SHIN), across, (0.0, 0.1), shoe);
    }
}
