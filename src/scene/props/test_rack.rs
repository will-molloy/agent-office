//! A device test rack.

use crate::scene::props::Against;
use crate::scene::raster::{DARK, METAL, Raster, Rgb, light};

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
    for lx in [x, x + 1.14] {
        r.cuboid((lx, lx + 0.06), (y, y + 0.5), (0.0, TEST_RACK_Z), METAL);
    }
    let top = (TEST_RACK_Z - 0.04, TEST_RACK_Z);
    r.cuboid((x, x + 1.2), (y, y + 0.5), top, light(METAL));
    for (shelf, z) in TEST_SHELVES.into_iter().enumerate() {
        r.cuboid((x, x + 1.2), (y, y + 0.5), (z - 0.04, z), light(METAL));
        for (device, (centre, w, h)) in TEST_DEVICES.into_iter().enumerate() {
            let dx = x + centre - w / 2.0;
            r.cuboid((dx, dx + w), (y + 0.4, y + 0.46), (z, z + h), DARK);
            let screen = ((dx + 0.03, dx + w - 0.03), (z + 0.03, z + h - 0.04));
            r.on_front(y + 0.46, screen.0, screen.1, test_light(shelf, device));
        }
    }
}

pub fn side(r: &mut Raster, w: Against) {
    let (y0, y1) = (w.foot.y0, w.foot.y1);
    let posts = [(0.0, 0.06), (0.44, 0.5)];
    for us in posts {
        w.block(r, us, (y0, y0 + 0.06), (0.0, TEST_RACK_Z), METAL);
    }
    let top = (TEST_RACK_Z - 0.04, TEST_RACK_Z);
    w.block(r, (0.0, 0.5), (y0, y1), top, light(METAL));
    for (shelf, z) in TEST_SHELVES.into_iter().enumerate() {
        w.block(r, (0.0, 0.5), (y0, y1), (z - 0.04, z), light(METAL));
        for (device, (centre, width, h)) in TEST_DEVICES.into_iter().enumerate() {
            let dy = y0 + centre - width / 2.0;
            w.block(r, (0.38, 0.44), (dy, dy + width), (z, z + h), DARK);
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
        w.block(r, us, (y1 - 0.06, y1), (0.0, TEST_RACK_Z), METAL);
    }
}
