//! The magnification shared by every room's camera.

use crate::scene::camera::Scale;

/// How many steps double the magnification.
const STEPS_PER_DOUBLING: u8 = 4;

/// How far in the office is zoomed, in equal ratios over the fit each room's
/// camera picks, so every step looks as big as the last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Zoom(u8);

impl Zoom {
    /// No zoom, so each room shows whole.
    pub const FIT: Zoom = Zoom(0);

    /// The deepest zoom, at 128 times the fit, where a keyboard fills its
    /// panel even in a crowded room.
    pub const MAX: Zoom = Zoom(7 * STEPS_PER_DOUBLING);

    /// The deepest zoom a room is framed at before the person zooms, which
    /// keeps some of the room around its agents.
    pub const FRAMED_MAX: Zoom = Zoom(2);

    /// One step deeper, up to `MAX`.
    pub fn deeper(self) -> Zoom {
        Zoom(self.0.saturating_add(1).min(Zoom::MAX.0))
    }

    /// One step shallower, down to `FIT`.
    pub fn shallower(self) -> Zoom {
        Zoom(self.0.saturating_sub(1))
    }

    /// How many panels wide a picture is at this zoom, which is 1 at `FIT`.
    pub fn factor(self) -> f64 {
        (f64::from(self.0) / f64::from(STEPS_PER_DOUBLING)).exp2()
    }

    /// The scale a camera that fits at `fit` shows at this zoom: the nearest
    /// to `factor` times the fit.
    ///
    /// It is never below `fit`, and from one up it stays in quarter steps, so
    /// a tile is a whole number of pixels.
    pub fn scale(self, fit: Scale) -> Scale {
        let scaled = f64::from(fit.0) * self.factor();
        let quarter = Scale::ONE.0 / 4;
        match scaled >= f64::from(Scale::ONE.0) {
            true => Scale((scaled / f64::from(quarter)).round() as u16 * quarter),
            false => Scale(scaled.round() as u16),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deeper_and_shallower_stop_at_the_ends_of_the_range() {
        let deepest = (0..30).fold(Zoom::FIT, |zoom, _| zoom.deeper());
        let shallowest = (0..30).fold(deepest, |zoom, _| zoom.shallower());

        assert_eq!((deepest, deepest.factor()), (Zoom::MAX, 128.0));
        assert_eq!((shallowest, shallowest.factor()), (Zoom::FIT, 1.0));
    }

    #[test]
    fn scale_doubles_every_four_steps_and_keeps_quarter_steps() {
        let at = |fit: u16| [0, 1, 2, 3, 4, 8, 28].map(|n| Zoom(n).scale(Scale(fit)).0);

        assert_eq!(at(16), [16, 20, 24, 28, 32, 64, 2048]);
        assert_eq!(at(48), [48, 56, 68, 80, 96, 192, 6144]);
        assert_eq!(at(128), [128, 152, 180, 216, 256, 512, 16384]);
    }

    #[test]
    fn scale_goes_in_sixteenths_below_one() {
        let at = |fit: u16| [0, 1, 2, 3, 4, 8].map(|n| Zoom(n).scale(Scale(fit)).0);

        assert_eq!(at(6), [6, 7, 8, 10, 12, 24]);
    }
}
