//! Where an agent shows at a given time, and what it needs from the person.

use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::domain::agent::Activity;
use crate::domain::agent::{Agent, Turn};
use crate::domain::attention::Attention;
use crate::domain::room::{Department, Room};

/// Room used before an agent's first classified tool call.
const DEFAULT_ROOM: Department = Department::Dev;

/// How long an agent can stay quiet before it shows as idle, then home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thresholds {
    /// Idle this long, it moves to the Idle room.
    pub idle_after: Duration,

    /// Mid-turn with nothing running, it is active for this long.
    pub stuck_after: Duration,

    /// Waiting on its own tool call or background task, it is active for this long.
    pub waiting_stuck_after: Duration,

    /// Idle this long, it goes home: out of the office, shown only in the table.
    pub home_after: Duration,
}

impl Default for Thresholds {
    fn default() -> Self {
        Thresholds {
            idle_after: Duration::from_mins(1),
            stuck_after: Duration::from_mins(2),
            waiting_stuck_after: Duration::from_mins(15),
            home_after: Duration::from_hours(1),
        }
    }
}

/// Whether an agent is working, or idle and for how long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Active,
    Idle(Duration),
}

/// Where an agent shows, and what it needs from the person while in the office.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Presence {
    /// At its desk, working or idle for less than `idle_after`.
    Desk {
        room: Department,
        status: Status,
        attention: Option<Attention>,
    },

    /// Idle in the Idle room.
    IdleRoom {
        idle: Duration,
        attention: Option<Attention>,
    },

    /// Gone home. `room` is where it would show otherwise.
    Home { idle: Duration, room: Room },
}

/// The group the header counts an agent in, from most to least important.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    NeedAttention,
    Working,
    Idle,
    Home,
}

impl Presence {
    /// Where `agent` shows at `now`, and what it needs unless it has gone home.
    ///
    /// It is active while quiet for less than its activity's bound, else idle
    /// since its last event, and idle for zero before any event.
    pub fn of(agent: &Agent, now: DateTime<Utc>, thresholds: &Thresholds) -> Presence {
        let desk = agent.room.unwrap_or(DEFAULT_ROOM);
        let attention = || Attention::of(agent, now, thresholds);
        let idle = match agent.last_at {
            None => Duration::ZERO,
            Some(last_at) => {
                let quiet = (now - last_at).to_std().unwrap_or_default();
                let bound = match &agent.activity {
                    Activity::Asking { .. } => None,
                    Activity::OwnWork { .. } => Some(thresholds.waiting_stuck_after),
                    Activity::Turn(Turn::Working { .. }) => Some(thresholds.stuck_after),
                    Activity::Turn(Turn::Replied { .. } | Turn::Unknown) => None,
                };
                if bound.is_some_and(|bound| quiet < bound) {
                    let (status, attention) = (Status::Active, attention());
                    return Presence::Desk {
                        room: desk,
                        status,
                        attention,
                    };
                }
                quiet
            }
        };
        let idle_room = idle >= thresholds.idle_after;
        if idle >= thresholds.home_after {
            let room = if idle_room {
                Room::Idle
            } else {
                Room::Department(desk)
            };
            Presence::Home { idle, room }
        } else if idle_room {
            let attention = attention();
            Presence::IdleRoom { idle, attention }
        } else {
            let (status, attention) = (Status::Idle(idle), attention());
            Presence::Desk {
                room: desk,
                status,
                attention,
            }
        }
    }

    pub fn attention(&self) -> Option<&Attention> {
        match self {
            Presence::Desk { attention, .. } | Presence::IdleRoom { attention, .. } => {
                attention.as_ref()
            }
            Presence::Home { .. } => None,
        }
    }

    /// Agents idle at their desks count as working, because they look busy.
    pub fn group(&self) -> Group {
        match self {
            Presence::Desk {
                attention: Some(_), ..
            }
            | Presence::IdleRoom {
                attention: Some(_), ..
            } => Group::NeedAttention,
            Presence::Desk {
                attention: None, ..
            } => Group::Working,
            Presence::IdleRoom {
                attention: None, ..
            } => Group::Idle,
            Presence::Home { .. } => Group::Home,
        }
    }

