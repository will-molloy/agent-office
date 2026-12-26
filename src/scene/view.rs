//! What part of each room the office shows: how far in, and where.

use crate::scene::anchor::Anchor;
use crate::scene::zoom::Zoom;

/// Where a zoomed picture's top-left corner lies, in thousandths of the
/// panel's width and height from the panel's top-left. It is never positive,
/// and never so far negative that the picture stops covering the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Pan {
    pub x: i32,
    pub y: i32,
}

/// A zoom, and the pan that keeps the point the person zoomed about under
/// the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct View {
    pub zoom: Zoom,
    pub pan: Pan,
}

impl View {
    /// The whole room.
    pub const FIT: View = View {
        zoom: Zoom::FIT,
        pan: Pan { x: 0, y: 0 },
    };

    /// The view at `zoom` with `(x, y)`, a share of the whole picture's width
    /// and height, as near the panel's middle as the picture's edges allow.
    pub fn centred(zoom: Zoom, (x, y): (f64, f64)) -> View {
        let axis = |share: f64| 500.0 - share * 1000.0 * zoom.factor();
        View::held(zoom, axis(x), axis(y))
    }

    /// This view at `zoom`, keeping the point under `at` where it is.
    ///
    /// A zoom that doesn't change leaves the view as it is, and `Zoom::FIT`
    /// gives `View::FIT`.
    pub fn zoomed(self, zoom: Zoom, at: Anchor) -> View {
        if zoom == self.zoom {
            return self;
        }
        let ratio = zoom.factor() / self.zoom.factor();
        let axis = |at: u16, pan: i32| f64::from(at) - (f64::from(at) - f64::from(pan)) * ratio;
        View::held(zoom, axis(at.x, self.pan.x), axis(at.y, self.pan.y))
    }

    /// This view with its picture moved by `dx` and `dy` thousandths of the
    /// panel, held to cover the panel. At `Zoom::FIT` there is nothing to move.
    pub fn panned(self, dx: i32, dy: i32) -> View {
        let (x, y) = (self.pan.x + dx, self.pan.y + dy);
        View::held(self.zoom, f64::from(x), f64::from(y))
    }

    /// The view at `zoom` with its picture's corner at `(x, y)` thousandths,
    /// held to cover the panel.
    fn held(zoom: Zoom, x: f64, y: f64) -> View {
        let least = 1000.0 * (1.0 - zoom.factor());
        let axis = |pan: f64| pan.clamp(least, 0.0).round() as i32;
        View {
            zoom,
            pan: Pan {
                x: axis(x),
                y: axis(y),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zoom(levels: u8) -> Zoom {
        (0..levels).fold(Zoom::FIT, |zoom, _| zoom.deeper())
    }

    #[test]
    fn zoomed_keeps_the_point_under_the_pointer_where_it_is() {
        let centre = Anchor { x: 500, y: 500 };
        let corner = Anchor { x: 0, y: 0 };

        let first = View::FIT.zoomed(zoom(4), centre);
        let second = first.zoomed(zoom(8), Anchor { x: 250, y: 750 });

        assert_eq!(first.pan, Pan { x: -500, y: -500 });
        assert_eq!(second.pan, Pan { x: -1250, y: -1750 });
        assert_eq!(View::FIT.zoomed(zoom(4), corner).pan, Pan { x: 0, y: 0 });
    }

    #[test]
    fn zoomed_keeps_the_picture_covering_the_panel() {
        let far = Anchor { x: 1000, y: 1000 };
        let deep = View::FIT.zoomed(zoom(8), far);

        assert_eq!(deep.pan, Pan { x: -3000, y: -3000 });
        assert_eq!(
            deep.zoomed(zoom(4), Anchor { x: 0, y: 0 }).pan,
            Pan { x: -1000, y: -1000 }
        );
    }

    #[test]
    fn centred_puts_a_point_in_the_middle_unless_it_is_near_an_edge() {
        let pan = |at| View::centred(zoom(4), at).pan;

        assert_eq!(pan((0.5, 0.6)), Pan { x: -500, y: -700 });
        assert_eq!(pan((0.1, 0.9)), Pan { x: 0, y: -1000 });
        assert_eq!(View::centred(Zoom::FIT, (0.1, 0.9)), View::FIT);
    }

    #[test]
    fn panned_moves_the_picture_and_holds_it_over_the_panel() {
        let view = View::FIT.zoomed(zoom(4), Anchor { x: 500, y: 500 });

        assert_eq!(view.panned(200, -100).pan, Pan { x: -300, y: -600 });
        assert_eq!(view.panned(900, 900).pan, Pan { x: 0, y: 0 });
        assert_eq!(view.panned(-900, -2000).pan, Pan { x: -1000, y: -1000 });
        assert_eq!(view.panned(200, -100).zoom, zoom(4));
    }

    #[test]
    fn panned_does_nothing_when_not_zoomed() {
        assert_eq!(View::FIT.panned(300, -300), View::FIT);
    }

    #[test]
    fn zoomed_out_fully_is_the_fit_and_zoomed_to_the_same_zoom_is_unchanged() {
        let deep = View::FIT.zoomed(zoom(3), Anchor { x: 900, y: 100 });

        assert_eq!(deep.zoomed(Zoom::FIT, Anchor { x: 300, y: 300 }), View::FIT);
        assert_eq!(deep.zoomed(zoom(3), Anchor { x: 0, y: 0 }), deep);
    }
}
