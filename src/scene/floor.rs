//! The office over time: each room's tier and camera, each agent's avatar, and
//! the frame drawn from them.
//!
//! A work room agent takes the first free desk in its own order of desks, a
//! hash of its transcript path and room, so it gets its old desk back when it
//! returns. An Idle room guest takes the first free place.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::domain::room::Room;
use crate::scene::avatar::Avatar;
use crate::scene::avatar::pairing;
use crate::scene::avatar::visit::{key, rehash};
use crate::scene::avatar::whereabouts::Rooms;
use crate::scene::camera::Camera;
use crate::scene::growth::Growth;
use crate::scene::holiday::Dressing;
use crate::scene::layout::Layout;
use crate::scene::room_frame::{self, RoomFrame};
use crate::scene::theme::{self, Theme};
use crate::scene::tiers::{CROSSFADE, Crossfade, Tiers};
use crate::scene::view::View;
use crate::scene::walkway::Walkway;

/// One agent the office shows, or has sent home.
pub struct Wanted<'a> {
    pub id: &'a Path,
    pub room: Room,
    pub home: bool,

    /// Working rather than idle, so it types at its desk.
    pub working: bool,
    pub robot: bool,
    pub selected: bool,
}

/// A room's camera for the tier and panel size it was made for, and where its agents walk.
pub struct Shown {
    made_for: (usize, u32, u32),
    pub layout: Layout,
    pub walkway: Walkway,

    /// The camera it is crossfading from, and when it began.
    fade: Option<(Camera, Duration)>,
}

impl Shown {
    fn new(made_for: (usize, u32, u32), camera: Camera, fade: Option<(Camera, Duration)>) -> Shown {
        let layout = Layout::new(camera);
        let walkway = Walkway::new(&layout);
        Shown {
            made_for,
            layout,
            walkway,
            fade,
        }
    }

    pub(super) fn fade(&self, now: Duration) -> Option<Crossfade> {
        let (old, start) = self.fade?;
        Crossfade::at((old.width, old.height, old.tier), start, now)
    }
}

pub struct Floor {
    /// The look every room is drawn in.
    theme: &'static Theme,

    /// What the rooms are dressed for, over their theme.
    holiday: Option<Dressing>,
    tiers: Tiers,

    /// `None` until the office first shows.
    rooms: Option<Box<Rooms>>,
    avatars: BTreeMap<PathBuf, Avatar>,
}

impl Default for Floor {
    fn default() -> Floor {
        Floor::new(theme::DEFAULT, None)
    }
}

impl Floor {
    /// An empty office whose rooms are drawn in `theme`, dressed for `holiday`.
    pub fn new(theme: &'static Theme, holiday: Option<Dressing>) -> Floor {
        Floor {
            theme,
            holiday,
            tiers: Tiers::default(),
            rooms: None,
            avatars: BTreeMap::new(),
        }
    }

    /// What the rooms are dressed for.
    pub fn holiday(&self) -> Option<Dressing> {
        self.holiday
    }

    /// Dresses the rooms for `holiday` from the next frame on. Returns whether
    /// that changes what they are dressed for.
    pub fn dress(&mut self, holiday: Option<Dressing>) -> bool {
        let changed = self.holiday != holiday;
        self.holiday = holiday;
        changed
    }