    /// The room it shows in, or `None` once it has gone home.
    pub fn room(&self) -> Option<Room> {
        match *self {
            Presence::Desk { room, .. } => Some(Room::Department(room)),
            Presence::IdleRoom { .. } => Some(Room::Idle),
            Presence::Home { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::attention::Reason;
    use crate::domain::transcript::{Ask, Event, Line};
    use crate::test_utils::{
        ask, at, build, edit, edit_done, folded, line, reply, result, tool_use,
    };

    /// Where the session that folded `lines` shows at each of `times`,
    /// leaving out the attention, which the `attention` tests cover.
    fn presences<const N: usize>(
        lines: Vec<Line>,
        times: [&str; N],
        thresholds: Thresholds,
    ) -> [Presence; N] {
        let agent = Agent::from(&folded(lines));
        times.map(|time| match Presence::of(&agent, at(time), &thresholds) {
            Presence::Desk { room, status, .. } => desk(room, status),
            Presence::IdleRoom { idle, .. } => idle_room(idle.as_secs()),
            home @ Presence::Home { .. } => home,
        })
    }

    fn by_default<const N: usize>(lines: Vec<Line>, times: [&str; N]) -> [Presence; N] {
        presences(lines, times, Thresholds::default())
    }

    const ACTIVE: Presence = desk(Department::Dev, Status::Active);

    const fn desk(room: Department, status: Status) -> Presence {
        let attention = None;
        Presence::Desk {
            room,
            status,
            attention,
        }
    }

    fn quiet(secs: u64) -> Presence {
        desk(Department::Dev, Status::Idle(Duration::from_secs(secs)))
    }

    fn idle_room(secs: u64) -> Presence {
        let (idle, attention) = (Duration::from_secs(secs), None);
        Presence::IdleRoom { idle, attention }
    }

    fn home(secs: u64, room: Room) -> Presence {
        let idle = Duration::from_secs(secs);
        Presence::Home { idle, room }
    }

    #[test]
    fn presence_keeps_a_replied_agent_at_its_desk_then_moves_it_to_idle_then_home() {
        let lines = vec![edit(), edit_done(), reply()];
        let times = ["10:01:59", "10:02:00", "11:02:00"];
        let agent = Agent::from(&folded(lines.clone()));
        let of = |time| Presence::of(&agent, at(time), &Thresholds::default());
        let (reason, detail, since) = (Reason::Reply, "Done".into(), Some(at("10:01:00")));
        let reply = Attention {
            reason,
            detail,
            since,
        };

        assert_eq!(
            by_default(lines, times),
            [quiet(59), idle_room(60), home(3660, Room::Idle)]
        );
        assert_eq!(
            times.map(|t| of(t).group()),
            [Group::Working, Group::NeedAttention, Group::Home]
        );
        assert_eq!(of("10:02:00").attention(), Some(&reply));
    }

    #[test]
    fn presence_keeps_a_working_agent_active_until_its_bound() {
        let mid_turn = by_default(vec![edit(), edit_done()], ["10:02:00", "10:02:01"]);
        let own_tool = by_default(vec![edit(), edit_done(), build()], ["10:14:59", "10:15:00"]);

        assert_eq!(mid_turn, [ACTIVE, idle_room(2 * 60)]);
        assert_eq!(own_tool, [ACTIVE, idle_room(15 * 60)]);
    }

    #[test]
    fn presence_keeps_an_agent_waiting_on_background_work_active_after_it_replies() {
        let mut started = result("10:00:02", Some("b1"), false);
        started.events.push(Event::BackgroundStarted("bg1".into()));
        let ended = line("10:09:00", vec![Event::BackgroundFinished("bg1".into())]);
        let lines = vec![edit(), edit_done(), build(), started, reply()];

        assert_eq!(by_default(lines.clone(), ["10:08:00"]), [ACTIVE]);
        assert_eq!(
            by_default([lines, vec![ended]].concat(), ["10:10:00"]),
            [idle_room(60)]
        );
    }

    #[test]
    fn presence_counts_a_question_to_the_person_as_idle() {
        let ask = tool_use("10:00:02", ask("q1", Ask::Question(None)));

        assert_eq!(
            by_default(vec![edit(), edit_done(), ask], ["10:01:01", "10:01:02"]),
            [quiet(59), idle_room(60)]
        );
    }

    #[test]
    fn presence_counts_an_agent_without_events_idle_for_zero() {
        let after = |idle, home| Thresholds {
            idle_after: Duration::from_secs(idle),
            home_after: Duration::from_secs(home),
            ..Thresholds::default()
        };
        let now = ["10:00:00"];

        assert_eq!(by_default(vec![], now), [quiet(0)]);
        assert_eq!(presences(vec![], now, after(0, 60)), [idle_room(0)]);
        assert_eq!(presences(vec![], now, after(0, 0)), [home(0, Room::Idle)]);
        assert_eq!(
            presences(
                vec![edit(), edit_done(), reply()],
                ["10:01:40"],
                after(60, 30)
            ),
            [home(40, Room::Department(Department::Dev))]
        );
    }
}
