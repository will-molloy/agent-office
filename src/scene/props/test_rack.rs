//! A Test room device test rack, from the front and side on, and what agents do at it.

use crate::scene::gesture;
use crate::scene::gesture::actor::{Actor, Layer};
use crate::scene::gesture::shape::{Moment, Shape};
use crate::scene::props::{Against, Origin, Prop, SideView};
use crate::scene::raster::{Raster, Rgb, light};
use crate::scene::uses::{Action, Uses, act, prop};

/// The test rack's tablet and phone on each shelf: centre along the rack,
/// width and height, in tiles.
const TEST_DEVICES: [(f32, f32, f32); 2] = [(0.32, 0.38, 0.3), (0.88, 0.2, 0.36)];
const TEST_SHELVES: [f32; 2] = [0.5, 0.95];

/// How tall the test rack stands, and the heights of its shelves, in tiles.
const TEST_RACK_Z: f32 = 1.42;

/// A device's screen on the test rack: red for a failing test, green for a passing one.
fn test_light(shelf: usize, device: usize) -> Rgb {
    match (shelf + device) % 3 {
        1 => (230, 80, 70),
        _ => (90, 210, 110),
    }
}

/// An open rack of two shelves, each holding a tablet and a phone under test.
pub fn front(r: &mut Raster, (x, y): (f32, f32)) {
    let p = r.palette;
    for lx in [x, x + 1.14] {
        r.cuboid((lx, lx + 0.06), (y, y + 0.5), (0.0, TEST_RACK_Z), p.metal);
    }
    let top = (TEST_RACK_Z - 0.04, TEST_RACK_Z);
    r.cuboid((x, x + 1.2), (y, y + 0.5), top, light(p.metal));
    for (shelf, z) in TEST_SHELVES.into_iter().enumerate() {
        r.cuboid((x, x + 1.2), (y, y + 0.5), (z - 0.04, z), light(p.metal));
        for (device, (centre, w, h)) in TEST_DEVICES.into_iter().enumerate() {
            let dx = x + centre - w / 2.0;
            r.cuboid((dx, dx + w), (y + 0.4, y + 0.46), (z, z + h), p.dark);
            let screen = ((dx + 0.03, dx + w - 0.03), (z + 0.03, z + h - 0.04));
            r.on_front(y + 0.46, screen.0, screen.1, test_light(shelf, device));
        }
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let p = r.palette;
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let posts = [(0.0, 0.06), (0.44, 0.5)];
    for us in posts {
        w.block(r, us, (y0, y0 + 0.06), (0.0, TEST_RACK_Z), p.metal);
    }
    let top = (TEST_RACK_Z - 0.04, TEST_RACK_Z);
    w.block(r, (0.0, 0.5), (y0, y1), top, light(p.metal));
    for (shelf, z) in TEST_SHELVES.into_iter().enumerate() {
        w.block(r, (0.0, 0.5), (y0, y1), (z - 0.04, z), light(p.metal));
        for (device, (centre, width, h)) in TEST_DEVICES.into_iter().enumerate() {
            let dy = y0 + centre - width / 2.0;
            w.block(r, (0.38, 0.44), (dy, dy + width), (z, z + h), p.dark);
            let screen = ((dy + 0.03, dy + width - 0.03), (z + 0.03, z + h - 0.04));
            w.block(
                r,
                (0.44, 0.45),
                screen.0,
                screen.1,
                test_light(shelf, device),
            );
        }
    }
    for us in posts {
        w.block(r, us, (y1 - 0.06, y1), (0.0, TEST_RACK_Z), p.metal);
    }
}

/// A gesture at the device test rack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gesture {
    PressButtons,
    SwapDevice,
}

pub static PROP: Prop = Prop {
    name: "test rack",
    size: (1.2, 0.5),
    origin: Origin::Corner,
    front,
    side: Some(SideView {
        size: (1.2, 0.5),
        draw: side,
    }),
    uses: USES,
};

const PRESS_BUTTONS: gesture::Gesture = gesture::Gesture::new(
    "test rack: press buttons",
    |m| shape(Gesture::PressButtons, m),
    |a, r, layer| draw(Gesture::PressButtons, a, r, layer),
);

const SWAP_DEVICE: gesture::Gesture = gesture::Gesture::new(
    "test rack: swap device",
    |m| shape(Gesture::SwapDevice, m),
    |a, r, layer| draw(Gesture::SwapDevice, a, r, layer),
);

pub const USES: Uses = prop(
    &[0.32, 0.88],
    &[
        Action::Solo(act(PRESS_BUTTONS, 0.0, 0.3)),
        Action::Solo(act(SWAP_DEVICE, 0.0, 0.3)),
    ],
);

/// How `g` holds the body at `m`.
pub fn shape(g: Gesture, m: &Moment) -> Shape {
    let (f, back) = (m.f, m.back);
    match g {
        Gesture::PressButtons => {
            // Taps the lower device's screen, then the upper one's.
            let s = back - 0.06;
            Shape::one(([s - 0.04, s][f % 2], 0.06, [0.7, 1.12][f / 2]))
        }
        Gesture::SwapDevice => Shape::one(match f {
            0 => (back - 0.08, 0.08, 0.72),
            3 => (back - 0.08, 0.08, 1.06),
            _ => (0.16, 0.12, [0.78, 0.92][f - 1]),
        }),
    }
}

/// Draws what `g` holds or lights up that belongs in `layer`.
pub fn draw(g: Gesture, a: &Actor, r: &mut Raster, layer: Layer) {
    let (f, hand) = (a.f(), a.hand());
    let p = r.palette;
    match (g, layer) {
        (Gesture::PressButtons, Layer::Front) if matches!(f, 1 | 3) => {
            let zs = (hand.2 + 0.03, hand.2 + 0.09);
            a.card(r, (hand.0 + 0.04, hand.1), (0.06, 0.06), zs, p.lit);
        }
        (Gesture::SwapDevice, Layer::Body) => {
            // A phone, held up from one shelf to the other.
            let (df, du, dz) = (hand.0 + 0.03, hand.1, hand.2 - 0.12);
            a.card(r, (df, du), (0.2, 0.05), (dz, dz + 0.34), p.dark);
            let screen = (90, 210, 110);
            a.card(r, (df, du), (0.14, 0.06), (dz + 0.04, dz + 0.3), screen);
        }
        _ => {}
    }
}
