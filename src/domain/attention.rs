//! Whether an agent needs the person, and why.
//!
//! `RULES` is an ordered table and the first matching rule gives the
//! attention, so each agent shows at most one reason. The rules read only the
//! agent and the time.

use std::time::Duration;

use chrono::{DateTime, Utc};

use crate::domain::agent::{Activity, Agent, Turn, Who};
use crate::domain::presence::Thresholds;
use crate::domain::transcript::{Ask, Waits};

/// A tool call without a result this long is probably waiting on a permission prompt.
const PERMISSION_WAIT: Duration = Duration::from_secs(10);

/// A failed tool result counts as an error once the agent is quiet this long.
const ERROR_QUIET: Duration = Duration::from_secs(15);

/// When a rule applies to an agent.
enum When {
    /// A call asks the person.
    Asks,

    /// It waits on its own tool or background task, quiet for
    /// `waiting_stuck_after` but not yet `home_after`.
    OwnWorkQuiet,

    /// A tool call, not a subagent, has had no result for `PERMISSION_WAIT`.
    ToolUnanswered,

    /// The latest result failed, and it has been quiet for `ERROR_QUIET`.
    Failed,

    /// Mid-turn with nothing outstanding, quiet for `stuck_after`.
    TurnQuiet,

    /// A session replied and has a pull request ready, at once.
    PullRequestReady,

    /// A session replied with nothing in the background, quiet for `idle_after`.
    Replied,
}

#[rustfmt::skip]
const RULES: &[(When, Reason)] = &[
    (When::Asks, Reason::Question),
    (When::OwnWorkQuiet, Reason::Stuck),
    (When::ToolUnanswered, Reason::Permission),
    (When::Failed, Reason::Error),
    (When::TurnQuiet, Reason::Stuck),
    (When::PullRequestReady, Reason::PullRequestReady),
    (When::Replied, Reason::Reply),
];

/// Why an agent needs the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    Question,
    Permission,
    Error,
    Stuck,
    PullRequestReady,
    Reply,
}

impl Reason {
    /// Whether the reason holds until the agent acts again, which keeps its
    /// transcript tracked past the window for `--keep-attention`.
    pub fn sticky(self) -> bool {
        match self {
            Reason::Question | Reason::Error | Reason::PullRequestReady => true,
            Reason::Permission | Reason::Stuck | Reason::Reply => false,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Reason::Question => "question",
            Reason::Permission => "permission?",
            Reason::Error => "error",
            Reason::Stuck => "stuck?",
            Reason::PullRequestReady => "PR ready",
            Reason::Reply => "reply",
        }
    }
}

/// Why an agent needs the person, what it is about, and since when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attention {
    pub reason: Reason,
    pub detail: String,
    pub since: Option<DateTime<Utc>>,
}

impl Attention {
    /// What `agent` needs from the person at `now`, from the first rule in
    /// `RULES` that applies.
    pub fn of(agent: &Agent, now: DateTime<Utc>, thresholds: &Thresholds) -> Option<Attention> {
        let elapsed = |at: DateTime<Utc>| (now - at).to_std().unwrap_or_default();
        let quiet = agent.last_at.map_or(Duration::ZERO, elapsed);
        let (calls, background, turn) = match &agent.activity {
            Activity::Asking { .. } => (&[][..], false, None),
            Activity::OwnWork {
                calls,
                background,
                turn,
            } => (calls.as_slice(), *background, Some(turn)),
            Activity::Turn(turn) => (&[][..], false, Some(turn)),
        };
        let session = matches!(agent.who, Who::Session { .. });
        let waited =
            |since: Option<DateTime<Utc>>| since.is_some_and(|s| elapsed(s) >= PERMISSION_WAIT);

        // The detail and start time of the attention `when` finds, if it applies.
        let quiet_since = |detail: String| Some((detail, agent.last_at));
        let applies = |when: &When| match when {
            When::Asks => match &agent.activity {
                Activity::Asking { ask, since } => Some((ask_detail(ask), *since)),
                Activity::OwnWork { .. } | Activity::Turn(_) => None,
            },
            When::OwnWorkQuiet => {
                let range = thresholds.waiting_stuck_after..thresholds.home_after;
                match calls.first() {
                    _ if !range.contains(&quiet) => None,
                    Some(call) => quiet_since(format!("no news from {}", call.label)),
                    None if background => quiet_since("no news from a background task".into()),
                    None => None,
                }
            }
            When::ToolUnanswered => calls
                .iter()
                .find(|c| c.waits == Waits::Tool && waited(c.since))
                .map(|c| (c.label.clone(), c.since)),
            When::Failed => match turn {
                Some(Turn::Working {
                    failed: Some(label),
                }) if quiet >= ERROR_QUIET => quiet_since(format!("{label} failed")),
                _ => None,
            },
            When::TurnQuiet => match turn {
                Some(Turn::Working { .. })
                    if calls.is_empty() && !background && quiet >= thresholds.stuck_after =>
                {
                    quiet_since("no activity mid-turn".into())
                }
                _ => None,
            },
            When::PullRequestReady => match (turn, &agent.ready) {
                (Some(Turn::Replied { .. }), Some(ready)) => quiet_since(ready.detail()),
                _ => None,
            },
            When::Replied => match turn {
                Some(Turn::Replied { preview })
                    if session && !background && quiet >= thresholds.idle_after =>
                {
                    quiet_since(preview.clone())
                }
                _ => None,
            },
        };
        RULES.iter().find_map(|(when, reason)| {
            let (detail, since) = applies(when)?;
            Some(Attention {
                reason: *reason,
                detail,
                since,
            })
        })
    }
}

