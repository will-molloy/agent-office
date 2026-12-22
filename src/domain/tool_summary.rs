//! Short, display-safe summaries of tool calls.
//!
//! A summary keeps the tool name and a short target: a file name, the first
//! words of a command, a host name or a search pattern. It never keeps file
//! contents, full paths or full commands.

use chrono::{DateTime, Utc};

use crate::domain::transcript::ToolCall;
use crate::shell;
use crate::text;

/// Longest target kept, in characters.
const MAX_TARGET: usize = 24;

/// Words of a command kept.
const COMMAND_WORDS: usize = 2;

/// A tool call reduced to what the office shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSummary {
    pub tool: String,
    pub target: Option<String>,
    pub at: Option<DateTime<Utc>>,
}

impl ToolSummary {
    /// The tool and target on one line, such as `Edit main.rs`.
    pub fn label(&self) -> String {
        match &self.target {
            Some(target) => format!("{} {target}", self.tool),
            None => self.tool.clone(),
        }
    }
}

pub fn summarize(call: &ToolCall, at: Option<DateTime<Utc>>) -> ToolSummary {
    ToolSummary {
        tool: call.tool.shown().to_owned(),
        target: target(call).map(|t| text::truncate(&t, MAX_TARGET)),
        at,
    }
}

/// The first input field present, shortened. An empty command gives no target.
fn target(call: &ToolCall) -> Option<String> {
    let input = &call.input;
    if let Some(command) = &input.command {
        let segments = shell::work_segments(command);
        let words = segments.first()?.iter().take(COMMAND_WORDS);
        let shown: Vec<&str> = words
            .map(|w| {
                if w.contains(['/', '\\']) {
                    shell::file_name(w)
                } else {
                    w
                }
            })
            .collect();
        return Some(shown.join(" "));
    }
    input
        .pattern
        .clone()
        .or_else(|| {
            input
                .file_path
                .as_deref()
                .map(|p| shell::file_name(p).to_owned())
        })
        .or_else(|| input.url.as_deref().map(|u| host(u).to_owned()))
        .or_else(|| input.skill.clone())
        .or_else(|| input.subagent_type.clone())
        .or_else(|| input.description.clone())
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', '?', '#']).next().unwrap_or(rest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::call;

    fn label(name: &str, fields: &[(&str, &str)]) -> String {
        summarize(&call(name, fields), None).label()
    }

    #[test]
    fn summarize_shows_the_tool_and_a_short_target() {
        let one = |name, key, value| label(name, &[(key, value)]);
        let bash = |command| one("Bash", "command", command);
        let grep = one("Grep", "pattern", "a very long search pattern that goes on");
        let agent = [("subagent_type", "Explore"), ("description", "Map")];

        assert_eq!(one("Edit", "file_path", "/a/src/main.rs"), "Edit main.rs");
        assert_eq!(bash("cd /app && cargo test --all"), "Bash cargo test");
        assert_eq!(
            bash("/usr/bin/python3 /dev/run.py -f"),
            "Bash python3 run.py"
        );
        assert_eq!(label("Bash", &[("command", ""), ("pattern", "p")]), "Bash");
        assert_eq!(one("WebFetch", "url", "http://ex.com?q"), "WebFetch ex.com");
        assert_eq!(grep, "Grep a very long search patt…");
        assert_eq!(label("Agent", &agent), "Agent Explore");
        assert_eq!(label("mcp__docs_server__search_pages", &[]), "search_pages");
    }
}
