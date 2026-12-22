//! The magnification shared by every room's camera.

use crate::scene::camera::Scale;

/// How far in the office is zoomed, in half steps over the fit each room's
/// camera picks, from the fit itself to three times it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Zoom(u8);

impl Zoom {
    /// No zoom, so each room shows whole.
    pub const FIT: Zoom = Zoom(0);

    /// The deepest zoom, at three times the fit.
    pub const MAX: Zoom = Zoom(4);

    /// One half step deeper, up to `MAX`.
    pub fn deeper(self) -> Zoom {
        Zoom(self.0.saturating_add(1).min(Zoom::MAX.0))
    }

    /// One half step shallower, down to `FIT`.
    pub fn shallower(self) -> Zoom {
        Zoom(self.0.saturating_sub(1))
    }

    /// How many half panels wide a picture is at this zoom, which is 2 at `FIT`.
    pub fn halves(self) -> i64 {
        2 + i64::from(self.0)
    }

    /// The scale a camera that fits at `fit` shows at this zoom.
    ///
    /// It is never below `fit`, and from one up it stays in quarter steps, so
    /// a tile is a whole number of pixels.
    pub fn scale(self, fit: Scale) -> Scale {
        let scaled = fit.0 * (2 + u16::from(self.0)) / 2;
        let quarter = Scale::ONE.0 / 4;
        match scaled >= Scale::ONE.0 {
            true => Scale(scaled / quarter * quarter),
            false => Scale(scaled),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deeper_and_shallower_stop_at_the_ends_of_the_range() {
        let mut zoom = Zoom::FIT;
        let mut levels = Vec::new();
        for _ in 0..6 {
            zoom = zoom.deeper();
            levels.push(zoom);
        }

        assert_eq!(levels[2], Zoom::MAX.shallower());
        assert_eq!(levels[3..], [Zoom::MAX; 3]);
        assert_eq!(Zoom::FIT.shallower(), Zoom::FIT);
        assert_eq!(Zoom::MAX.shallower().shallower(), Zoom(2));
    }

    #[test]
    fn scale_multiplies_the_fit_in_half_steps_and_keeps_quarter_steps() {
        let at = |fit: u16| [0, 1, 2, 3, 4].map(|n| Zoom(n).scale(Scale(fit)).0);

        assert_eq!(at(48), [48, 72, 96, 120, 144]);
        assert_eq!(at(20), [20, 28, 40, 48, 60]);
    }

    #[test]
    fn scale_goes_in_sixteenths_below_one_and_has_no_ceiling() {
        let at = |fit: u16| [0, 1, 2, 3, 4].map(|n| Zoom(n).scale(Scale(fit)).0);

        assert_eq!(at(6), [6, 9, 12, 15, 16]);
        assert_eq!(at(128), [128, 192, 256, 320, 384]);
    }
}
