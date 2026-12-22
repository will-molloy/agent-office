//! Parses transcript lines.
//!
//! A transcript is JSON Lines, and each line has a `type`. The parser reads
//! `assistant` and `user` lines, saved titles, linked pull requests, the `cwd`
//! and `gitBranch` of any line, and the ids of background tasks that start or
//! end. Unknown line types, unknown fields and malformed lines give no events,
//! so a new transcript format degrades to "no activity" instead of an error.

use chrono::DateTime;
use serde_json::Value;

use crate::domain::metadata::pr::PullRequest;
use crate::domain::metadata::tokens::Usage;
use crate::domain::transcript::{Ask, Event, Line, Note, Tool, ToolCall, ToolInput, ToolResult};
use crate::source::background;
use crate::text;

/// Longest question or reply preview kept, in characters.
const PREVIEW_CHARS: usize = 60;

/// Words kept from the start of an assistant reply.
const PREVIEW_WORDS: usize = 8;

/// Parses one transcript line. Returns `None` for malformed JSON.
pub fn line(text: &str) -> Option<Line> {
    let mut raw: Value = serde_json::from_str(text.trim()).ok()?;
    let content = raw.pointer_mut("/message/content").map(Value::take);
    let kind = raw["type"].as_str().unwrap_or_default();
    let mut events = match (kind, content) {
        ("assistant", Some(content)) => assistant_events(&content),
        ("user", Some(content)) if raw["isMeta"] != true => user_events(content),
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
    let title = |key| owned(&raw, key).filter(|t| !t.trim().is_empty());
    let note = match kind {
        "custom-title" => title("customTitle").map(Note::CustomTitle),
        "ai-title" => title("aiTitle").map(Note::Summary),
        "summary" => title("summary").map(Note::Summary),
        "pr-link" => pr_link(&raw).map(Note::PrLink),
        _ => None,
    };
    let (time, message) = (
        raw["timestamp"].as_str().unwrap_or_default(),
        &raw["message"],
    );
    let assistant = kind == "assistant";
    Some(Line {
        at: DateTime::parse_from_rfc3339(time).ok().map(|t| t.to_utc()),
        cwd: owned(&raw, "cwd"),
        branch: owned(&raw, "gitBranch").filter(|b| !b.is_empty()),
        model: owned(message, "model").filter(|_| assistant),
        usage: usage(message).filter(|_| assistant),
        note,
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
fn user_events(content: Value) -> Vec<Event> {
    let blocks = match content {
        Value::Array(blocks) => blocks,
        Value::String(_) => return vec![Event::Prompt],
        _ => return Vec::new(),
    };
    let prompt = blocks_of(&blocks, "text").next().is_some();
    let result = |mut b: Value| {
        let (id, is_error) = (owned(&b, "tool_use_id"), b["is_error"] == true);
        let output = strings(b["content"].take());
        Event::ToolResult(ToolResult {
            id,
            is_error,
            output,
        })
    };
    let results = blocks.into_iter().filter(|b| b["type"] == "tool_result");
    let results: Vec<Event> = results.map(result).collect();
    if results.is_empty() && prompt {
        return vec![Event::Prompt];
    }
    results
}

/// Every string in `value`, in order, with object values in key order.
fn strings(value: Value) -> Vec<String> {
    match value {
        Value::String(text) => vec![text],
        Value::Array(items) => items.into_iter().flat_map(strings).collect(),
        Value::Object(map) => map.into_values().flat_map(strings).collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) => Vec::new(),
    }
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

/// The pull request a `pr-link` line names.
fn pr_link(raw: &Value) -> Option<PullRequest> {
    let url = raw["prUrl"].as_str()?.to_owned();
    let number = raw["prNumber"].as_u64()?;
    Some(PullRequest { number, url })
}

/// The usage in an assistant line's `message`. A response that reports no
/// tokens, such as a synthetic error message, has none.
fn usage(message: &Value) -> Option<Usage> {
    let count = |key: &str| message["usage"][key].as_u64().unwrap_or(0);
    let context = [
        "input_tokens",
        "cache_creation_input_tokens",
        "cache_read_input_tokens",
    ]
    .into_iter()
    .fold(0, |sum: u64, key| sum.saturating_add(count(key)));
    let output = count("output_tokens");
    let message_id = message["id"].as_str()?.to_owned();
    (context > 0 || output > 0).then_some(Usage {
        message_id,
        context,
        output,
    })
}

/// The usage of a transcript line, read without its other fields.
pub fn usage_line(text: &str) -> Option<Usage> {
    let raw: Value = serde_json::from_str(text.trim()).ok()?;
    usage(&raw["message"]).filter(|_| raw["type"] == "assistant")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::domain::metadata::pr::PullRequest;
    use crate::domain::metadata::tokens::Usage;
    use crate::test_utils::{ask, at, call, json};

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
        let usage = json!({ "input_tokens": 5, "output_tokens": 2 });
        let message =
            json!({ "id": "m1", "model": "claude-opus-5-5", "content": content, "usage": usage });
        let text = json!({ "cwd": "/api", "gitBranch": "", "message": message });
        let fields = [("id", "b1"), ("command", "make"), ("file_path", "/api")];
        let (message_id, context, output) = ("m1".into(), 5, 2);

        assert_eq!(
            line(&json::line("assistant", T, text)),
            Some(Line {
                at: Some(at(T)),
                cwd: Some("/api".into()),
                branch: None,
                model: Some("claude-opus-5-5".into()),
                usage: Some(Usage {
                    message_id,
                    context,
                    output
                }),
                note: None,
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
        let output = json!([{ "type": "text", "text": "gh" }, "done", 7]);
        let result = json!([{ "type": "tool_result", "tool_use_id": "b1", "is_error": true, "content": output }]);
        let failed = [Event::ToolResult(ToolResult {
            id: Some("b1".into()),
            is_error: true,
            output: ["gh", "text", "done"].map(Into::into).into(),
        })];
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
    fn line_reads_titles_and_pull_request_links_and_skips_blank_titles_and_malformed_lines() {
        let note = |kind, fields| line(&json::line(kind, T, fields))?.note;
        let (number, url) = (7, "https://github.com/acme/app/pull/7".to_owned());
        let link = json!({ "prNumber": 7, "prUrl": url });

        assert_eq!(
            note("custom-title", json!({ "customTitle": "Health" })),
            Some(Note::CustomTitle("Health".into()))
        );
        assert_eq!(
            note("ai-title", json!({ "aiTitle": "Check" })),
            Some(Note::Summary("Check".into()))
        );
        assert_eq!(note("summary", json!({ "summary": "  " })), None);
        assert_eq!(
            note("pr-link", link),
            Some(Note::PrLink(PullRequest { number, url }))
        );
        assert_eq!(note("pr-link", json!({ "prNumber": 7 })), None);
        assert_eq!(line("{\"type\": \"user\""), None);
        assert_eq!(line("[1, 2]"), Some(Line::default()));
    }

    #[test]
    fn usage_line_adds_up_the_context_and_skips_empty_usage() {
        let assistant = |id: &str, usage: &Value| {
            let message = json!({ "id": id, "usage": usage });
            json!({ "type": "assistant", "message": message }).to_string()
        };
        let usage = json!({
            "input_tokens": 3,
            "cache_creation_input_tokens": 10,
            "cache_read_input_tokens": 200,
            "output_tokens": 40
        });
        let user = json!({ "type": "user", "message": { "id": "m1", "usage": usage } });

        assert_eq!(
            usage_line(&assistant("m1", &usage)),
            Some(Usage {
                message_id: "m1".into(),
                context: 213,
                output: 40
            })
        );
        assert_eq!(
            usage_line(&assistant("m2", &json!({ "output_tokens": 0 }))),
            None
        );
        assert_eq!(usage_line(&user.to_string()), None);
    }
}
