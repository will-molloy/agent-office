//! The half court and its hoop, and where everything on it stands.
//!
//! Points on the court are in tiles from its back-middle, the foot of the
//! backboard, with `x` across and `y` growing towards the viewer.

use crate::scene::layout::Tiles;
use crate::scene::raster::{P3, Raster, Rgb, blend, dark, light};

/// The court's width across and depth down, in tiles.
pub const SIZE: (f32, f32) = (3.2, 2.7);

/// How far in from the baseline the hoop's pole stands, so the backboard
/// stays below the top of the court's cell.
const STAND: f32 = 0.85;

/// A point on the court.
pub type Pt = (f32, f32);

/// Where the middle of the rim is, and how high it is.
pub const RIM: Pt = (0.0, STAND + 0.52);
pub const RIM_Z: f32 = 1.3;

/// How far from the rim's middle its ring reaches.
const RIM_HALF: f32 = 0.15;

/// The net's length, and how far its mouth narrows.
pub const NET_LENGTH: f32 = 0.34;
const NET_NARROW: f32 = 0.06;

/// The places each player takes its shots from. The first player's are on
/// the left and the second's are on the right, and the first of each is
/// where that player's place is.
pub const SPOTS: [[Pt; 3]; 2] = [
    [(-1.05, 1.85), (-0.6, 2.25), (-0.3, 2.1)],
    [(1.05, 1.85), (0.6, 2.25), (0.3, 2.1)],
];

/// Where a rebounder stands, for a ball that went in and for one that missed.
pub const REBOUND_IN: [Pt; 2] = [(-0.55, 1.75), (0.55, 1.75)];
pub const REBOUND_OFF: [Pt; 2] = [(-0.9, 1.75), (0.9, 1.75)];

/// Where the ball comes to rest from where a rebounder stands: on its right.
pub const BALL_BESIDE: Pt = (0.3, 0.08);

const BASE: Rgb = (66, 98, 128);
const PAINT: Rgb = (150, 72, 58);
const LINE: Rgb = (230, 228, 216);
const BOARD: Rgb = (238, 238, 232);
const STEEL: Rgb = (96, 102, 114);
const PAD: Rgb = (44, 58, 96);
const RIM_COLOUR: Rgb = (232, 96, 28);
const NET_COLOUR: Rgb = (244, 244, 238);

/// Where the court's back-middle is, for a court standing on `foot`.
pub fn origin(foot: Tiles) -> Pt {
    ((foot.x0 + foot.x1) / 2.0, foot.y0)
}

/// The width of a line one art pixel thick, in screen pixels.
fn thin(r: &Raster) -> i64 {
    r.projection.scale.px().round().max(1.0) as i64
}

/// Draws a line on the floor from `a` to `b`, with the court at `o`.
fn paint(r: &mut Raster, o: Pt, a: Pt, b: Pt, colour: Rgb) {
    let at = |(x, y): Pt| r.projection.project((o.0 + x, o.1 + y, 0.0));
    let (from, to, width) = (at(a), at(b), thin(r));
    r.line(from, to, width, colour);
}

/// Draws the part of a circle round `centre` from angle `from` to `to`, in
/// radians with 0 pointing right and growing towards the viewer.
fn arc(r: &mut Raster, o: Pt, centre: Pt, radius: f32, (from, to): (f32, f32), colour: Rgb) {
    let steps = 24;
    let point = |i: usize| {
        let a = from + (to - from) * i as f32 / steps as f32;
        (centre.0 + radius * a.cos(), centre.1 + radius * a.sin())
    };
    for i in 0..steps {
        paint(r, o, point(i), point(i + 1), colour);
    }
}

/// The court painted on the floor, and the hoop standing at its back, drawn
/// with the court's back-middle at `o`.
pub fn draw(r: &mut Raster, o: Pt) {
    floor(r, o);
    hoop(r, o);
}

fn floor(r: &mut Raster, o: Pt) {
    let (w, d) = SIZE;
    let (x0, x1) = (o.0 - w / 2.0, o.0 + w / 2.0);
    r.flat((x0, x1), (o.1, o.1 + d), 0.0, BASE);
    let key = (1.65, 0.5);
    r.flat((o.0 - key.1, o.0 + key.1), (o.1, o.1 + key.0), 0.0, PAINT);

    // The sidelines and the front line.
    let (l, rt, back, front) = (-w / 2.0, w / 2.0, 0.0, d);
    for (a, b) in [
        ((l, back), (l, front)),
        ((rt, back), (rt, front)),
        ((l, front), (rt, front)),
        ((l, back), (rt, back)),
    ] {
        paint(r, o, a, b, LINE);
    }

    // The key, the free throw line and the half circle in front of it.
    paint(r, o, (-key.1, back), (-key.1, key.0), LINE);
    paint(r, o, (key.1, back), (key.1, key.0), LINE);
    paint(r, o, (-key.1, key.0), (key.1, key.0), LINE);
    let pi = std::f32::consts::PI;
    arc(r, o, (0.0, key.0), key.1, (0.0, pi), LINE);

    // The three point line.
    let radius = 1.35;
    paint(r, o, (-radius, back), (-radius, RIM.1), LINE);
    paint(r, o, (radius, back), (radius, RIM.1), LINE);
    arc(r, o, RIM, radius, (0.0, pi), LINE);
}