    /// Brings every room and agent up to `wanted` at `now`, with each room's
    /// picture `sizes` pixels, shown as `view`, and gives the frame. `None`
    /// when a panel is too small to show a desk pair. Agents at their places
    /// blink on `beat`.
    pub fn frame<'a>(
        &'a mut self,
        wanted: &[Wanted<'a>],
        sizes: [(u32, u32); Room::ALL.len()],
        view: View,
        beat: u64,
        now: Duration,
    ) -> Option<[RoomFrame<'a>; Room::ALL.len()]> {
        let growths = Room::ALL.map(|room| {
            let (w, h) = sizes[room.index()];
            Growth::new(room, w, h)
        });
        let mut counts = [0; Room::ALL.len()];
        wanted
            .iter()
            .filter(|w| !w.home)
            .for_each(|w| counts[w.room.index()] += 1);
        let avatars = &self.avatars;
        let settled = |room, smaller| {
            let mut here = avatars.values().filter(|b| b.room == room && !b.leaving());
            here.all(|b| b.place().is_none_or(|p| p < smaller))
        };
        let update = self.tiers.update(counts, &growths, settled, now);
        if !sizes.iter().all(|&(w, h)| Camera::fits(w, h)) {
            return None;
        }
        let first = self.rooms.is_none();
        let made_for = Room::ALL.map(|room| {
            let (w, h) = sizes[room.index()];
            (update.tiers[room.index()], w, h)
        });
        self.show(made_for, view, now);
        self.update(wanted, first, update.compact, now);
        let rooms = self.rooms.as_deref().expect("just shown");
        pairing::track(&mut self.avatars, rooms, wanted, now);
        Some(room_frame::of(rooms, &self.avatars, wanted, beat, now))
    }

    /// Whether any room has glows, which change from beat to beat.
    pub fn glowing(&self) -> bool {
        let mut rooms = self.rooms.iter().flat_map(|rooms| rooms.iter());
        rooms.any(|shown| !shown.layout.glows.is_empty())
    }

    /// Whether anything drawn changes with time after `now`.
    pub fn moving(&self, now: Duration) -> bool {
        let mut rooms = self.rooms.iter().flat_map(|rooms| rooms.iter());
        rooms.any(|shown| shown.fade(now).is_some()) || self.avatars.values().any(|b| b.moving(now))
    }

    /// Moves each room to the camera `made_for` gives. A new tier in the same
    /// panel crossfades, and its avatars follow its floor. A resized panel
    /// moves every place, so its agents appear at places again. A new `view`
    /// or holiday only redraws the floor, so avatars stay where they are on
    /// it and a crossfade under way carries on.
    fn show(&mut self, made_for: [(usize, u32, u32); Room::ALL.len()], view: View, now: Duration) {
        let camera = |room: Room| {
            let (tier, w, h) = made_for[room.index()];
            Camera::new(room, tier, w, h)
                .themed(self.theme)
                .dressed(self.holiday)
                .zoomed(view)
        };
        let mut fresh = [true; Room::ALL.len()];
        let mut retiers = Vec::new();
        let rooms = match self.rooms.take() {
            None => Room::ALL.map(|room| Shown::new(made_for[room.index()], camera(room), None)),
            Some(old) => (*old).map(|shown| {
                let room = shown.layout.camera.room;
                let (i, was) = (room.index(), shown.layout.camera);
                fresh[i] = false;
                if shown.made_for == made_for[i] && was.view == view && was.holiday == self.holiday
                {
                    return shown;
                }
                let camera = camera(room);
                if camera == was {
                    let made_for = made_for[i];
                    return Shown { made_for, ..shown };
                }
                let same_floor =
                    (was.width, was.height, was.tier) == (camera.width, camera.height, camera.tier);
                if same_floor {
                    return Shown::new(made_for[i], camera, shown.fade);
                }
                fresh[i] = (was.width, was.height) != (camera.width, camera.height);
                if !fresh[i] {
                    retiers.push((room, ((was.left, was.top), (camera.left, camera.top))));
                }
                Shown::new(made_for[i], camera, (!fresh[i]).then_some((was, now)))
            }),
        };
        let rooms = &**self.rooms.insert(Box::new(rooms));
        for (room, shift) in retiers {
            for avatar in self.avatars.values_mut() {
                avatar.retier(room, shift, now, rooms);
            }
        }
        self.avatars.retain(|_, avatar| avatar.refresh(fresh));
        for shown in self.rooms.as_deref_mut().into_iter().flatten() {
            shown.fade.take_if(|(_, start)| now >= *start + CROSSFADE);
        }
    }

