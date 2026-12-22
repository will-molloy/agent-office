//! What part of each room the office shows: how far in, and where.

use crate::scene::anchor::Anchor;
use crate::scene::zoom::Zoom;

/// Where a zoomed picture's top-left corner lies, in thousandths of the
/// panel's width and height from the panel's top-left. It is never positive,
/// and never so far negative that the picture stops covering the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pan {
    pub x: i32,
    pub y: i32,
}

/// The zoom shared by every room, and the pan that keeps the point the
/// person zoomed about under the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub zoom: Zoom,
    pub pan: Pan,
}

impl View {
    /// Every room whole.
    pub const FIT: View = View {
        zoom: Zoom::FIT,
        pan: Pan { x: 0, y: 0 },
    };

    /// This view at `zoom`, keeping the point under `at` where it is.
    ///
    /// A zoom that doesn't change leaves the view as it is, and `Zoom::FIT`
    /// gives `View::FIT`.
    pub fn zoomed(self, zoom: Zoom, at: Anchor) -> View {
        if zoom == self.zoom {
            return self;
        }
        let (from, to) = (self.zoom.halves(), zoom.halves());

        // The picture is `to / 2` panels wide, so its corner stays within `500 * (2 - to)`.
        let least = 500 * (2 - to);
        let axis = |at: u16, pan: i32| {
            let (at, pan) = (i64::from(at), i64::from(pan));
            let kept = (at - pan) * to;
            let moved = at - (2 * kept + from).div_euclid(2 * from);
            moved.clamp(least, 0) as i32
        };
        View {
            zoom,
            pan: Pan {
                x: axis(at.x, self.pan.x),
                y: axis(at.y, self.pan.y),
            },
        }
    }

    /// This view with its picture moved by `dx` and `dy` thousandths of the
    /// panel, held to cover the panel. At `Zoom::FIT` there is nothing to move.
    pub fn panned(self, dx: i32, dy: i32) -> View {
        let least = 500 * (2 - self.zoom.halves()) as i32;
        View {
            zoom: self.zoom,
            pan: Pan {
                x: (self.pan.x + dx).clamp(least, 0),
                y: (self.pan.y + dy).clamp(least, 0),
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

        let first = View::FIT.zoomed(zoom(1), centre);
        let second = first.zoomed(zoom(2), Anchor { x: 250, y: 750 });

        assert_eq!(first.pan, Pan { x: -250, y: -250 });
        assert_eq!(second.pan, Pan { x: -417, y: -583 });
        assert_eq!(View::FIT.zoomed(zoom(1), corner).pan, Pan { x: 0, y: 0 });
    }

    #[test]
    fn zoomed_keeps_the_picture_covering_the_panel() {
        let far = Anchor { x: 1000, y: 1000 };

        assert_eq!(View::FIT.zoomed(zoom(1), far).pan, Pan { x: -500, y: -500 });
        assert_eq!(
            View::FIT.zoomed(zoom(4), far).pan,
            Pan { x: -2000, y: -2000 }
        );
        assert_eq!(
            View::FIT
                .zoomed(zoom(4), far)
                .zoomed(zoom(2), Anchor { x: 0, y: 0 })
                .pan,
            Pan { x: -1000, y: -1000 }
        );
    }

    #[test]
    fn panned_moves_the_picture_and_holds_it_over_the_panel() {
        let view = View::FIT.zoomed(zoom(2), Anchor { x: 500, y: 500 });

        assert_eq!(view.pan, Pan { x: -500, y: -500 });
        assert_eq!(view.panned(200, -100).pan, Pan { x: -300, y: -600 });
        assert_eq!(view.panned(900, 900).pan, Pan { x: 0, y: 0 });
        assert_eq!(view.panned(-900, -2000).pan, Pan { x: -1000, y: -1000 });
        assert_eq!(view.panned(200, -100).zoom, zoom(2));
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