fn ask_detail(ask: &Ask) -> String {
    match ask {
        Ask::Plan(plan) if !plan.is_empty() => format!("approve plan: {plan}"),
        Ask::Plan(_) => "approve the plan".to_owned(),
        Ask::Question(Some(question)) => question.clone(),
        Ask::Question(None) => "has a question".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::transcript::{Event, Line};
    use crate::test_utils::{
        ask, at, build, call, edit, edit_done, folded, line, output, reply, result, tool_use,
    };

    /// What the session that folded `lines` needs at `time`.
    fn attention(lines: Vec<Line>, time: &str) -> Option<Attention> {
        let agent = Agent::from(&folded(lines));
        Attention::of(&agent, at(time), &Thresholds::default())
    }

    fn found(reason: Reason, detail: &str, since: &str) -> Option<Attention> {
        let (detail, since) = (detail.to_owned(), Some(at(since)));
        Some(Attention {
            reason,
            detail,
            since,
        })
    }

    #[test]
    fn attention_shows_the_newest_question_or_plan() {
        let asks = |asked| vec![edit(), tool_use("10:00:05", ask("q1", asked))];
        let question = |text: Option<&str>| Ask::Question(text.map(Into::into));

        assert_eq!(
            attention(asks(question(Some("Which database?"))), "10:00:06"),
            found(Reason::Question, "Which database?", "10:00:05")
        );
        assert_eq!(
            attention(asks(question(None)), "10:00:06"),
            found(Reason::Question, "has a question", "10:00:05")
        );
        assert_eq!(
            attention(asks(Ask::Plan("Add caching".into())), "10:00:06"),
            found(Reason::Question, "approve plan: Add caching", "10:00:05")
        );
        assert_eq!(
            attention(asks(Ask::Plan(String::new())), "10:00:06"),
            found(Reason::Question, "approve the plan", "10:00:05")
        );
    }

    #[test]
    fn attention_flags_a_slow_tool_call_but_not_a_subagent_as_a_permission_prompt() {
        let agent = tool_use("09:59:00", call("Agent", &[("id", "a1")]));

        assert_eq!(attention(vec![build()], "10:00:09"), None);
        assert_eq!(
            attention(vec![agent.clone(), build()], "10:00:10"),
            found(Reason::Permission, "Bash cargo build", "10:00:00")
        );
        assert_eq!(attention(vec![agent], "10:10:00"), None);
    }

    #[test]
    fn attention_flags_own_work_quiet_until_home_as_stuck() {
        let mut started = result("10:00:02", Some("b1"), false);
        started.events.push(Event::BackgroundStarted("bg1".into()));

        assert_eq!(
            attention(vec![build()], "10:15:00"),
            found(Reason::Stuck, "no news from Bash cargo build", "10:00:00")
        );
        assert_eq!(
            attention(vec![build(), started.clone()], "10:15:02"),
            found(Reason::Stuck, "no news from a background task", "10:00:02")
        );
        assert_eq!(attention(vec![build(), started], "11:00:02"), None);
    }

    #[test]
    fn attention_shows_a_failed_tool_after_a_quiet_spell() {
        let failed = result("10:00:01", Some("e1"), true);

        assert_eq!(attention(vec![edit(), failed.clone()], "10:00:15"), None);
        assert_eq!(
            attention(vec![edit(), failed], "10:00:16"),
            found(Reason::Error, "Edit main.rs failed", "10:00:01")
        );
    }

    #[test]
    fn attention_flags_a_quiet_turn_as_stuck() {
        assert_eq!(attention(vec![edit(), edit_done()], "10:02:00"), None);
        assert_eq!(
            attention(vec![edit(), edit_done()], "10:02:01"),
            found(Reason::Stuck, "no activity mid-turn", "10:00:01")
        );
    }

    #[test]
    fn attention_waits_for_a_session_reply_after_the_idle_time() {
        let replied = vec![edit(), edit_done(), reply()];
        let started = line("10:01:00", vec![Event::BackgroundStarted("bg1".into())]);
        let mut subagent = Agent::from(&folded(replied.clone()));
        let (agent_type, description) = (None, None);
        subagent.who = Who::Subagent {
            agent_type,
            description,
        };

        assert_eq!(attention(replied.clone(), "10:01:59"), None);
        assert_eq!(
            attention(replied.clone(), "10:02:00"),
            found(Reason::Reply, "Done", "10:01:00")
        );
        assert_eq!(
            attention([replied, vec![started]].concat(), "10:05:00"),
            None
        );
        let thresholds = Thresholds::default();
        assert_eq!(Attention::of(&subagent, at("10:05:00"), &thresholds), None);
    }

    #[test]
    fn attention_shows_a_created_pull_request_at_once_whatever_runs_in_the_background() {
        let create = call("Bash", &[("id", "p1"), ("command", "gh pr create --fill")]);
        let url = "https://github.com/acme/app/pull/7";
        let mut created = output("10:00:30", Some("p1"), false, &[url]);
        created.events.push(Event::BackgroundStarted("bg1".into()));
        let lines = vec![tool_use("10:00:20", create), created, reply()];

        assert_eq!(
            attention(lines, "10:01:00"),
            found(
                Reason::PullRequestReady,
                "GH #7 ready for review",
                "10:01:00"
            )
        );
    }
}
