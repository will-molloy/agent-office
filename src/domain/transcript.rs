//! What transcript lines say happened.

use chrono::{DateTime, Utc};

use crate::domain::metadata::pr::PullRequest;
use crate::domain::metadata::tokens::Usage;

/// What one transcript line contributes to its agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub at: Option<DateTime<Utc>>,
    pub cwd: Option<String>,

    /// The git branch, never empty.
    pub branch: Option<String>,

    /// The model id an assistant line names, as written.
    pub model: Option<String>,
    pub usage: Option<Usage>,
    pub note: Option<Note>,
    pub events: Vec<Event>,
}

/// What a line of its own type records about the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// The person renamed the session. Never blank.
    CustomTitle(String),

    /// The session was summarised or titled. Never blank.
    Summary(String),

    /// A pull request was linked to the session.
    PrLink(PullRequest),
}

/// One thing that happened in a transcript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    ToolUse(Box<ToolCall>),
    ToolResult(ToolResult),

    /// The person sent a prompt.
    Prompt,

    /// The assistant wrote text without calling a tool, ending its turn.
    Reply {
        preview: String,
    },

    /// A tool started a background shell, monitor or subagent with this task id.
    BackgroundStarted(String),

    /// The background task with this id ended.
    BackgroundFinished(String),
}

/// A tool's result, matched to its call by id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolResult {
    pub id: Option<String>,
    pub is_error: bool,

    /// Every string in the result's content, in order.
    pub output: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    pub id: Option<String>,
    pub tool: Tool,
    pub input: ToolInput,
}

/// The input fields the rules read, whatever the tool.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolInput {
    pub file_path: Option<String>,
    pub command: Option<String>,
    pub pattern: Option<String>,
    pub url: Option<String>,
    pub subagent_type: Option<String>,
    pub description: Option<String>,
    pub skill: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tool {
    Ask(Ask),
    Builtin(Builtin),

    /// `mcp__<server>__<tool>`, where `tool` is `None` when the name has no second `__`.
    Mcp {
        server: String,
        tool: Option<String>,
    },
    Other(String),
}

/// A call that waits on the person's answer, with the first line of its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// `AskUserQuestion`, with the first question's header or text when there is one.
    Question(Option<String>),

    /// `ExitPlanMode`, with the plan's first line, empty when the plan is missing.
    Plan(String),
}

/// What an unanswered call waits on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Waits {
    Person(Ask),
    Subagent,
    Tool,
}

/// Declares `Builtin` with each tool's transcript name.
macro_rules! builtins {
    ($($tool:ident = $name:literal),* $(,)?) => {
        /// The built-in tools that the rules tell apart.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Builtin {
            $($tool),*
        }

        impl Builtin {
            const ALL: &[Builtin] = &[$(Builtin::$tool),*];

            pub fn name(self) -> &'static str {
                match self {
                    $(Builtin::$tool => $name),*
                }
            }
        }
    };
}

builtins! {
    EnterPlanMode = "EnterPlanMode",
    Agent = "Agent",
    Task = "Task",
    Skill = "Skill",
    Read = "Read",
    Grep = "Grep",
    Glob = "Glob",
    Ls = "LS",
    WebFetch = "WebFetch",
    WebSearch = "WebSearch",
    ToolSearch = "ToolSearch",
    NotebookRead = "NotebookRead",
    Edit = "Edit",
    MultiEdit = "MultiEdit",
    Write = "Write",
    NotebookEdit = "NotebookEdit",
}

impl Tool {
    /// The tool called `name`, for every tool except the two that ask the person.
    pub fn named(name: &str) -> Tool {
        if let Some(rest) = name.strip_prefix("mcp__") {
            let (server, tool) = match rest.split_once("__") {
                Some((server, tool)) => (server, Some(tool.to_owned())),
                None => (rest, None),
            };
            return Tool::Mcp {
                server: server.to_owned(),
                tool,
            };
        }
        match Builtin::ALL.iter().find(|b| b.name() == name) {
            Some(&builtin) => Tool::Builtin(builtin),
            None => Tool::Other(name.to_owned()),
        }
    }

    /// The name to show: an MCP tool's last `__` part, else the tool's name.
    pub fn shown(&self) -> &str {
        match self {
            Tool::Ask(Ask::Question(_)) => "AskUserQuestion",
            Tool::Ask(Ask::Plan(_)) => "ExitPlanMode",
            Tool::Builtin(builtin) => builtin.name(),
            Tool::Mcp { server, tool: None } => server,
            Tool::Mcp {
                tool: Some(tool), ..
            } => tool.rsplit("__").next().unwrap_or(tool),
            Tool::Other(name) => name,
        }
    }
}

impl ToolCall {
    pub fn waits(&self) -> Waits {
        match &self.tool {
            Tool::Ask(ask) => Waits::Person(ask.clone()),
            Tool::Builtin(Builtin::Agent | Builtin::Task) => Waits::Subagent,
            Tool::Builtin(_) | Tool::Mcp { .. } | Tool::Other(_) => Waits::Tool,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_reads_builtin_mcp_and_other_names() {
        for &builtin in Builtin::ALL {
            assert_eq!(Tool::named(builtin.name()), Tool::Builtin(builtin));
        }
        let mcp = |server: &str, tool: Option<&str>| Tool::Mcp {
            server: server.into(),
            tool: tool.map(Into::into),
        };
        assert_eq!(Tool::named("mcp__a__b__c"), mcp("a", Some("b__c")));
        assert_eq!(Tool::named("mcp__a"), mcp("a", None));
        assert_eq!(Tool::named("Bash"), Tool::Other("Bash".into()));
    }

    #[test]
    fn shown_names_an_mcp_tool_by_its_last_part() {
        let shown = |name: &str| Tool::named(name).shown().to_owned();

        assert_eq!(shown("mcp__a__b__c"), "c");
        assert_eq!(shown("mcp__a"), "a");
        assert_eq!(shown("mcp__a__"), "");
        assert_eq!(shown("LS"), "LS");
    }
}