    /// Brings every avatar up to `wanted` at `now`: walks and exits end, room
    /// changes start, everyone without a place gets one, and those past a
    /// room's `compact` target move inside it.
    fn update(
        &mut self,
        wanted: &[Wanted],
        first: bool,
        compact: [Option<usize>; Room::ALL.len()],
        now: Duration,
    ) {
        let rooms = self.rooms.as_deref().expect("shown");
        let ids: HashSet<&Path> = wanted.iter().map(|w| w.id).collect();
        let avatars = &mut self.avatars;
        avatars.retain(|id, avatar| ids.contains(id.as_path()) && avatar.step(now, rooms));
        let mut order: Vec<&Wanted> = wanted.iter().collect();
        order.sort_by_key(|w| w.id);
        for want in order {
            let Some(avatar) = avatars.get_mut(want.id) else {
                if !want.home {
                    let avatar = Avatar::new(key(want.id), want.room, first, now);
                    avatars.insert(want.id.to_path_buf(), avatar);
                }
                continue;
            };
            if want.home {
                if !avatar.leaving() && !avatar.go_home(now, rooms) {
                    avatars.remove(want.id);
                }
            } else if avatar.leaving() || avatar.room != want.room {
                avatar.change_room(want.room, now, rooms);
            }
        }
        let mut taken: [HashSet<usize>; Room::ALL.len()] = Default::default();
        for avatar in avatars.values() {
            taken[avatar.room.index()].extend(avatar.place());
        }
        let placeless = avatars
            .iter_mut()
            .filter(|(_, b)| !b.leaving() && b.place().is_none());
        for (_, avatar) in placeless {
            let room = avatar.room;
            let places = rooms[room.index()].layout.places.len();
            if let Some(place) = free_place(avatar.key, room, places, &taken[room.index()]) {
                taken[room.index()].insert(place);
                avatar.take(place, now, rooms);
            }
        }
        for (room, smaller) in Room::ALL.into_iter().zip(compact) {
            let Some(smaller) = smaller else { continue };
            let here = |b: &Avatar| b.room == room && !b.leaving();
            let mut taken: HashSet<usize> = avatars
                .values()
                .filter(|b| here(b))
                .filter_map(Avatar::place)
                .collect();
            let movers = avatars
                .iter_mut()
                .filter(|(_, b)| here(b) && b.place().is_some_and(|p| p >= smaller));
            for (_, avatar) in movers {
                if let Some(place) = free_place(avatar.key, room, smaller, &taken) {
                    taken.insert(place);
                    avatar.move_to(place, now, rooms);
                }
            }
        }
        let mut stops: [Vec<usize>; Room::ALL.len()] = Default::default();
        for avatar in avatars.values() {
            stops[avatar.room.index()].extend(avatar.stop());
        }
        for avatar in avatars.values_mut() {
            let taken = &mut stops[avatar.room.index()];
            match (avatar.stop(), avatar.visit(now, rooms, taken)) {
                (Some(_), Some(stop)) => taken.retain(|&s| s != stop),
                (None, Some(stop)) => taken.push(stop),
                _ => {}
            }
        }
    }
}

