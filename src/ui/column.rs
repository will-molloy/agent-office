//! The table's columns, and the text each shows for an agent.

use std::time::Duration;

use crate::domain::metadata::pr::PullRequest;
use crate::domain::metadata::tokens::{self, Totals};
use crate::domain::presence::{Presence, Status};
use crate::ui::rows::{Row, Sort};
use crate::ui::theme::Tone;

/// A table column, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Agent,
    Room,
    Ticket,
    PullRequest,
    Model,
    Context,
    Output,
    LastAction,
    Age,
    Status,
}

impl Column {
    pub const ALL: [Column; 10] = [
        Column::Agent,
        Column::Room,
        Column::Ticket,
        Column::PullRequest,
        Column::Model,
        Column::Context,
        Column::Output,
        Column::LastAction,
        Column::Age,
        Column::Status,
    ];

    /// The header, the sort it marks, and its drop rank: on a narrow terminal
    /// the highest rank drops first, and `None` never drops.
    pub fn spec(self) -> (&'static str, Option<Sort>, Option<u8>) {
        match self {
            Column::Agent => ("Agent", Some(Sort::Agent), None),
            Column::Room => ("Room", Some(Sort::Room), Some(4)),
            Column::Ticket => ("Ticket", None, Some(6)),
            Column::PullRequest => ("PR", None, Some(5)),
            Column::Model => ("Model", None, Some(7)),
            Column::Context => ("Context", None, Some(8)),
            Column::Output => ("Output", None, Some(9)),
            Column::LastAction => ("Last action", Some(Sort::Recent), None),
            Column::Age => ("Age", Some(Sort::Age), Some(3)),
            Column::Status => ("Status", None, Some(1)),
        }
    }

    /// Whether the column hides when every row's cell is empty.
    pub fn optional(self) -> bool {
        match self {
            Column::Ticket | Column::PullRequest | Column::Context | Column::Output => true,
            Column::Agent
            | Column::Room
            | Column::Model
            | Column::LastAction
            | Column::Age
            | Column::Status => false,
        }
    }

    /// The text and tone of `row`'s cell. Attention replaces the status and,
    /// when it has a detail, the last action. Every cell of an agent gone
    /// home is secondary.
    pub fn cell(self, row: &Row) -> (String, Tone) {
        let agent = row.agent;
        let attention = row.presence.attention();
        let tokens = |count: fn(Totals) -> u64| {
            let text = agent.tokens.map(|t| tokens::format(count(t)));
            (text.unwrap_or_default(), Tone::Secondary)
        };
        let (text, tone) = match self {
            Column::Agent => (agent.label.clone(), Tone::Plain),
            Column::Room => match row.presence.room() {
                Some(room) => (room.title().to_owned(), Tone::Room(room)),
                None => (String::new(), Tone::Plain),
            },
            Column::Ticket => (row.ticket.clone().unwrap_or_default(), Tone::Plain),
            Column::PullRequest => {
                let label = agent.pull_request.as_ref().map(PullRequest::label);
                (label.unwrap_or_default(), Tone::Plain)
            }
            Column::Model => (agent.model.clone().unwrap_or_default(), Tone::Secondary),
            Column::Context => tokens(|t| t.context),
            Column::Output => tokens(|t| t.output),
            Column::LastAction => {
                let detail = attention
                    .map(|n| n.detail.clone())
                    .filter(|d| !d.is_empty());
                let action = || agent.recent.first().map(|a| a.label());
                (detail.or_else(action).unwrap_or_default(), Tone::Plain)
            }
            Column::Age => (row.age.map(age).unwrap_or_default(), Tone::Plain),
            Column::Status => match (attention, &row.presence) {
                (Some(attention), _) => (attention.reason.label().to_owned(), Tone::Attention),
                (
                    None,
                    presence @ Presence::Desk {
                        status: Status::Active,
                        ..
                    },
                ) => (status(presence), Tone::Active),
                (None, presence) => (status(presence), Tone::Secondary),
            },
        };
        match row.presence {
            Presence::Home { .. } => (text, Tone::Secondary),
            Presence::Desk { .. } | Presence::IdleRoom { .. } => (text, tone),
        }
    }
}

/// A short age such as `42s`, `12m`, `3h` or `2d`.
pub fn age(age: Duration) -> String {
    match age.as_secs() {
        secs @ 0..60 => format!("{secs}s"),
        secs @ 60..3600 => format!("{}m", secs / 60),
        secs @ 3600..86400 => format!("{}h", secs / 3600),
        secs => format!("{}d", secs / 86400),
    }
}

/// Such as `active`, `idle 40s` or `home 3h`.
pub fn status(presence: &Presence) -> String {
    match *presence {
        Presence::Desk {
            status: Status::Active,
            ..
        } => "active".to_owned(),
        Presence::Desk {
            status: Status::Idle(idle),
            ..
        }
        | Presence::IdleRoom { idle, .. } => format!("idle {}", age(idle)),
        Presence::Home { idle, .. } => format!("home {}", age(idle)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_picks_the_largest_unit() {
        let ages = [40, 12 * 60 + 5, 3 * 3600, 2 * 86400].map(|s| age(Duration::from_secs(s)));

        assert_eq!(ages, ["40s", "12m", "3h", "2d"]);
    }
}
