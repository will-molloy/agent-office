//! An Idle room jukebox, from the front and side on, and what agents do at it.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Play, REACH_BACK, Uses, act, prop};

/// How far back the upper part stands from the face, in tiles.
const JUKEBOX_UPPER: f32 = 0.25;
const RED: Rgb = (230, 80, 70);
const RECORD: Rgb = (60, 30, 40);
const JUKEBOX: Rgb = (150, 70, 50);

/// A jukebox: a cabinet up to desk height with the song selector on top, and
/// a lit arch over its record window behind.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.55;
    let upper = face - JUKEBOX_UPPER;
    r.cuboid((x + 0.06, x + 0.84), (y, upper), (DESK_TOP, 1.38), JUKEBOX);
    r.cuboid((x + 0.18, x + 0.72), (y, upper), (1.38, 1.46), JUKEBOX);
    r.cuboid((x + 0.3, x + 0.6), (y, upper), (1.46, 1.52), JUKEBOX);
    r.on_front(upper, (x + 0.12, x + 0.78), (1.32, 1.4), p.marquee);
    r.on_front(
        upper,
        (x + 0.14, x + 0.76),
        (DESK_TOP + 0.04, 1.3),
        (250, 150, 60),
    );
    r.on_front(upper, (x + 0.2, x + 0.7), (DESK_TOP + 0.08, 1.26), RECORD);
    r.on_front(upper, (x + 0.3, x + 0.6), (0.98, 1.16), p.dark);
    r.on_front(upper, (x + 0.42, x + 0.48), (1.05, 1.09), RED);
    r.cuboid((x, x + 0.9), (y, face), (0.0, DESK_TOP), JUKEBOX);
    r.on_front(face, (x + 0.15, x + 0.75), (0.12, 0.62), RECORD);
    for i in 0..5 {
        let gz = 0.18 + i as f32 * 0.09;
        r.on_front(face, (x + 0.18, x + 0.72), (gz, gz + 0.04), dark(JUKEBOX));
    }
    r.flat(
        (x + 0.12, x + 0.78),
        (upper + 0.06, face - 0.04),
        DESK_TOP,
        p.paper,
    );
    for i in 0..4 {
        let bx = x + 0.18 + i as f32 * 0.15;
        r.flat((bx, bx + 0.08), (face - 0.1, face - 0.05), DESK_TOP, RED);
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let upper = 0.55 - JUKEBOX_UPPER;
    w.block(r, (0.0, 0.55), (y0, y1), (0.0, DESK_TOP), JUKEBOX);
    let (g0, g1) = w.out(0.06, 0.49);
    r.on_front(y1, (g0, g1), (0.12, 0.62), RECORD);
    w.block(
        r,
        (0.0, upper),
        (y0 + 0.06, y1 - 0.06),
        (DESK_TOP, 1.38),
        JUKEBOX,
    );
    w.block(
        r,
        (0.0, upper),
        (y0 + 0.18, y1 - 0.18),
        (1.38, 1.46),
        JUKEBOX,
    );
    w.block(r, (0.0, upper), (y0 + 0.3, y1 - 0.3), (1.46, 1.52), JUKEBOX);

    // Lit tubes up its near side, and the selector on the lower top.
    let (l0, l1) = w.out(0.04, upper - 0.04);
    r.on_front(y1 - 0.06, (l0, l1), (DESK_TOP + 0.04, 1.34), (250, 150, 60));
    let (t0, t1) = w.out(0.1, upper - 0.1);
    r.on_front(y1 - 0.06, (t0, t1), (DESK_TOP + 0.1, 1.28), p.marquee);
    let (s0, s1) = w.out(upper + 0.06, 0.51);
    r.flat((s0, s1), (y0 + 0.12, y0 + 0.78), DESK_TOP, p.paper);
    for i in 0..4 {
        let by = y0 + 0.18 + i as f32 * 0.15;
        let (b0, b1) = w.out(0.45, 0.5);
        r.flat((b0, b1), (by, by + 0.08), DESK_TOP, RED);
    }
}

/// The colours the jukebox's lights chase through.
const LIGHTS: [Rgb; 4] = [
    (250, 90, 90),
    (250, 200, 70),
    (110, 220, 120),
    (110, 170, 250),
];

/// A gesture at the jukebox.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    PickSong,
    Nod,
}

pub static PROP: Prop = Prop {
    name: "jukebox",
    size: (0.9, 0.55),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.9, 0.55),
        draw: side,
    }),
    uses: USES,
};

const PICK_SONG: gesture::Gesture = gesture::Gesture::new(
    "jukebox: pick song",
    |m| shape(Gesture::PickSong, m),
    |a, r, layer| draw(Gesture::PickSong, a, r, layer),
);

const NOD: gesture::Gesture = gesture::Gesture::new(
    "jukebox: nod",
    |m| shape(Gesture::Nod, m),
    |a, r, layer| draw(Gesture::Nod, a, r, layer),
);

pub const USES: Uses = Uses {
    play: Play::Sometimes {
        rest: None,
        first: Some(PICK_SONG),
    },
    ..prop(&[0.45], &[Action::Solo(act(NOD, 0.0, REACH_BACK))])
};

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::PickSong => Shape::one((
            m.back + 0.06,
            [0.08, 0.08, 0.14, 0.14][m.f],
            [0.86, 0.83, 0.86, 0.83][m.f],
        )),
        Gesture::Nod => {
            Shape::one((m.back + 0.04, 0.12, 0.84)).leaning((0.0, [0.0, 0.08][m.f % 2]))
        }
    }
}

/// Draws the jukebox's lights chasing round while it plays, and the
/// button `g` presses, behind the body.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    if layer != Layer::Behind {
        return;
    }
    let (f, hand) = (a.f(), a.hand());
    let face = a.back() + JUKEBOX_UPPER;
    for i in 0..4 {
        let u = -0.27 + i as f32 * 0.15;
        let lit = LIGHTS[(i + f) % LIGHTS.len()];
        a.block(r, (face - 0.01, face), (u, u + 0.09), (1.33, 1.39), lit);
    }
    if g == Gesture::PickSong && f % 2 == 1 {
        let (x, y, _) = a.at(hand.0, hand.1, 0.0);
        r.flat(
            (x - 0.03, x + 0.03),
            (y - 0.03, y + 0.03),
            0.805,
            r.palette.lit,
        );
    }
}