/// The first free place among the first `places` in `room` for the agent
/// keyed `key`: in a work room the first in its own order of desks, and in
/// the Idle room the first.
fn free_place(key: u64, room: Room, places: usize, taken: &HashSet<usize>) -> Option<usize> {
    let mut order: Vec<usize> = (0..places).collect();
    if let Room::Department(_) = room {
        order.sort_by_key(|&i| rehash(key, [room.index() as u64, i as u64]));
    }
    order.into_iter().find(|i| !taken.contains(i))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::scene::anchor::Anchor;
    use crate::scene::zoom::Zoom;

    #[test]
    fn every_room_is_drawn_for_the_floors_holiday() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let dressing = Dressing {
            holiday: &crate::scene::holiday::fixture::JANUARY,
            date,
        };
        let mut floor = Floor::new(theme::DEFAULT, Some(dressing));

        let frames = floor.frame(&[], [(600, 300); 6], View::FIT, 0, Duration::ZERO);

        let frames = frames.expect("fits");
        for frame in frames {
            assert_eq!(frame.layout.camera.holiday, Some(dressing));
        }
    }

    #[test]
    fn dressing_the_floor_for_another_holiday_redraws_every_room_where_its_agents_are() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 9).unwrap();
        let dressing = Dressing {
            holiday: &crate::scene::holiday::fixture::JANUARY,
            date,
        };
        let id = PathBuf::from("/t/0.jsonl");
        let wanted = [Wanted {
            id: &id,
            room: Room::Idle,
            home: false,
            working: false,
            robot: false,
            selected: false,
        }];
        let mut floor = Floor::default();
        let shown = |floor: &mut Floor, holiday: Option<Dressing>| {
            let changed = floor.dress(holiday);
            let now = Duration::from_secs(20);
            let frames = floor.frame(&wanted, [(600, 300); 6], View::FIT, 0, now);
            let frames = frames.expect("fits");
            let idle = &frames[Room::Idle.index()];
            let at = idle.agents.iter().map(|a| (a.x, a.y)).collect::<Vec<_>>();
            let all = frames
                .iter()
                .map(|f| f.layout.camera.holiday)
                .collect::<Vec<_>>();
            (changed, all, at)
        };

        let (_, _, at) = shown(&mut floor, None);
        assert_eq!(shown(&mut floor, None), (false, vec![None; 6], at.clone()));
        let dressed = shown(&mut floor, Some(dressing));
        assert_eq!(dressed, (true, vec![Some(dressing); 6], at.clone()));
        assert!(!shown(&mut floor, Some(dressing)).0);
        assert_eq!(shown(&mut floor, None), (true, vec![None; 6], at));
    }

    #[test]
    fn every_agent_wears_what_the_floors_holiday_puts_on_a_head() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 3, 9).unwrap();
        let dressing = Dressing {
            holiday: &crate::scene::holiday::fixture::DRESSED,
            date,
        };
        let ids: Vec<PathBuf> = (0..4)
            .map(|i| PathBuf::from(format!("/t/{i}.jsonl")))
            .collect();
        let wanted: Vec<Wanted> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| Wanted {
                id,
                room: Room::ALL[i % 2 * 5],
                home: false,
                working: true,
                robot: i == 3,
                selected: false,
            })
            .collect();
        let worn = |holiday| {
            let mut floor = Floor::new(theme::DEFAULT, holiday);
            let sizes = [(600, 300); 6];
            let now = Duration::from_secs(20);
            let frames = floor.frame(&wanted, sizes, View::FIT, 0, now);
            let frames = frames.expect("fits");
            let looks = frames.iter().flat_map(|f| f.agents.iter().map(|a| a.look));
            looks.map(|look| look.headwear).collect::<Vec<_>>()
        };

        let hat = Some(&crate::scene::holiday::fixture::HAT);
        assert_eq!(worn(Some(dressing)), vec![hat; 4]);
        assert_eq!(worn(None), vec![None; 4]);
    }

    #[test]
    fn a_new_zoom_reframes_every_room_without_moving_its_places_or_fading() {
        let mut floor = Floor::default();
        let id = PathBuf::from("/t/0.jsonl");
        let room = Room::Idle;
        let wanted = [Wanted {
            id: &id,
            room,
            home: false,
            working: false,
            robot: false,
            selected: false,
        }];
        let mut at = |view, ms| {
            let now = Duration::from_millis(ms);
            let frames = floor.frame(&wanted, [(600, 300); 6], view, 0, now);
            let frames = frames.expect("fits");
            let layout = frames[room.index()].layout;
            (
                layout.camera,
                layout.places.clone(),
                frames[room.index()].fade,
            )
        };

        let deep = View::FIT.zoomed(Zoom::MAX, Anchor { x: 100, y: 100 });
        let (fit, places, _) = at(View::FIT, 0);
        let (zoomed, zoomed_places, fade) = at(deep, 100);

        assert_eq!((fit.view, zoomed.view), (View::FIT, deep));
        assert!(zoomed.scale > fit.scale);
        assert_eq!(zoomed_places, places);
        assert_eq!(fade, None);
    }
}
