//! One agent's state, folded from its transcript lines.

use std::collections::VecDeque;
use std::path::PathBuf;

use chrono::{DateTime, Utc};

use crate::domain::agent::{Activity, Pending, Turn, Who, Workflow};
use crate::domain::classify;
use crate::domain::metadata::model;
use crate::domain::metadata::pr::{PrCommand, PrState};
use crate::domain::metadata::tokens::Tokens;
use crate::domain::room::Department;
use crate::domain::tool_summary::{self, ToolSummary};
use crate::domain::transcript::{Event, Line, Note, Waits};

/// Recent tool summaries kept for the details pane.
const RECENT_SUMMARIES: usize = 20;

/// Calls tracked while they wait for their results.
const MAX_CALLS: usize = 16;

/// Background tasks tracked while they run.
const MAX_BACKGROUND: usize = 32;

/// One agent, built up from its transcript lines in order.
#[derive(Clone, Debug)]
pub struct AgentState {
    pub(super) id: PathBuf,
    pub(super) who: Who,
    pub(super) project_dir: String,
    pub(super) cwd: Option<String>,
    pub(super) branch: Option<String>,
    pub(super) model: Option<String>,
    pub(super) started: Option<DateTime<Utc>>,

    /// When the latest line with events was written.
    pub(super) last_at: Option<DateTime<Utc>>,
    pub(super) turn: Turn,

    /// The room the agent's tool calls put it in.
    pub(super) tool_room: Option<Department>,
    pub(super) recent: VecDeque<ToolSummary>,
    pub(super) outstanding: Outstanding,
    pub(super) pr: PrState,

    /// `None` until the transcript reports usage.
    pub(super) tokens: Option<Tokens>,
}

impl AgentState {
    /// A transcript at `id` in the encoded project directory `project_dir`,
    /// begun at `started` when its first lines say so. A subagent starts in the
    /// room its type, else its description, names.
    pub fn new(
        id: PathBuf,
        project_dir: String,
        who: Who,
        started: Option<DateTime<Utc>>,
    ) -> AgentState {
        let tool_room = match &who {
            Who::Session { .. } => None,
            Who::Subagent {
                agent_type,
                description,
            } => [agent_type, description]
                .into_iter()
                .flatten()
                .find_map(|text| classify::delegation(text)),
        };
        AgentState {
            id,
            who,
            project_dir,
            cwd: None,
            branch: None,
            model: None,
            started,
            last_at: None,
            turn: Turn::Unknown,
            tool_room,
            recent: VecDeque::new(),
            outstanding: Outstanding::default(),
            pr: PrState::default(),
            tokens: None,
        }
    }

    /// Takes the pull requests, titles and token usage that `earlier`, folded
    /// from the lines before the ones this agent reads, found.
    pub fn adopt(&mut self, earlier: AgentState) {
        (self.pr, self.tokens) = (earlier.pr, earlier.tokens);
        if let (
            Who::Session {
                custom_title,
                summary,
                ..
            },
            Who::Session {
                custom_title: earlier_title,
                summary: earlier_summary,
                ..
            },
        ) = (&mut self.who, earlier.who)
        {
            (*custom_title, *summary) = (earlier_title, earlier_summary);
        }
    }

    /// The directory to read a workflow state from: a session's working directory.
    pub fn workflow_dir(&self) -> Option<&str> {
        match self.who {
            Who::Session { .. } => self.cwd.as_deref(),
            Who::Subagent { .. } => None,
        }
    }

    /// Records a session's workflow state. Returns whether it changed.
    pub fn set_workflow(&mut self, state: Option<Workflow>) -> bool {
        match &mut self.who {
            Who::Session { workflow, .. } if *workflow != state => {
                *workflow = state;
                true
            }
            Who::Session { .. } | Who::Subagent { .. } => false,
        }
    }

