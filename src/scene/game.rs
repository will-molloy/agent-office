//! A game agents play at a table or court in the Idle room.
//!
//! A game is written as typed `Rules` on a unit struct, in a module of its
//! own, and listed by a theme as a `Game`. A `Game` is a plain handle that
//! is equal to another by name. It hides the rules' own types behind
//! `Opaque` values, so nothing outside the game's module names them.

use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::scene::acts::{Shown, Stay, drawn};
use crate::scene::avatar::Avatar;
use crate::scene::avatar::draw::Sprite;
use crate::scene::avatar::pairing::{self, Seated};
use crate::scene::camera::Scale;
use crate::scene::gesture::Gesture;
use crate::scene::layout::{End, Facing, Tiles};
use crate::scene::raster::Raster;
use crate::scene::room_frame::Drawn;
use crate::scene::route::Point;
use crate::scene::settled::Settled;
use crate::scene::theme::Theme;
use crate::scene::uses::{Uses, act};

/// What a player does and where it is at one moment of a game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn<S> {
    pub gesture: Gesture,

    /// How many frames into the gesture's loop it is on beat 0.
    pub phase: u8,

    /// Where it walks, when its game takes it off its place.
    pub walk: Option<Walk>,

    /// What the table shows, when this player shows it.
    pub scene: Option<S>,

    /// The point its gesture reaches for, as the move's `across` and `back`
    /// in tiles, which the gesture reads from its `Moment`. A gesture that
    /// reaches for nothing in particular leaves it at `(0.0, 0.0)`. A turn
    /// that aims also gives a `walk`, because a move's `across` and `back`
    /// otherwise move the player from its place.
    pub aim: (f32, f32),
}

/// A player's feet, in tiles, and which way it faces, when its game moves it
/// about its table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    pub at: Point,
    pub facing: Facing,

    /// The frame of its walk cycle, when it is walking.
    pub stride: Option<u8>,
}

/// The rules of one game: its table, its places and how its players play.
pub trait Rules: Sync + 'static {
    /// What one player follows over its stay at the table, as its partners
    /// come and go.
    type Course: Copy + Debug + Eq + Hash + Send + Sync + 'static;

    /// What the table shows on one frame, such as its balls.
    type Scene: Copy + Debug + Eq + Hash + Send + Sync + 'static;

    /// The game's name, which identifies it.
    fn name(&self) -> &'static str;

    /// The table's width across and depth down, in tiles.
    fn table(&self) -> (f32, f32);

    /// Draws the table standing on `foot`.
    fn draw_table(&self, r: &mut Raster, foot: Tiles);

    /// Whether the table is drawn again over the agents behind it. A flat
    /// one that players stand on, such as a court, says no. So does one they
    /// reach over, whose `table` size then includes the floor it hides.
    fn occludes(&self) -> bool {
        true
    }

    /// The first and second player's places for a table standing on `foot`.
    fn ends(&self, foot: Tiles) -> [End; 2];

    /// What the game's players do, which says where each stands.
    fn uses(&self) -> &'static Uses;

    /// Draws what a player facing `facing`, with its neck at `at`, holds
    /// while it waits for a partner.
    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32));

    /// The course of a player at its place, alone, for `stay`.
    fn alone(&self, stay: Stay, first: bool) -> Self::Course;

    /// Whether the player is finishing an earlier game on `beat`.
    fn finishing(&self, course: &Self::Course, beat: u64) -> bool;

    /// The course after the partner leaves on `beat`.
    fn part(&self, course: Self::Course, first: bool, beat: u64) -> Self::Course;

    /// The courses of the older and newer player after they meet on `beat`.
    fn join(
        &self,
        older: (Self::Course, bool),
        newer: (Self::Course, bool),
        shared: u64,
        beat: u64,
    ) -> [Self::Course; 2];

    /// What the player at the first or second place, which is at `at`, does
    /// at `now` on `course`. `None` when it stands at its place doing nothing.
    fn turn(
        &self,
        course: &Self::Course,
        at: Point,
        first: bool,
        now: Duration,
    ) -> Option<Turn<Self::Scene>>;

    /// What the table shows among the `players` at it, or `None` when it
    /// shows nothing.
    fn scene(&self, players: &[&Drawn]) -> Option<Self::Scene>;

    /// What the table shows, anchored at its middle.
    fn picture(&self, theme: &Theme, scale: Scale, scene: Self::Scene) -> Sprite;
}

