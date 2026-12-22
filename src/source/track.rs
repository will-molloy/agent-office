//! Tracks one transcript: tails it, and reads the part before the tail once.
//!
//! Only the last `BACKLOG_BYTES` of a transcript are read in full, so a pull
//! request created, a rename made or a response sent earlier would be missed.
//! The part before is read once, when tracking starts, and a substring check
//! skips every line that can't name a pull request, title the session or
//! report token usage before any JSON is parsed. Its other lines are lost,
//! such as a merge whose output has no URL, or most checks runs.

use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use crate::domain::agent::Who;
use crate::domain::agent_state::AgentState;
use crate::domain::transcript::Line;
use crate::source::discover::TranscriptRef;
use crate::source::parse;
use crate::source::tail::{self, BACKLOG_BYTES, Tail};

/// Every line that can name or change a pull request, or title the session,
/// contains one of these.
const NEEDLES: [&str; 8] = [
    "gh pr ",
    "glab mr ",
    "\"pr-link\"",
    "/pull/",
    "/merge_requests/",
    "\"custom-title\"",
    "\"ai-title\"",
    "\"summary\"",
];

/// Every line that reports a response's token usage contains this.
const USAGE_NEEDLE: &str = "\"output_tokens\"";

/// One transcript and the state folded from it.
pub struct Tracked {
    tail: Tail,
    pub state: AgentState,
}

impl Tracked {
    /// Starts at the transcript's last `BACKLOG_BYTES`, after taking the pull
    /// requests, titles and usage found before them. Its start time comes
    /// from its first lines.
    pub fn new(transcript: &TranscriptRef) -> Tracked {
        let path = &transcript.path;
        let started = tail::head(path)
            .iter()
            .filter_map(|l| parse::line(l))
            .find_map(|l| l.at);
        let (dir, who) = (transcript.project_dir.clone(), transcript.who.clone());
        let mut state = AgentState::new(path.clone(), dir, who, started);
        let len = std::fs::metadata(path).map_or(0, |m| m.len());
        let before_tail = len.saturating_sub(BACKLOG_BYTES);
        if before_tail > 0 {
            state.adopt(earlier(path, before_tail));
        }
        Tracked {
            tail: Tail::new(path, BACKLOG_BYTES),
            state,
        }
    }

    /// Folds in the transcript's new lines. Returns whether any were read.
    /// A file that can't be read has none.
    pub fn read_new(&mut self, path: &Path) -> bool {
        let lines = self.tail.read_new(path).unwrap_or_default();
        for line in lines.iter().filter_map(|l| parse::line(l)) {
            self.state.apply(line);
        }
        !lines.is_empty()
    }
}

/// A session folded from the lines before byte `end` that can name a pull
/// request, title the session or report usage. A line that only reports
/// usage gives only its usage. The line `end` cuts is lost.
fn earlier(path: &Path, end: u64) -> AgentState {
    let mut state = AgentState::new(path.into(), String::new(), Who::session(), None);
    let Ok(file) = File::open(path) else {
        return state;
    };
    let mut reader = BufReader::with_capacity(1 << 16, file.take(end));
    let mut bytes = Vec::new();
    while reader
        .read_until(b'\n', &mut bytes)
        .is_ok_and(|read| read > 0)
    {
        if let Ok(text) = std::str::from_utf8(&bytes).map(str::trim_end) {
            let line = if NEEDLES.iter().any(|n| text.contains(n)) {
                parse::line(text)
            } else if text.contains(USAGE_NEEDLE) {
                let usage = parse::usage_line(text);
                usage.map(|usage| Line {
                    usage: Some(usage),
                    ..Line::default()
                })
            } else {
                None
            };
            line.into_iter().for_each(|line| state.apply(line));
        }
        bytes.clear();
    }
    state
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::domain::agent::Agent;
    use crate::domain::metadata::tokens::Totals;
    use crate::test_utils::{json, temp_dir};

    #[test]
    fn earlier_finds_pull_requests_titles_and_usage_before_the_end() {
        let usage = json!({ "input_tokens": 50, "output_tokens": 7 });
        let message = json!({ "id": "m1", "usage": usage, "content": "Hi" });
        let link = json!({ "prNumber": 7, "prUrl": "https://github.com/acme/app/pull/7" });
        let lines = [
            json::line(
                "custom-title",
                "09:00:00",
                json!({ "customTitle": "Health" }),
            ),
            json::line("assistant", "09:00:01", json!({ "message": message })),
            json::tool_use("09:00:02", "e1", "Edit", json!({ "file_path": "a.rs" })),
            json::line("pr-link", "09:00:03", link),
            json::line("custom-title", "09:00:04", json!({ "customTitle": "Cut" })),
        ];
        let text = lines.join("\n");
        let path = temp_dir("earlier").join("s.jsonl");
        std::fs::write(&path, &text).unwrap();
        let end = text.rfind('\n').unwrap() as u64 + 10;
        let mut state = AgentState::new(path.clone(), "-api".into(), Who::session(), None);
        state.adopt(earlier(&path, end));
        let agent = Agent::from(&state);

        assert_eq!(agent.label, "Health");
        assert_eq!(agent.pull_request.map(|p| p.label()), Some("GH #7".into()));
        assert_eq!(
            agent.ready.map(|r| r.detail()),
            Some("GH #7 ready for review".into())
        );
        assert_eq!(
            agent.tokens,
            Some(Totals {
                context: 50,
                output: 7
            })
        );
        assert_eq!((agent.recent.len(), agent.last_at), (0, None));
    }
}
