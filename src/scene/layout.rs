//! Everything on a room's floor as its camera frames it: the furniture, the windows in
//! the back wall, and the places agents go.
//!
//! Each column of modules has a stretch of back wall with a prop on its left
//! and a window at its right. A department's modules are desk pairs, and the
//! Idle room's are its games, couch sets and drinks stations.

pub mod department;
pub mod idle;
mod walls;

use crate::domain::room::Room;
use crate::scene::avatar::draw::AVATAR_Z;
use crate::scene::camera::{Camera, TILE_D, TILE_W, TILE_Z, snap};
use crate::scene::growth::{AISLE_X, Growth, PANE, PIECE_GAP, cell_at, module};
use crate::scene::props::{Prop, Side, SideProp};
use crate::scene::route::Point;
use crate::scene::view::View;
use crate::scene::zoom::Zoom;
use walls::{back_wall, prop_stops, side_walls};

/// What a framed room keeps in view round each place's feet, in tiles: half
/// a desk and a margin across, an agent and its arrow above, and its chair
/// below.
const FRAME_ACROSS: f32 = 1.1;
const FRAME_UP: f32 = AVATAR_Z + 0.5;
const FRAME_DOWN: f32 = 0.5;

/// How far from the back wall wall furniture stands, in tiles.
pub const WALL_ALONG: f32 = 0.1;

/// How far in from each side wall walkers keep, in tiles.
const WALL_GAP: f32 = 0.2;

/// Which way an agent faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

/// A rectangle of floor, in tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiles {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

impl Tiles {
    pub fn new((x0, x1): (f32, f32), (y0, y1): (f32, f32)) -> Tiles {
        Tiles { x0, x1, y0, y1 }
    }
}

/// What a piece of furniture is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Furniture {
    /// A desk, and which way its agent faces.
    Desk(Facing),

    /// An office chair whose sitter faces this way.
    Chair(Facing),
    Prop(Prop),
    Side(SideProp, Side),
    Cooler,
    Coffee,
    Table(Game),

    /// A two-seat couch on this side of its couch set, facing the other.
    Couch(Side),

    /// A couch's arm nearest the viewer, which stands in front of the sitter beside it.
    CouchArm,
    CoffeeTable,
}

/// A piece of furniture: its corner or centre, as its art draws it, and the
/// floor it stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub furniture: Furniture,
    pub at: (f32, f32),
    pub foot: Tiles,

    /// Whether it can stand in front of an agent, so it is drawn again over agents behind it.
    pub occludes: bool,
}

impl Piece {
    /// A piece that can stand in front of an agent.
    pub fn new(furniture: Furniture, at: (f32, f32), foot: Tiles) -> Piece {
        Piece {
            furniture,
            at,
            foot,
            occludes: true,
        }
    }
}

/// An Idle room game table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    TableTennis,
    Pool,
}

/// What an Idle room guest drinks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Drink {
    Coffee,
    Water,
}

/// What a place belongs to: a module of furniture, a drinks machine, or a
/// prop agents visit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fixture {
    DeskPair,

    /// The machine that pours this drink.
    Drinks(Drink),
    Game(Game),
    CouchSet,
    Prop(Prop),
}

/// Somewhere an agent sits or stands, facing its fixture. At a prop it is
/// on the prop's face, and each move stands its agent out from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub facing: Facing,
    pub fixture: Fixture,

    /// The piece it is in, such as a chair, which its agent may walk into.
    pub piece: Option<usize>,

    /// The fixture's other place, in the same list, for a fixture with two.
    pub partner: Option<usize>,
}

/// One end of a pair of places: where it is, which way it faces, and the piece it is in.
pub type End = (f32, f32, Facing, Option<usize>);

/// A room's floor as its camera frames it.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub camera: Camera,
    pub pieces: Vec<Piece>,
    pub places: Vec<Place>,

    /// Where agents stand at the room's props when they visit them.
    pub props: Vec<Place>,

    /// Where Idle room guests fetch each drink from.
    pub stations: Vec<(Drink, Point)>,

    /// The left edge of each window in the back wall, in tiles.
    pub windows: Vec<f32>,

    /// Each Idle room couch set's back-left corner, where its rug lies.
    pub rugs: Vec<(f32, f32)>,
}

/// One column's stretch of back wall: the span its prop stands in the middle
/// of, and its window's left edge, in tiles.
pub struct Slot {
    pub prop: (f32, f32),
    pub window: f32,
}

impl Layout {
    pub fn new(camera: Camera) -> Layout {
        let slots = slots(&camera);
        let wall = back_wall(&camera, &slots);
        let mut pieces: Vec<Piece> = wall.iter().map(|&(_, piece)| piece).collect();
        pieces.extend(side_walls(&camera));
        let mut layout = Layout {
            camera,
            pieces,
            places: Vec::new(),
            props: Vec::new(),
            stations: Vec::new(),
            windows: slots.iter().map(|s| s.window).collect(),
            rugs: Vec::new(),
        };
        let cells = Growth::new(camera.room, camera.width, camera.height).cells(camera.tier);
        match camera.room {
            Room::Idle => layout.idle(&slots),
            Room::Department(_) => cells.into_iter().for_each(|cell| layout.desk_pair(cell)),
        }
        layout.props = prop_stops(&layout, &wall);
        layout
    }