    /// Folds in the transcript's next line.
    pub fn apply(&mut self, line: Line) {
        self.cwd = line.cwd.or(self.cwd.take());
        self.branch = line.branch.or(self.branch.take());
        let model = line.model.as_deref().and_then(model::short);
        self.model = model.or(self.model.take());
        if let Some(usage) = line.usage {
            self.tokens.get_or_insert_default().add(usage);
        }
        match (line.note, &mut self.who) {
            (Some(Note::PrLink(pull_request)), _) => self.pr.link(pull_request),
            (
                Some(Note::CustomTitle(s)),
                Who::Session {
                    custom_title: t, ..
                },
            ) => *t = Some(s),
            (Some(Note::Summary(s)), Who::Session { summary: t, .. }) => *t = Some(s),
            _ => {}
        }
        self.started = self.started.or(line.at);
        for event in line.events {
            self.last_at = line.at.or(self.last_at);
            match event {
                Event::ToolUse(call) => {
                    if let Some(room) = classify::classify(&call, self.tool_room) {
                        self.tool_room = Some(room);
                    }
                    let summary = tool_summary::summarize(&call, line.at);
                    let pending = Pending {
                        waits: call.waits(),
                        pr: call.input.command.as_deref().and_then(PrCommand::of),
                        id: call.id,
                        label: summary.label(),
                        since: line.at,
                    };
                    self.outstanding.call(pending);
                    push_bounded(&mut self.recent, summary, RECENT_SUMMARIES);
                    self.turn = Turn::Working { failed: None };
                }
                Event::ToolResult(result) => {
                    let call = self.outstanding.settle(result.id.as_deref());
                    if let Some(command) = call.as_ref().and_then(|c| c.pr) {
                        self.pr.settle(command, result.is_error, &result.output);
                    }
                    let failed = result
                        .is_error
                        .then(|| call.map_or_else(|| "a tool".to_owned(), |c| c.label));
                    self.turn = Turn::Working { failed };
                }
                Event::Prompt => {
                    self.outstanding.clear_calls();
                    self.turn = Turn::Working { failed: None };
                }
                Event::Reply { preview } => self.turn = Turn::Replied { preview },
                Event::BackgroundStarted(task) => self.outstanding.start(task),
                Event::BackgroundFinished(task) => self.outstanding.finish(&task),
            }
        }
    }
}

/// Unanswered calls, oldest first, and the set of background shells,
/// monitors and subagents that have not reported ending.
#[derive(Clone, Debug, Default)]
pub(super) struct Outstanding {
    calls: VecDeque<Pending>,
    background: VecDeque<String>,
}

impl Outstanding {
    pub(super) fn call(&mut self, pending: Pending) {
        push_bounded(&mut self.calls, pending, MAX_CALLS);
    }

    /// Settles the call with `id`, or the latest call when there is no id.
    /// An unknown id settles nothing.
    pub(super) fn settle(&mut self, id: Option<&str>) -> Option<Pending> {
        let index = match id {
            Some(id) => self.calls.iter().position(|p| p.id.as_deref() == Some(id)),
            None => self.calls.len().checked_sub(1),
        };
        index.and_then(|i| self.calls.remove(i))
    }

    /// Drops every call. Background tasks keep running.
    pub(super) fn clear_calls(&mut self) {
        self.calls.clear();
    }

    pub(super) fn start(&mut self, task: String) {
        if !self.background.contains(&task) {
            push_bounded(&mut self.background, task, MAX_BACKGROUND);
        }
    }

    pub(super) fn finish(&mut self, task: &str) {
        self.background.retain(|t| t != task);
    }

    /// Asking the person wins over own work, which wins over the turn.
    pub(super) fn activity(&self, turn: &Turn) -> Activity {
        let asking = self.calls.iter().rev().find_map(|p| match &p.waits {
            Waits::Person(ask) => Some(Activity::Asking {
                ask: ask.clone(),
                since: p.since,
            }),
            Waits::Subagent | Waits::Tool => None,
        });
        asking.unwrap_or_else(|| {
            if self.calls.is_empty() && self.background.is_empty() {
                Activity::Turn(turn.clone())
            } else {
                Activity::OwnWork {
                    calls: self.calls.iter().cloned().collect(),
                    background: !self.background.is_empty(),
                    turn: turn.clone(),
                }
            }
        })
    }
}

