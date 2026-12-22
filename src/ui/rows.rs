//! The agents placed at the current time, in the order the table shows them.

use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::domain::agent::Agent;
use crate::domain::presence::Presence;
use crate::domain::room::Room;
use crate::ui::state::Ui;

/// How the table orders agents within each group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Room,
    Agent,
    Age,
    Recent,
}

impl Sort {
    const ALL: [Sort; 4] = [Sort::Room, Sort::Agent, Sort::Age, Sort::Recent];

    pub fn next(self) -> Sort {
        Sort::ALL[(self as usize + 1) % Sort::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        ["room", "agent", "age", "recent"][self as usize]
    }
}

/// One agent placed at the current time.
#[derive(Clone, Debug, PartialEq)]
pub struct Row<'a> {
    pub agent: &'a Agent,
    pub presence: Presence,

    /// How long ago its transcript began.
    pub age: Option<Duration>,

    /// The ticket key in its branch, else in its folder.
    pub ticket: Option<String>,
}

impl Ui {
    /// `agents`, given in path order, placed at `now` and put in
    /// table order: grouped as need attention, working, idle, then home. Agents
    /// that need attention come newest first, and the other groups follow
    /// the chosen sort.
    pub fn rows<'a>(&self, agents: &'a [Agent], now: DateTime<Utc>) -> Vec<Row<'a>> {
        let row = |agent: &'a Agent| {
            let presence = Presence::of(agent, now, &self.thresholds);
            let age = agent
                .started
                .map(|s| (now - s).to_std().unwrap_or_default());
            let find = |text: &Option<String>| self.ticket_pattern.find(text.as_deref()?);
            let ticket = find(&agent.branch).or_else(|| find(&agent.folder));
            Row {
                agent,
                presence,
                age,
                ticket,
            }
        };
        let mut rows: Vec<Row> = agents.iter().map(row).collect();
        let room = |r: &Row| match r.presence {
            Presence::Desk { room, .. } => Room::Department(room),
            Presence::IdleRoom { .. } => Room::Idle,
            Presence::Home { room, .. } => room,
        };
        rows.sort_by(|a, b| {
            let label = || a.agent.label.cmp(&b.agent.label);
            let by_sort = match self.sort {
                Sort::Room => room(a).cmp(&room(b)).then_with(label),
                Sort::Agent => label(),
                Sort::Age => b.age.cmp(&a.age),
                Sort::Recent => b.agent.last_at.cmp(&a.agent.last_at),
            };
            let group = a.presence.group().cmp(&b.presence.group());
            let since = |r: &Row| r.presence.attention().map(|n| n.since);
            let newest = since(b).cmp(&since(a));
            group
                .then(newest)
                .then(by_sort)
                .then(a.agent.id.cmp(&b.agent.id))
        });
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{at, call, edit, edit_done, line, named, reply, tool_use};

    #[test]
    fn rows_put_the_newest_attention_first_then_sort_within_groups() {
        let early = vec![line("09:00:00", vec![]), edit(), edit_done()];
        let agents = [
            named("a", "Zed", vec![tool_use("10:00:30", call("Read", &[]))]),
            named("b", "Amy", vec![edit(), edit_done(), reply()]),
            named("c", "Bob", early),
            named("d", "Cal", vec![tool_use("10:01:55", call("Read", &[]))]),
        ];
        let order = |sort| {
            let ui = Ui {
                sort,
                ..Ui::default()
            };
            let rows = ui.rows(&agents, at("10:02:00")).into_iter();
            rows.map(|r| r.agent.label.as_str()).collect::<Vec<_>>()
        };

        assert_eq!(order(Sort::Room), ["Amy", "Zed", "Cal", "Bob"]);
        assert_eq!(order(Sort::Agent), ["Amy", "Zed", "Bob", "Cal"]);
        assert_eq!(order(Sort::Age), ["Amy", "Zed", "Bob", "Cal"]);
        assert_eq!(order(Sort::Recent), ["Amy", "Zed", "Cal", "Bob"]);
    }
}
