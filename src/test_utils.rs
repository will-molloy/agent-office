//! Builders for synthetic transcripts, as parsed lines or as JSON.

use std::path::PathBuf;

use chrono::{DateTime, Utc};

use crate::domain::agent::{Agent, Who};
use crate::domain::agent_state::AgentState;
use crate::domain::transcript::{Ask, Event, Line, Tool, ToolCall, ToolInput, ToolResult};

/// The UTC time of day `time`, such as `10:00:00`, on the day every synthetic line is written.
pub fn at(time: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(&format!("2026-01-01T{time}Z"))
        .unwrap()
        .to_utc()
}

/// A call to `name` with `id` and input fields given as JSON keys and values.
pub fn call(name: &str, fields: &[(&str, &str)]) -> ToolCall {
    let mut call = ToolCall {
        id: None,
        tool: Tool::named(name),
        input: ToolInput::default(),
    };
    for &(key, value) in fields {
        let input = &mut call.input;
        let field = match key {
            "id" => &mut call.id,
            "file_path" => &mut input.file_path,
            "command" => &mut input.command,
            "pattern" => &mut input.pattern,
            "url" => &mut input.url,
            "subagent_type" => &mut input.subagent_type,
            "description" => &mut input.description,
            "skill" => &mut input.skill,
            _ => panic!("unknown tool call field {key}"),
        };
        *field = Some(value.to_owned());
    }
    call
}

pub fn line(time: &str, events: Vec<Event>) -> Line {
    Line {
        at: Some(at(time)),
        events,
        ..Line::default()
    }
}

/// Asks the person as call `id`.
pub fn ask(id: &str, ask: Ask) -> ToolCall {
    ToolCall {
        tool: Tool::Ask(ask),
        ..call("?", &[("id", id)])
    }
}

pub fn tool_use(time: &str, call: ToolCall) -> Line {
    line(time, vec![Event::ToolUse(Box::new(call))])
}

pub fn result(time: &str, id: Option<&str>, is_error: bool) -> Line {
    output(time, id, is_error, &[])
}

/// A result whose content holds the strings `output`.
pub fn output(time: &str, id: Option<&str>, is_error: bool, output: &[&str]) -> Line {
    let (id, output) = (id.map(str::to_owned), output.iter().map(|s| s.to_string()));
    let result = ToolResult {
        id,
        is_error,
        output: output.collect(),
    };
    line(time, vec![Event::ToolResult(result)])
}

/// A session in `/home/dev/api-repo` that has seen no lines.
pub fn session() -> AgentState {
    let (id, dir) = (PathBuf::from("s.jsonl"), "-home-dev-api-repo".into());
    AgentState::new(id, dir, Who::session(), None)
}

/// Edits `main.rs` as call `e1` at 10:00:00, on a ticket branch.
pub fn edit() -> Line {
    let call = call(
        "Edit",
        &[
            ("id", "e1"),
            ("file_path", "/home/dev/api-repo/src/main.rs"),
        ],
    );
    Line {
        cwd: Some("/home/dev/api-repo".into()),
        branch: Some("feat/abc-123-health".into()),
        model: Some("claude-opus-5-5".into()),
        ..tool_use("10:00:00", call)
    }
}

/// The edit's result at 10:00:01.
pub fn edit_done() -> Line {
    result("10:00:01", Some("e1"), false)
}

/// Runs `cargo build` as call `b1` at 10:00:00.
pub fn build() -> Line {
    let call = call("Bash", &[("id", "b1"), ("command", "cargo build")]);
    tool_use("10:00:00", call)
}

/// Replies at 10:01:00.
pub fn reply() -> Line {
    let preview = "Done".to_owned();
    line("10:01:00", vec![Event::Reply { preview }])
}

/// The session after folding `lines` in order.
pub fn folded(lines: impl IntoIterator<Item = Line>) -> AgentState {
    let mut agent = session();
    lines.into_iter().for_each(|line| agent.apply(line));
    agent
}

/// The session after folding `lines`, at path `id` and labelled `label`.
pub fn named(id: &str, label: &str, lines: Vec<Line>) -> Agent {
    let mut agent = Agent::from(&folded(lines));
    (agent.id, agent.label) = (id.into(), label.into());
    agent
}

/// An empty directory of its own for the test that names it `name`.
pub fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("agent-office-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Transcript lines as sessions write them.
pub mod json {
    use serde_json::{Value, json};

    /// A line of type `kind` written at `time` on the synthetic day, with `fields` added.
    pub fn line(kind: &str, time: &str, fields: Value) -> String {
        let mut line = json!({ "type": kind, "timestamp": format!("2026-01-01T{time}Z") });
        let Value::Object(fields) = fields else {
            panic!("fields must be an object")
        };
        line.as_object_mut().unwrap().extend(fields);
        line.to_string()
    }

    /// An assistant line with `content` blocks.
    pub fn assistant(time: &str, content: Value) -> String {
        let message = json!({ "model": "claude-opus-5-5", "content": content });
        line("assistant", time, json!({ "message": message }))
    }

    pub fn tool_use(time: &str, id: &str, name: &str, input: Value) -> String {
        let block = json!({ "type": "tool_use", "id": id, "name": name, "input": input });
        assistant(time, json!([block]))
    }

    pub fn tool_result(time: &str, id: &str) -> String {
        let block = json!({ "type": "tool_result", "tool_use_id": id, "content": "ok" });
        line("user", time, json!({ "message": { "content": [block] } }))
    }

    pub fn reply(time: &str, text: &str) -> String {
        assistant(time, json!([{ "type": "text", "text": text }]))
    }
}
