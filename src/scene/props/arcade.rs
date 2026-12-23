//! An Idle room arcade machine, from the front and side on, and what agents do at it.

use crate::scene::desk::DESK_TOP;
use crate::scene::gesture;
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SHARED_Z, SideView};
use crate::scene::raster::{Raster, Rgb, dark};
use crate::scene::uses::{Action, Uses, act, prop};

const BUTTONS: [Rgb; 3] = [(240, 200, 60), (90, 170, 250), (230, 70, 70)];
const STICK: Rgb = (230, 60, 60);
const ARCADE_SCREEN: Rgb = (30, 40, 80);
const CABINET: Rgb = (88, 60, 150);

/// An arcade cabinet: a lit marquee over the screen, and the controls on a
/// panel standing out in front at desk height.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    let face = y + 0.5;
    r.cuboid((x, x + 0.8), (y, face), (0.0, SHARED_Z), CABINET);
    r.on_front(face, (x + 0.06, x + 0.74), (1.4, 1.54), p.marquee);
    r.on_front(face, (x + 0.16, x + 0.64), (1.44, 1.5), (230, 90, 60));
    r.on_front(face, (x + 0.08, x + 0.72), (0.9, 1.34), p.dark);
    r.on_front(face, (x + 0.12, x + 0.68), (0.94, 1.3), ARCADE_SCREEN);
    for (sx, sz, colour) in [
        (0.2, 1.16, (250, 230, 90)),
        (0.36, 1.18, (240, 100, 200)),
        (0.5, 1.12, (110, 220, 250)),
        (0.3, 1.0, (120, 230, 120)),
    ] {
        r.on_front(face, (x + sx, x + sx + 0.07), (sz, sz + 0.07), colour);
    }
    r.on_front(face, (x + 0.3, x + 0.5), (0.25, 0.5), dark(CABINET));
    r.on_front(face, (x + 0.36, x + 0.44), (0.4, 0.45), (250, 160, 60));
    let panel = (DESK_TOP - 0.1, DESK_TOP);
    r.cuboid((x + 0.02, x + 0.78), (face, y + 0.7), panel, p.dark);
    let (jx, jy) = (x + 0.24, y + 0.6);
    let stick = (DESK_TOP, DESK_TOP + 0.08);
    r.cuboid(
        (jx - 0.015, jx + 0.015),
        (jy - 0.015, jy + 0.015),
        stick,
        p.metal,
    );
    let knob = (DESK_TOP + 0.06, DESK_TOP + 0.12);
    r.cuboid((jx - 0.04, jx + 0.04), (jy - 0.04, jy + 0.04), knob, STICK);
    for (i, colour) in BUTTONS.into_iter().enumerate() {
        let bx = x + 0.44 + i as f32 * 0.1;
        let button = (DESK_TOP, DESK_TOP + 0.02);
        r.cuboid((bx, bx + 0.06), (y + 0.58, y + 0.64), button, colour);
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    w.block(r, (0.0, 0.5), (y0, y1), (0.0, SHARED_Z), CABINET);
    let (a0, a1) = w.out(0.06, 0.44);
    r.on_front(y1, (a0, a1), (0.1, 0.7), dark(CABINET));
    r.on_front(y1, (a0, a1), (0.95, 1.3), (240, 100, 200));
    r.on_front(y1, (a0, a1), (1.02, 1.08), p.marquee);
    w.block(
        r,
        (0.3, 0.56),
        (y0 + 0.06, y1 - 0.06),
        (1.4, 1.54),
        p.marquee,
    );
    w.block(
        r,
        (0.5, 0.54),
        (y0 + 0.08, y1 - 0.08),
        (0.9, 1.34),
        ARCADE_SCREEN,
    );
    w.block(
        r,
        (0.5, 0.7),
        (y0 + 0.02, y1 - 0.02),
        (DESK_TOP - 0.1, DESK_TOP),
        p.dark,
    );
    let jy = y0 + 0.24;
    let stick = (DESK_TOP, DESK_TOP + 0.08);
    w.block(r, (0.585, 0.615), (jy - 0.015, jy + 0.015), stick, p.metal);
    let knob = (DESK_TOP + 0.06, DESK_TOP + 0.12);
    w.block(r, (0.56, 0.64), (jy - 0.04, jy + 0.04), knob, STICK);
    for (i, colour) in BUTTONS.into_iter().enumerate() {
        let by = y0 + 0.44 + i as f32 * 0.1;
        let button = (DESK_TOP, DESK_TOP + 0.02);
        w.block(r, (0.58, 0.64), (by, by + 0.06), button, colour);
    }
}

pub static PROP: Prop = Prop {
    name: "arcade",
    size: (0.8, 0.7),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (0.8, 0.7),
        draw: side,
    }),
    uses: USES,
};

/// How far an arcade player leans in over the controls, in tiles.
const ARCADE_LEAN: f32 = 0.06;

/// A gesture at the arcade machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    Play,
}

const PLAY: gesture::Gesture = gesture::Gesture::bare("arcade: play", |m| shape(Gesture::Play, m));

pub const USES: Uses = prop(&[0.4], &[Action::Solo(act(PLAY, 0.0, 0.2))]);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    match g {
        Gesture::Play => {
            let reach = m.back - ARCADE_LEAN + 0.08;
            let buttons = (reach, 0.13, [0.86, 0.84, 0.86, 0.84][m.f]);
            let stick = (reach, [-0.12, -0.15, -0.12, -0.09][m.f], 0.88);
            Shape::both([buttons, stick]).leaning((ARCADE_LEAN, 0.04))
        }
    }
}
