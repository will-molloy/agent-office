//! Parses transcript lines.
//!
//! A transcript is JSON Lines, and each line has a `type`. The parser reads
//! `assistant` and `user` lines, saved titles, the `cwd` and `gitBranch` of any
//! line, and the ids of background tasks that start or end. Unknown line types,
//! unknown fields and malformed lines give no events, so a new transcript
//! format degrades to "no activity" instead of an error.

use chrono::DateTime;
use serde_json::Value;

use crate::domain::transcript::{Ask, Event, Line, Title, Tool, ToolCall, ToolInput, ToolResult};
use crate::source::background;
use crate::text;

/// Longest question or reply preview kept, in characters.
const PREVIEW_CHARS: usize = 60;

/// Words kept from the start of an assistant reply.
const PREVIEW_WORDS: usize = 8;

/// Parses one transcript line. Returns `None` for malformed JSON.
pub fn line(text: &str) -> Option<Line> {
    let raw: Value = serde_json::from_str(text.trim()).ok()?;
    let kind = raw["type"].as_str().unwrap_or_default();
    let content = &raw["message"]["content"];
    let mut events = match kind {
        "assistant" => assistant_events(content),
        "user" if raw["isMeta"] != true => user_events(content),
        _ => Vec::new(),
    };
    if kind == "user"
        && let Some(task) = background::started(&raw["toolUseResult"])
    {
        events.push(Event::BackgroundStarted(task));
    }
    if kind != "assistant" {
        events.extend(background::finished(text).map(Event::BackgroundFinished));
    }
    let title = match kind {
        "custom-title" => owned(&raw, "customTitle").map(Title::Custom),
        "ai-title" => owned(&raw, "aiTitle").map(Title::Summary),
        "summary" => owned(&raw, "summary").map(Title::Summary),
        _ => None,
    };
    let (time, assistant) = (
        raw["timestamp"].as_str().unwrap_or_default(),
        kind == "assistant",
    );
    Some(Line {
        at: DateTime::parse_from_rfc3339(time).ok().map(|t| t.to_utc()),
        cwd: owned(&raw, "cwd"),
        branch: owned(&raw, "gitBranch").filter(|b| !b.is_empty()),
        model: owned(&raw["message"], "model").filter(|_| assistant),
        title: title.filter(|(Title::Custom(t) | Title::Summary(t))| !t.trim().is_empty()),
        events,
    })
}

fn owned(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().map(str::to_owned)
}

/// Each tool call, or else the reply in the first text block.
fn assistant_events(content: &Value) -> Vec<Event> {
    let blocks = match content {
        Value::Array(blocks) => blocks,
        Value::String(text) => return vec![reply(text)],
        _ => return Vec::new(),
    };
    let calls: Vec<Event> = blocks_of(blocks, "tool_use").map(tool_use).collect();
    if !calls.is_empty() {
        return calls;
    }
    let text = blocks_of(blocks, "text").find_map(|b| b["text"].as_str());
    text.map(reply).into_iter().collect()
}

/// Each tool result, or else a prompt when the person wrote text.
fn user_events(content: &Value) -> Vec<Event> {
    let blocks = match content {
        Value::Array(blocks) => blocks,
        Value::String(_) => return vec![Event::Prompt],
        _ => return Vec::new(),
    };
    let result = |b: &Value| {
        let (id, is_error) = (owned(b, "tool_use_id"), b["is_error"] == true);
        Event::ToolResult(ToolResult { id, is_error })
    };
    let results: Vec<Event> = blocks_of(blocks, "tool_result").map(result).collect();
    if results.is_empty() && blocks_of(blocks, "text").next().is_some() {
        return vec![Event::Prompt];
    }
    results
}

fn blocks_of<'a>(blocks: &'a [Value], kind: &str) -> impl Iterator<Item = &'a Value> {
    blocks.iter().filter(move |b| b["type"] == kind)
}

fn tool_use(block: &Value) -> Event {
    let input = &block["input"];
    let field = |keys: &[&str]| keys.iter().find_map(|k| owned(input, k));
    let first = &input["questions"][0];
    let question = first["header"].as_str().or(first["question"].as_str());
    let plan = input["plan"].as_str().unwrap_or_default();
    let tool = match block["name"].as_str().unwrap_or("?") {
        "AskUserQuestion" => Tool::Ask(Ask::Question(question.map(first_line))),
        "ExitPlanMode" => Tool::Ask(Ask::Plan(first_line(plan))),
        name => Tool::named(name),
    };
    Event::ToolUse(Box::new(ToolCall {
        id: owned(block, "id"),
        tool,
        input: ToolInput {
            file_path: field(&["file_path", "notebook_path", "path"]),
            command: field(&["command"]),
            pattern: field(&["pattern", "query"]),
            url: field(&["url"]),
            subagent_type: field(&["subagent_type"]),
            description: field(&["description"]),
            skill: field(&["skill"]),
        },
    }))
}

