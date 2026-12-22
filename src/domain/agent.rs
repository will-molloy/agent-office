//! One agent as the rest of the app sees it: everything the view needs that
//! does not depend on the time.

use std::path::PathBuf;
use std::sync::Arc;

use chrono::{DateTime, Utc};

use crate::domain::agent_state::AgentState;
use crate::domain::metadata::pr::{PrCommand, PullRequest, Ready};
use crate::domain::metadata::tokens::{Tokens, Totals};
use crate::domain::room::Department;
use crate::domain::tool_summary::ToolSummary;
use crate::domain::transcript::{Ask, Waits};
use crate::shell;
use crate::text;

/// Longest label kept, in characters. The UI fits it to the space it has.
const MAX_LABEL: usize = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub id: PathBuf,
    pub who: Who,
    pub label: String,
    pub project: String,

    /// The last part of the working directory.
    pub folder: Option<String>,
    pub branch: Option<String>,
    pub model: Option<String>,
    pub started: Option<DateTime<Utc>>,
    pub last_at: Option<DateTime<Utc>>,
    pub activity: Activity,

    /// The room the agent's work puts it in, before idling is considered:
    /// its workflow role's room, else its tool calls' room.
    pub room: Option<Department>,

    /// The AI-DLC workflow stage.
    pub stage: Option<String>,

    /// Newest first.
    pub recent: Arc<[ToolSummary]>,

    /// The latest pull request it created or viewed.
    pub pull_request: Option<PullRequest>,

    /// The pull request a session created and has not closed.
    pub ready: Option<Ready>,
    pub tokens: Option<Totals>,
}

/// Whose transcript it is, with the names each kind can be labelled by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Who {
    Session {
        /// The latest name the person gave the session.
        custom_title: Option<String>,

        /// The latest summary saved for the session.
        summary: Option<String>,

        /// The AI-DLC workflow state in the session's working directory.
        workflow: Option<Workflow>,
    },
    Subagent {
        agent_type: Option<String>,
        description: Option<String>,
    },
}

impl Who {
    /// A session with no title or workflow yet.
    pub fn session() -> Who {
        Who::Session {
            custom_title: None,
            summary: None,
            workflow: None,
        }
    }
}

/// What an AI-DLC workflow state file says: the room its active agent's role
/// works in, if the role is known, and the current stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workflow {
    pub room: Option<Department>,
    pub stage: Option<String>,
}

/// Where the agent is in its turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Nothing seen yet.
    Unknown,

    /// Mid-turn: it called a tool, got a result or got a prompt. `failed` is
    /// the label of the call whose result just failed.
    Working { failed: Option<String> },

    /// It replied and ended its turn.
    Replied { preview: String },
}

/// What the agent is doing or waiting on. Status and attention read only this.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Activity {
    /// The newest call that asks the person, and when it was made.
    Asking {
        ask: Ask,
        since: Option<DateTime<Utc>>,
    },

    /// Waiting on its own tool calls, oldest first, or on background tasks.
    OwnWork {
        calls: Vec<Pending>,
        background: bool,
        turn: Turn,
    },

    /// Nothing outstanding, so the turn decides.
    Turn(Turn),
}

/// A tool call waiting for its result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub id: Option<String>,
    pub waits: Waits,

    /// The call's summary label, such as `Bash cargo build`.
    pub label: String,
    pub since: Option<DateTime<Utc>>,

    /// What the call's command does to a pull request.
    pub pr: Option<PrCommand>,
}

impl From<&AgentState> for Agent {
    fn from(state: &AgentState) -> Agent {
        let folder = state
            .cwd
            .as_deref()
            .map(shell::file_name)
            .filter(|f| !f.is_empty());
        let project = folder.unwrap_or_else(|| project_name(&state.project_dir));
        let (name, workflow, ready) = match &state.who {
            Who::Session {
                custom_title,
                summary,
                workflow,
            } => (
                custom_title.as_ref().or(summary.as_ref()),
                workflow.as_ref(),
                state.pr.ready(),
            ),
            Who::Subagent {
                agent_type,
                description,
            } => (description.as_ref().or(agent_type.as_ref()), None, None),
        };
        let place = match (folder, &state.branch) {
            (Some(folder), Some(branch)) => format!("{folder} · {branch}"),
            _ => project.to_owned(),
        };
        Agent {
            id: state.id.clone(),
            who: state.who.clone(),
            label: text::truncate(name.unwrap_or(&place), MAX_LABEL),
            project: project.to_owned(),
            folder: folder.map(str::to_owned),
            branch: state.branch.clone(),
            model: state.model.clone(),
            started: state.started,
            last_at: state.last_at,
            activity: state.outstanding.activity(&state.turn),
            room: workflow.and_then(|w| w.room).or(state.tool_room),
            stage: workflow.and_then(|w| w.stage.clone()),
            recent: state.recent.iter().rev().cloned().collect(),
            pull_request: state.pr.latest().cloned(),
            ready,
            tokens: state.tokens.as_ref().map(Tokens::totals),
        }
    }
}