/// A value of a type only its game names, which can be compared and hashed.
trait Value: Any + Debug + Send + Sync {
    fn same(&self, other: &dyn Value) -> bool;
    fn digest(&self) -> u64;
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any + Debug + Eq + Hash + Send + Sync> Value for T {
    fn same(&self, other: &dyn Value) -> bool {
        other.as_any().downcast_ref::<T>() == Some(self)
    }

    fn digest(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// A game's own course or scene, which the rest of the scene keeps and
/// compares without knowing its type.
#[derive(Clone, Debug)]
pub struct Opaque(Arc<dyn Value>);

impl Opaque {
    pub fn new<T: Any + Debug + Eq + Hash + Send + Sync>(value: T) -> Opaque {
        Opaque(Arc::new(value))
    }

    /// The value, when it is a `T`.
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.0.as_any().downcast_ref()
    }
}

impl PartialEq for Opaque {
    fn eq(&self, other: &Opaque) -> bool {
        self.0.same(&*other.0)
    }
}

impl Eq for Opaque {}

impl Hash for Opaque {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u64(self.0.digest());
    }
}

/// `Rules` without their types.
trait Erased: Sync {
    fn name(&self) -> &'static str;
    fn table(&self) -> (f32, f32);
    fn draw_table(&self, r: &mut Raster, foot: Tiles);
    fn occludes(&self) -> bool;
    fn ends(&self, foot: Tiles) -> [End; 2];
    fn uses(&self) -> &'static Uses;
    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32));

    /// The records `me` and its partner `theirs`, with what they share, have
    /// at `now`, when they differ from what the avatars hold.
    fn advance(
        &self,
        game: Game,
        avatars: &BTreeMap<PathBuf, Avatar>,
        me: Settled,
        first: bool,
        theirs: Option<(u64, Settled)>,
        now: Duration,
    ) -> Vec<(PathBuf, Seated)>;

    fn shown(
        &self,
        at: Point,
        me: Stay,
        first: bool,
        seated: Option<&Seated>,
        now: Duration,
    ) -> Option<Shown>;

    fn feet(&self, seated: &Seated, at: Point, first: bool, now: Duration) -> Option<Point>;
    fn scene(&self, players: &[&Drawn]) -> Option<Opaque>;
    fn picture(&self, theme: &Theme, scale: Scale, scene: &Opaque) -> Sprite;
}

impl<R: Rules> Erased for R {
    fn name(&self) -> &'static str {
        Rules::name(self)
    }

    fn table(&self) -> (f32, f32) {
        Rules::table(self)
    }

    fn draw_table(&self, r: &mut Raster, foot: Tiles) {
        Rules::draw_table(self, r, foot);
    }

    fn occludes(&self) -> bool {
        Rules::occludes(self)
    }

    fn ends(&self, foot: Tiles) -> [End; 2] {
        Rules::ends(self, foot)
    }

    fn uses(&self) -> &'static Uses {
        Rules::uses(self)
    }

    fn ready(&self, r: &mut Raster, facing: Facing, at: (f32, f32, f32)) {
        Rules::ready(self, r, facing, at);
    }

    fn advance(
        &self,
        game: Game,
        avatars: &BTreeMap<PathBuf, Avatar>,
        me: Settled,
        first: bool,
        theirs: Option<(u64, Settled)>,
        now: Duration,
    ) -> Vec<(PathBuf, Seated)> {
        pairing::advance_at(self, game, avatars, me, first, theirs, now)
    }

    fn shown(
        &self,
        at: Point,
        me: Stay,
        first: bool,
        seated: Option<&Seated>,
        now: Duration,
    ) -> Option<Shown> {
        let course = seated
            .and_then(|s| s.course(self))
            .unwrap_or_else(|| self.alone(me, first));
        let turn = self.turn(&course, at, first, now)?;
        let m = act(turn.gesture, turn.aim.0, turn.aim.1);
        Some(Shown {
            m,
            act: Some(drawn(m, Some(turn.phase))),
            walk: turn.walk,
            scene: turn.scene.map(Opaque::new),
        })
    }

    fn feet(&self, seated: &Seated, at: Point, first: bool, now: Duration) -> Option<Point> {
        let course = seated.course(self)?;
        Some(self.turn(&course, at, first, now)?.walk?.at)
    }

    fn scene(&self, players: &[&Drawn]) -> Option<Opaque> {
        Rules::scene(self, players).map(Opaque::new)
    }

    fn picture(&self, theme: &Theme, scale: Scale, scene: &Opaque) -> Sprite {
        let scene = scene
            .get::<R::Scene>()
            .expect("a scene the game itself made");
        Rules::picture(self, theme, scale, *scene)
    }
}