/// A pole on a padded base, a backboard with a rim and a net.
fn hoop(r: &mut Raster, o: Pt) {
    let (x, y) = (o.0, o.1 + STAND);
    r.cuboid((x - 0.3, x + 0.3), (y + 0.0, y + 0.3), (0.0, 0.2), PAD);
    r.on_front(y + 0.3, (x - 0.3, x + 0.3), (0.12, 0.16), light(PAD));
    r.cuboid(
        (x - 0.05, x + 0.05),
        (y + 0.08, y + 0.18),
        (0.2, 1.4),
        STEEL,
    );
    r.cuboid(
        (x - 0.46, x + 0.46),
        (y + 0.18, y + 0.24),
        (1.16, 1.76),
        dark(STEEL),
    );
    r.on_front(y + 0.24, (x - 0.42, x + 0.42), (1.2, 1.72), BOARD);
    let target = ((x - 0.18, x + 0.18), (1.26, 1.5));
    for (xs, zs) in [
        (target.0, (target.1.0, target.1.0 + 0.025)),
        (target.0, (target.1.1 - 0.025, target.1.1)),
        ((target.0.0, target.0.0 + 0.025), target.1),
        ((target.0.1 - 0.025, target.0.1), target.1),
    ] {
        r.on_front(y + 0.241, xs, zs, (214, 60, 48));
    }
    r.cuboid(
        (x - 0.05, x + 0.05),
        (y + 0.24, y + 0.38),
        (RIM_Z - 0.03, RIM_Z),
        STEEL,
    );
    rim(r, o);
    net(r, o, 0.0);
}

/// The ring of the rim, seen from the front and above.
pub fn rim(r: &mut Raster, o: Pt) {
    let (cx, cy) = (o.0 + RIM.0, o.1 + RIM.1);
    let width = (r.projection.scale.px() * 0.7).round().max(1.0) as i64;
    let proj = r.projection;
    let corner = |dx: f32, dy: f32| proj.project((cx + dx, cy + dy, RIM_Z));
    let h = RIM_HALF;
    for (a, b) in [
        ((-h, -h), (h, -h)),
        ((h, -h), (h, h)),
        ((h, h), (-h, h)),
        ((-h, h), (-h, -h)),
    ] {
        let (from, to) = (corner(a.0, a.1), corner(b.0, b.1));
        r.line(from, to, width, RIM_COLOUR);
    }
}

/// The net hanging under the rim, whose lower end swings `swing` tiles
/// across.
pub fn net(r: &mut Raster, o: Pt, swing: f32) {
    let (cx, cy) = (o.0 + RIM.0, o.1 + RIM.1);
    let h = RIM_HALF;
    let proj = r.projection;
    let at = |x: f32, y: f32, z: f32| -> (f32, f32) { proj.project((cx + x, cy + y, z)) };
    let strands = 4;
    let bottom = RIM_Z - NET_LENGTH;
    let narrow = h - NET_NARROW;
    let width = (r.projection.scale.px() * 0.5).round().max(1.0) as i64;
    let top = |i: usize| -h + 2.0 * h * i as f32 / strands as f32;
    let low = |i: usize| swing - narrow + 2.0 * narrow * i as f32 / strands as f32;
    for i in 0..strands {
        let (a, b) = (at(top(i), h, RIM_Z), at(low(i + 1), narrow, bottom));
        r.line(a, b, width, NET_COLOUR);
        let (a, b) = (at(top(i + 1), h, RIM_Z), at(low(i), narrow, bottom));
        r.line(a, b, width, NET_COLOUR);
    }
    let middle = RIM_Z - NET_LENGTH * 0.45;
    let side = (h + narrow) / 2.0 - 0.01;
    let (a, b) = (
        at(-side + swing / 2.0, side, middle),
        at(side + swing / 2.0, side, middle),
    );
    r.line(a, b, width, NET_COLOUR);
    let (a, b) = (at(low(0), narrow, bottom), at(low(strands), narrow, bottom));
    r.line(a, b, width, NET_COLOUR);
}

/// A point of the court as the raster sees it, for drawing the ball over it.
pub fn at(o: Pt, (x, y, z): P3) -> P3 {
    (o.0 + x, o.1 + y, z)
}

/// The colour of the shadow a ball throws on the court.
pub fn shadow() -> Rgb {
    blend(BASE, (0, 0, 0), 4)
}
