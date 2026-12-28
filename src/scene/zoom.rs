//! The magnification shared by every room's camera.

use crate::scene::camera::Scale;

/// How much closer two steps get.
const TWO_STEPS: f64 = 1.5;

/// How far in the office is zoomed, in equal ratios over the fit each room's
/// camera picks, so every step looks as big as the last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Zoom(u8);

impl Zoom {
    /// No zoom, so each room shows whole.
    pub const FIT: Zoom = Zoom(0);

    /// The deepest zoom, at about 130 times the fit, where a keyboard fills
    /// its panel even in a crowded room.
    pub const MAX: Zoom = Zoom(24);

    /// The deepest zoom a room is framed at before the person zooms, which
    /// keeps some of the room around its agents.
    pub const FRAMED_MAX: Zoom = Zoom(2);

    /// This zoom `steps` deeper, or shallower when negative, from `FIT` to `MAX`.
    pub fn stepped(self, steps: i8) -> Zoom {
        Zoom(self.0.saturating_add_signed(steps).min(Zoom::MAX.0))
    }

    /// How many panels wide a picture is at this zoom, which is 1 at `FIT`.
    pub fn factor(self) -> f64 {
        TWO_STEPS.powf(f64::from(self.0) / 2.0)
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
    fn stepped_stops_at_the_ends_of_the_range() {
        assert_eq!(Zoom::FIT.stepped(2), Zoom::FRAMED_MAX);
        assert_eq!(Zoom::FIT.stepped(100), Zoom::MAX);
        assert_eq!(Zoom::MAX.stepped(-100), Zoom::FIT);
        assert_eq!(Zoom::MAX.stepped(-3), Zoom(21));
    }

    #[test]
    fn factor_is_one_and_a_half_times_every_two_steps() {
        let factors = [Zoom::FIT, Zoom(2), Zoom(4), Zoom::MAX].map(Zoom::factor);

        assert_eq!(factors, [1.0, 1.5, 2.25, 129.746337890625]);
    }

    #[test]
    fn scale_multiplies_the_fit_and_keeps_quarter_steps() {
        let at = |fit: u16| [0, 1, 2, 3, 4, 8, 24].map(|n| Zoom(n).scale(Scale(fit)).0);

        assert_eq!(at(16), [16, 20, 24, 28, 36, 80, 2076]);
        assert_eq!(at(48), [48, 60, 72, 88, 108, 244, 6228]);
        assert_eq!(at(128), [128, 156, 192, 236, 288, 648, 16608]);
    }

    #[test]
    fn scale_goes_in_sixteenths_below_one() {
        let at = |fit: u16| [0, 1, 2, 3, 4, 8].map(|n| Zoom(n).scale(Scale(fit)).0);

        assert_eq!(at(6), [6, 7, 9, 11, 14, 32]);
    }
}