/// The first line with text once Markdown heading and list marks are trimmed.
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .map(|l| l.trim_start_matches(['#', ' ', '-', '*']).trim())
        .find(|l| !l.is_empty())
        .unwrap_or_default();
    text::truncate(line, PREVIEW_CHARS)
}

fn reply(text: &str) -> Event {
    let words: Vec<&str> = text.split_whitespace().take(PREVIEW_WORDS).collect();
    let preview = text::truncate(&words.join(" "), PREVIEW_CHARS);
    Event::Reply { preview }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_utils::{ask, at, call, json, result as finished};

    const T: &str = "10:00:00";

    fn events(text: &str) -> Vec<Event> {
        line(text).unwrap().events
    }

    fn user(content: Value) -> String {
        json::line("user", T, json!({ "message": { "content": content } }))
    }

    #[test]
    fn line_reads_a_tool_call_with_its_context() {
        let input = json!({ "command": "make", "path": "/api", "size": 3 });
        let block = json!({ "type": "tool_use", "id": "b1", "name": "Bash", "input": input });
        let content = json!([{ "type": "text", "text": "Building" }, block]);
        let message = json!({ "model": "claude-opus-5-5", "content": content });
        let text = json!({ "cwd": "/api", "gitBranch": "", "message": message });
        let fields = [("id", "b1"), ("command", "make"), ("file_path", "/api")];

        assert_eq!(
            line(&json::line("assistant", T, text)),
            Some(Line {
                at: Some(at(T)),
                cwd: Some("/api".into()),
                branch: None,
                model: Some("claude-opus-5-5".into()),
                title: None,
                events: vec![Event::ToolUse(Box::new(call("Bash", &fields)))],
            })
        );
    }

    #[test]
    fn line_asks_with_the_first_line_of_a_question_or_plan() {
        let asks = |name, input| events(&json::tool_use(T, "q1", name, input));
        let call = |question| [Event::ToolUse(Box::new(ask("q1", question)))];
        let (question, plan) = ("AskUserQuestion", "ExitPlanMode");
        let asked = |q: Value| json!({ "questions": [q] });
        let header = asked(json!({ "header": "Store", "question": "Which?" }));
        let markdown = asked(json!({ "question": "\n## Which store?\nRedis" }));
        let plan_input = json!({ "plan": "# Plan\n\n- Add a cache" });
        let some = |text: &str| Ask::Question(Some(text.into()));

        assert_eq!(asks(question, header), call(some("Store")));
        assert_eq!(asks(question, markdown), call(some("Which store?")));
        assert_eq!(asks(question, json!({})), call(Ask::Question(None)));
        assert_eq!(asks(plan, plan_input), call(Ask::Plan("Plan".into())));
        assert_eq!(asks(plan, json!({})), call(Ask::Plan(String::new())));
    }

    #[test]
    fn line_reads_results_prompts_and_replies() {
        let failed = finished(T, Some("b1"), true).events;
        let result = json!([{ "type": "tool_result", "tool_use_id": "b1", "is_error": true }]);
        let text = json!([{ "type": "text", "text": "Go" }]);
        let meta = json!({ "isMeta": true, "message": { "content": "x" } });
        let thinking = json!([{ "type": "thinking", "thinking": "hmm" }]);
        let nine = json::reply(T, "one two three four five six seven eight nine");
        let reply = |p: &str| [Event::Reply { preview: p.into() }];
        let eight = reply("one two three four five six seven eight");

        assert_eq!(events(&user(result)), failed);
        assert_eq!(events(&user(json!("Fix the build"))), [Event::Prompt]);
        assert_eq!(events(&user(text)), [Event::Prompt]);
        assert_eq!(events(&user(json!([{ "type": "image" }]))), []);
        assert_eq!(events(&json::line("user", T, meta)), []);
        assert_eq!(events(&nine), eight);
        assert_eq!(events(&json::assistant(T, json!("Done."))), reply("Done."));
        assert_eq!(events(&json::assistant(T, thinking)), []);
    }

    #[test]
    fn line_reads_background_tasks_that_start_or_end() {
        let started = json::line("user", T, json!({ "toolUseResult": { "taskId": "m1" } }));
        let ended = "<task-notification><task-id>m1</task-id><status>killed</status>";
        let queued = json::line("queue-operation", T, json!({ "content": ended }));

        assert_eq!(events(&started), [Event::BackgroundStarted("m1".into())]);
        assert_eq!(events(&queued), [Event::BackgroundFinished("m1".into())]);
    }

    #[test]
    fn line_reads_titles_and_skips_blank_ones_and_malformed_lines() {
        let title = |kind, key: &str, text| line(&json::line(kind, T, json!({ key: text })))?.title;
        let custom = Some(Title::Custom("Health".into()));

        assert_eq!(title("custom-title", "customTitle", "Health"), custom);
        let summary = Some(Title::Summary("Check".into()));
        assert_eq!(title("ai-title", "aiTitle", "Check"), summary);
        assert_eq!(title("summary", "summary", "  "), None);
        assert_eq!(line("{\"type\": \"user\""), None);
        assert_eq!(line("[1, 2]"), Some(Line::default()));
    }
}