    /// This floor under its camera magnified to `view`.
    pub fn zoomed(self, view: View) -> Layout {
        Layout {
            camera: self.camera.zoomed(view),
            ..self
        }
    }

    /// The deepest view, up to `Zoom::FRAMED_MAX`, that shows every place
    /// whole, with the places in the middle. `View::FIT` when only the whole
    /// room does.
    pub fn framing(&self) -> View {
        let fit = self.camera.zoomed(View::FIT);
        let (width, height) = (f64::from(fit.width), f64::from(fit.height));
        let projection = fit.projection();
        let s = projection.scale.px();
        let (mut left, mut top) = (f32::MAX, f32::MAX);
        let (mut right, mut bottom) = (f32::MIN, f32::MIN);
        for place in &self.places {
            let (x, y) = projection.project((place.x, place.y, 0.0));
            left = left.min(x - FRAME_ACROSS * TILE_W * s);
            right = right.max(x + FRAME_ACROSS * TILE_W * s);
            top = top.min(y - FRAME_UP * TILE_Z * s);
            bottom = bottom.max(y + FRAME_DOWN * TILE_D * s);
        }
        let [left, top, right, bottom] = [left, top, right, bottom].map(f64::from);
        let shows = |zoom: &Zoom| {
            let grown = f64::from(zoom.scale(projection.scale).0) / f64::from(projection.scale.0);
            (right - left) * grown <= width && (bottom - top) * grown <= height
        };
        let mut zooms = std::iter::successors(Some(Zoom::FRAMED_MAX), |zoom| {
            (*zoom > Zoom::FIT).then(|| zoom.shallower())
        });
        let middle = ((left + right) / 2.0 / width, (top + bottom) / 2.0 / height);
        View::centred(zooms.find(shows).unwrap_or(Zoom::FIT), middle)
    }

    /// Adds a fixture's two places, each the other's partner.
    pub(super) fn pair(&mut self, fixture: Fixture, ends: [End; 2]) {
        let first = self.places.len();
        self.places.extend(pair(fixture, first, ends));
    }

    /// Where agents may walk: the floor inside the walls.
    pub fn bounds(&self) -> Tiles {
        let (w, d) = (self.camera.floor_w, self.camera.depth);
        Tiles::new((WALL_GAP, w - WALL_GAP), (0.25, d - 0.1))
    }
}

/// A fixture's two places, each the other's partner, the first at index
/// `first` of its list.
pub fn pair(fixture: Fixture, first: usize, ends: [End; 2]) -> [Place; 2] {
    let mut i = 0;
    ends.map(|(x, y, facing, piece)| {
        i += 1;
        Place {
            x,
            y,
            facing,
            fixture,
            piece,
            partner: Some(first + 2 - i),
        }
    })
}

/// Each column's stretch of `camera`'s back wall, left to right: one module and
/// an aisle wide, holding its prop on the left and its window at the right,
/// with a gap between them and half a gap at each end.
fn slots(camera: &Camera) -> Vec<Slot> {
    let stretch = module(camera.room).0 + AISLE_X;
    (0..camera.grid.cols)
        .map(|col| {
            let start = camera.left + cell_at(camera.room, (col, 0)).0 - AISLE_X / 2.0;
            let window = start + stretch - PIECE_GAP / 2.0 - PANE;
            Slot {
                prop: (start + PIECE_GAP / 2.0, window - PIECE_GAP),
                window: snap(window),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department;
    use crate::scene::avatar::draw::bounds;

    #[test]
    fn framing_shows_the_agent_at_every_place_whole() {
        for room in Room::ALL {
            for tier in [1, 4, 9, 20, 60] {
                for (w, h) in [(780, 333), (400, 700), (1500, 300)] {
                    let whole = Layout::new(Camera::new(room, tier, w, h));
                    let framed = whole.clone().zoomed(whole.framing());
                    for place in &framed.places {
                        let feet = framed.camera.pixel(place.x, place.y);
                        let (left, top, width, height) = bounds(&framed.camera, feet);
                        let inside = left >= 0
                            && top >= 0
                            && left + width <= i64::from(w)
                            && top + height <= i64::from(h);
                        assert!(inside, "{room:?} tier {tier} in {w}x{h}: {place:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn framing_zooms_in_on_a_quiet_room() {
        let dev = Room::Department(Department::Dev);
        let quiet = Layout::new(Camera::new(dev, 2, 780, 333));

        assert_eq!(quiet.framing().zoom, Zoom::FRAMED_MAX);
    }
}