/// Appends `item`, dropping the oldest item once `ring` holds `cap`.
pub(super) fn push_bounded<T>(ring: &mut VecDeque<T>, item: T, cap: usize) {
    if ring.len() == cap {
        ring.pop_front();
    }
    ring.push_back(item);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::agent::Agent;
    use crate::domain::transcript::Ask;
    use crate::test_utils::{at, build, call, edit, edit_done, folded, line, result, tool_use};

    fn working(failed: Option<&str>) -> Turn {
        Turn::Working {
            failed: failed.map(str::to_owned),
        }
    }

    #[test]
    fn apply_keeps_the_latest_recent_actions() {
        let state = folded((0..RECENT_SUMMARIES + 5).map(|_| edit()));

        assert_eq!(state.recent.len(), RECENT_SUMMARIES);
    }

    #[test]
    fn apply_marks_the_turn_failed_with_the_settled_call_or_a_tool() {
        let no_id = result("10:00:02", None, false);
        let unknown = result("10:00:03", Some("zz"), true);
        let failed = result("10:00:04", Some("e1"), true);
        let activity = |lines| Agent::from(&folded(lines)).activity;
        let edit_call = Pending {
            id: Some("e1".into()),
            waits: Waits::Tool,
            label: "Edit main.rs".into(),
            since: Some(at("10:00:00")),
            pr: None,
        };

        assert_eq!(
            activity(vec![edit(), build(), no_id.clone(), unknown]),
            Activity::OwnWork {
                calls: vec![edit_call],
                background: false,
                turn: working(Some("a tool")),
            }
        );
        assert_eq!(
            activity(vec![edit(), build(), no_id, failed]),
            Activity::Turn(working(Some("Edit main.rs")))
        );
    }

    #[test]
    fn apply_clears_calls_but_not_background_tasks_on_a_prompt() {
        let started = line("10:00:01", vec![Event::BackgroundStarted("bg1".into())]);
        let prompt = line("10:00:02", vec![Event::Prompt]);

        assert_eq!(
            Agent::from(&folded([build(), started, prompt])).activity,
            Activity::OwnWork {
                calls: vec![],
                background: true,
                turn: working(None)
            }
        );
    }

    #[test]
    fn apply_moves_last_at_only_on_lines_with_events() {
        let state = folded([line("09:00:00", vec![]), edit()]);

        assert_eq!(state.started, Some(at("09:00:00")));
        assert_eq!(state.last_at, Some(at("10:00:00")));
    }

    #[test]
    fn apply_keeps_the_room_and_model_when_a_line_names_none() {
        let skill = tool_use("10:00:10", call("Skill", &[("skill", "commit")]));
        let mut synthetic = edit_done();
        synthetic.model = Some("<synthetic>".into());
        let agent = Agent::from(&folded([edit(), skill, synthetic]));

        assert_eq!(agent.room, Some(Department::Dev));
        assert_eq!(agent.model.as_deref(), Some("opus-5.5"));
        assert_eq!(agent.recent[0].label(), "Skill commit");
    }

    fn pending(id: &str, waits: Waits) -> Pending {
        let since = Some(at("10:00:00"));
        let (id, label) = (Some(id.to_owned()), format!("Tool {id}"));
        Pending {
            id,
            waits,
            label,
            since,
            pr: None,
        }
    }

    #[test]
    fn calls_and_background_tasks_are_bounded_and_tasks_are_a_set() {
        let mut outstanding = Outstanding::default();
        (0..MAX_CALLS + 1).for_each(|i| outstanding.call(pending(&i.to_string(), Waits::Tool)));
        (0..MAX_BACKGROUND + 1).for_each(|i| outstanding.start(i.to_string()));
        outstanding.start("32".into());

        assert_eq!(
            (outstanding.calls.len(), outstanding.background.len()),
            (MAX_CALLS, MAX_BACKGROUND)
        );
        assert_eq!(outstanding.calls[0].id.as_deref(), Some("1"));
        assert_eq!(outstanding.background[0], "1");
    }

    #[test]
    fn activity_puts_the_newest_question_before_own_work() {
        let question = |text: &str| Waits::Person(Ask::Question(Some(text.into())));
        let mut outstanding = Outstanding::default();
        outstanding.call(pending("q1", question("First")));
        outstanding.call(pending("q2", question("Second")));
        outstanding.call(pending("b1", Waits::Tool));

        assert_eq!(
            outstanding.activity(&Turn::Unknown),
            Activity::Asking {
                ask: Ask::Question(Some("Second".into())),
                since: Some(at("10:00:00"))
            }
        );
    }
}