/// The project name in an encoded directory such as `-home-dev-web`: its last
/// non-empty `-` part, else the whole name.
fn project_name(dir: &str) -> &str {
    dir.trim_matches('-')
        .rsplit('-')
        .find(|part| !part.is_empty())
        .unwrap_or(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::metadata::tokens::Usage;
    use crate::domain::transcript::{Line, Note};
    use crate::test_utils::{at, edit, edit_done, folded, session};

    fn note(note: Note) -> Line {
        let note = Some(note);
        Line {
            note,
            ..Line::default()
        }
    }

    fn custom(text: &str) -> Line {
        note(Note::CustomTitle(text.into()))
    }

    fn summary(text: &str) -> Line {
        note(Note::Summary(text.into()))
    }

    #[test]
    fn agent_describes_a_working_session() {
        let (message_id, context, output) = ("m1".into(), 1200, 80);
        let usage = Some(Usage {
            message_id,
            context,
            output,
        });
        assert_eq!(
            Agent::from(&folded([Line { usage, ..edit() }, edit_done()])),
            Agent {
                id: PathBuf::from("s.jsonl"),
                who: session().who,
                label: "api-repo · feat/abc-123-health".into(),
                project: "api-repo".into(),
                folder: Some("api-repo".into()),
                branch: Some("feat/abc-123-health".into()),
                model: Some("opus-5.5".into()),
                started: Some(at("10:00:00")),
                last_at: Some(at("10:00:01")),
                activity: Activity::Turn(Turn::Working { failed: None }),
                room: Some(Department::Dev),
                stage: None,
                recent: Arc::new([ToolSummary {
                    tool: "Edit".into(),
                    target: Some("main.rs".into()),
                    at: Some(at("10:00:00")),
                }]),
                pull_request: None,
                ready: None,
                tokens: Some(Totals { context, output }),
            }
        );
    }

    #[test]
    fn agent_labels_a_session_by_its_latest_rename_then_summary_then_place() {
        let label = |lines: Vec<Line>| Agent::from(&folded(lines)).label;
        let no_branch = Line {
            branch: None,
            ..edit()
        };

        assert_eq!(
            label(vec![edit(), custom("Health endpoint")]),
            "Health endpoint"
        );
        assert_eq!(
            label(vec![custom("Health"), edit(), custom("Health and uptime")]),
            "Health and uptime"
        );
        assert_eq!(
            label(vec![custom("Health endpoint"), summary("Add a check")]),
            "Health endpoint"
        );
        assert_eq!(label(vec![summary("Add a check"), edit()]), "Add a check");
        assert_eq!(label(vec![no_branch]), "api-repo");
        assert_eq!(label(vec![]), "repo");
        assert_eq!(
            label(vec![custom("Bell\u{7} and \u{1b}[31mred")]),
            "Bell and [31mred"
        );
    }

    #[test]
    fn agent_labels_a_subagent_by_its_description_and_places_it_by_its_type() {
        let agent = |agent_type: &str, description: Option<&str>| {
            let agent_type = Some(agent_type.into());
            let description = description.map(Into::into);
            let who = Who::Subagent {
                agent_type,
                description,
            };
            let dir = "-home-dev-web".into();
            let agent = Agent::from(&AgentState::new("a.jsonl".into(), dir, who, None));
            (agent.label, agent.project, agent.room)
        };
        let (described, typed) = (agent("Explore", Some("Map it")), agent("Plan", None));

        assert_eq!(
            described,
            ("Map it".into(), "web".into(), Some(Department::Research))
        );
        assert_eq!(
            typed,
            ("Plan".into(), "web".into(), Some(Department::Design))
        );
    }

    #[test]
    fn agent_is_placed_by_its_workflow_role_before_its_tool_calls() {
        let mut state = folded([edit(), edit_done()]);
        let workflow = |room| Workflow {
            room,
            stage: Some("build-and-test".into()),
        };

        assert!(state.set_workflow(Some(workflow(Some(Department::Test)))));
        assert!(!state.set_workflow(Some(workflow(Some(Department::Test)))));
        let agent = Agent::from(&state);
        assert_eq!(
            (agent.room, agent.stage.as_deref()),
            (Some(Department::Test), Some("build-and-test"))
        );
        state.set_workflow(Some(workflow(None)));
        assert_eq!(Agent::from(&state).room, Some(Department::Dev));
    }

    #[test]
    fn project_name_takes_the_last_part_of_the_encoded_directory() {
        assert_eq!(project_name("-home-dev-web"), "web");
        assert_eq!(project_name("C--dev-api-"), "api");
        assert_eq!(project_name("---"), "---");
    }
}