/// A game a theme lists. It is equal to another game when their names are,
/// and a theme must not list two different games under one name.
#[derive(Clone, Copy)]
pub struct Game(&'static dyn Erased);

impl Game {
    pub const fn new<R: Rules>(rules: &'static R) -> Game {
        Game(rules)
    }

    pub fn name(self) -> &'static str {
        self.0.name()
    }

    /// The table's width across and depth down, in tiles.
    pub fn table(self) -> (f32, f32) {
        self.0.table()
    }

    pub fn draw_table(self, r: &mut Raster, foot: Tiles) {
        self.0.draw_table(r, foot);
    }

    /// Whether the table hides the agents behind it.
    pub fn occludes(self) -> bool {
        self.0.occludes()
    }

    /// The first and second player's places for a table standing on `foot`.
    pub fn ends(self, foot: Tiles) -> [End; 2] {
        self.0.ends(foot)
    }

    pub fn uses(self) -> &'static Uses {
        self.0.uses()
    }

    /// Draws what a player facing `facing`, with its neck at `at`, holds
    /// while it waits for a partner.
    pub fn ready(self, r: &mut Raster, facing: Facing, at: (f32, f32, f32)) {
        self.0.ready(r, facing, at);
    }

    /// The records `me` and its partner `theirs`, with what they share, have
    /// at `now`, when they differ from what the avatars hold. `first` says
    /// whether `me` is at the lower-numbered place.
    pub fn advance(
        self,
        avatars: &BTreeMap<PathBuf, Avatar>,
        me: Settled,
        first: bool,
        theirs: Option<(u64, Settled)>,
        now: Duration,
    ) -> Vec<(PathBuf, Seated)> {
        self.0.advance(self, avatars, me, first, theirs, now)
    }

    /// What an agent at the table's place `at` does at `now`, with the record
    /// `seated` its avatar keeps.
    pub fn shown(
        self,
        at: Point,
        me: Stay,
        first: bool,
        seated: Option<&Seated>,
        now: Duration,
    ) -> Option<Shown> {
        self.0.shown(at, me, first, seated, now)
    }

    /// Where the avatar with `seated` stands at `now`, when its game says.
    pub fn feet(self, seated: &Seated, at: Point, first: bool, now: Duration) -> Option<Point> {
        self.0.feet(seated, at, first, now)
    }

    /// What the table shows among the `players` at it.
    pub fn scene(self, players: &[&Drawn]) -> Option<Opaque> {
        self.0.scene(players)
    }

    /// What the table shows, anchored at its middle. `scene` must come from
    /// this game's `scene`.
    pub fn picture(self, theme: &Theme, scale: Scale, scene: &Opaque) -> Sprite {
        self.0.picture(theme, scale, scene)
    }
}

impl PartialEq for Game {
    fn eq(&self, other: &Game) -> bool {
        self.name() == other.name()
    }
}

impl Eq for Game {}

impl Hash for Game {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name().hash(state);
    }
}

impl Debug for Game {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Game({})", self.name())
    }
}
