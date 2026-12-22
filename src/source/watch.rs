//! Keeps every agent up to date from its transcript.
//!
//! A `Watch` tracks each transcript modified within the window: it tails the
//! file and folds new lines into the agent. It also tracks an older one while
//! its agent has a sticky attention, such as a question, for up to `keep_attention`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use crate::aidlc;
use crate::domain::agent::Agent;
use crate::domain::agent_state::AgentState;
use crate::domain::attention::Attention;
use crate::domain::presence::Thresholds;
use crate::source::discover::{Discovery, Scan, Scope, TranscriptRef};
use crate::source::parse;
use crate::source::tail::{self, BACKLOG_BYTES, Tail};

/// One transcript and the state folded from it.
struct Tracked {
    tail: Tail,
    state: AgentState,
}

impl Tracked {
    /// Starts at the transcript's last `BACKLOG_BYTES`. Its start time comes
    /// from its first lines, which may come before them.
    fn new(transcript: &TranscriptRef) -> Tracked {
        let path = &transcript.path;
        let started = tail::head(path)
            .iter()
            .filter_map(|l| parse::line(l))
            .find_map(|l| l.at);
        let (dir, who) = (transcript.project_dir.clone(), transcript.who.clone());
        Tracked {
            tail: Tail::new(path, BACKLOG_BYTES),
            state: AgentState::new(path.clone(), dir, who, started),
        }
    }

    /// Folds in the transcript's new lines. Returns whether any were read.
    /// A file that can't be read has none.
    fn read_new(&mut self, path: &Path) -> bool {
        let lines = self.tail.read_new(path).unwrap_or_default();
        for line in lines.iter().filter_map(|l| parse::line(l)) {
            self.state.apply(line);
        }
        !lines.is_empty()
    }
}

/// Every agent whose transcript is in the scope.
pub struct Watch {
    discovery: Discovery,

    /// Decide which attention reasons keep an old transcript tracked.
    thresholds: Thresholds,
    tracked: BTreeMap<PathBuf, Tracked>,
}

impl Watch {
    pub fn new(scope: Scope, thresholds: Thresholds) -> Watch {
        Watch {
            discovery: Discovery::new(scope),
            thresholds,
            tracked: BTreeMap::new(),
        }
    }

    pub fn root(&self) -> &Path {
        self.discovery.root()
    }

    /// Tracks exactly the transcripts `scan` finds at `now`, reads every new
    /// line and rereads each session's workflow state. Then it settles each
    /// transcript past the window whose agent has no sticky attention at `now`.
    /// Returns whether anything changed.
    pub fn rescan(&mut self, now: SystemTime, scan: Scan) -> bool {
        let wanted = self.discovery.find(now, scan);
        let before = self.tracked.len();
        self.tracked
            .retain(|path, _| wanted.binary_search_by(|t| t.path.cmp(path)).is_ok());
        let mut changed = self.tracked.len() != before;
        for transcript in &wanted {
            if !self.tracked.contains_key(&transcript.path) {
                let tracked = Tracked::new(transcript);
                self.tracked.insert(transcript.path.clone(), tracked);
                changed = true;
            }
        }
        changed |= self.poll();
        changed |= self.refresh_workflows();
        for transcript in &wanted {
            if !self.discovery.past_window(transcript, now) {
                continue;
            }
            let agent = Agent::from(&self.tracked[&transcript.path].state);
            let attention = Attention::of(&agent, now.into(), &self.thresholds);
            if !attention.is_some_and(|n| n.reason.sticky()) {
                self.tracked.remove(&transcript.path);
                self.discovery.settle(transcript);
                changed = true;
            }
        }
        changed
    }

    /// Reads every tracked transcript's new lines. Returns whether any were read.
    fn poll(&mut self) -> bool {
        self.tracked
            .iter_mut()
            .fold(false, |read, (path, tracked)| tracked.read_new(path) | read)
    }

    /// Reads new lines from the tracked transcripts among `paths`, then
    /// rereads workflow states if any were read. Returns whether any were.
    pub fn poll_paths(&mut self, paths: &HashSet<PathBuf>) -> bool {
        let mut read = false;
        for path in paths {
            if let Some(tracked) = self.tracked.get_mut(path) {
                read |= tracked.read_new(path);
            }
        }
        if read {
            self.refresh_workflows();
        }
        read
    }

    /// Whether a change to `paths` needs a rescan to be seen: a transcript
    /// that is not tracked, or a folder.
    pub fn needs_rescan(&self, paths: &HashSet<PathBuf>) -> bool {
        paths.iter().any(|path| {
            let transcript = path.extension().is_some_and(|e| e == "jsonl");
            (transcript && !self.tracked.contains_key(path)) || path.is_dir()
        })
    }

    /// Every agent, ordered by transcript path.
    pub fn agents(&self) -> Arc<[Agent]> {
        self.tracked
            .values()
            .map(|t| Agent::from(&t.state))
            .collect()
    }

    /// Reads each working directory's workflow state once. Returns whether
    /// any agent's changed.
    fn refresh_workflows(&mut self) -> bool {
        let mut read = HashMap::new();
        let mut changed = false;
        for tracked in self.tracked.values_mut() {
            let Some(dir) = tracked.state.workflow_dir().map(str::to_owned) else {
                continue;
            };
            let workflow = read
                .entry(dir)
                .or_insert_with_key(|dir| aidlc::read(Path::new(dir)));
            changed |= tracked.state.set_workflow(workflow.clone());
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::domain::room::Department;
    use crate::test_utils::{at, json, temp_dir};

    const HOUR: Duration = Duration::from_hours(1);

    fn watch(root: &Path) -> Watch {
        let (root, window, keep_attention) = (root.to_owned(), HOUR, 7 * 24 * HOUR);
        let scope = Scope {
            root,
            window,
            keep_attention,
        };
        Watch::new(scope, Thresholds::default())
    }

    #[test]
    fn rescan_tracks_transcripts_in_the_window_and_poll_reads_new_lines() {
        let cwd = temp_dir("watch-cwd");
        let state = "Active Agent: quality\nCurrent Stage: build";
        fs::write(cwd.join("aidlc-state.md"), state).unwrap();
        let project = temp_dir("watch").join("-home-dev-api");
        fs::create_dir_all(&project).unwrap();
        let first = json::line("progress", "09:00:00", json!({}));
        let data = "x".repeat(1024);
        let filler = json::line("progress", "09:30:00", json!({ "cwd": cwd, "data": data }));
        let input = json!({ "file_path": "src/main.rs" });
        let edit = json::tool_use("10:00:00", "e1", "Edit", input);
        let path = project.join("s1.jsonl");
        let lines = [vec![first], vec![filler; 1100], vec![edit]].concat();
        fs::write(&path, lines.join("\n") + "\n").unwrap();
        let mut watch = watch(project.parent().unwrap());

        assert!(watch.rescan(SystemTime::now(), Scan::Full));
        let agents = watch.agents();
        assert_eq!(agents.len(), 1);
        assert_eq!(agents[0].started, Some(at("09:00:00")));
        assert_eq!(agents[0].room, Some(Department::Test));
        assert_eq!(agents[0].stage.as_deref(), Some("build"));
        assert_eq!(agents[0].recent[0].label(), "Edit main.rs");

        assert!(!watch.poll());
        let mut file = fs::File::options().append(true).open(&path).unwrap();
        writeln!(file, "{}", json::tool_result("10:00:01", "e1")).unwrap();
        let other = project.join("s2.jsonl");
        assert!(watch.needs_rescan(&HashSet::from([other, project.clone()])));
        assert!(!watch.needs_rescan(&HashSet::from([path.clone()])));
        assert!(watch.poll_paths(&HashSet::from([path.clone()])));
        assert_eq!(watch.agents()[0].last_at, Some(at("10:00:01")));

        fs::remove_file(&path).unwrap();
        assert!(watch.rescan(SystemTime::now(), Scan::Full));
        assert!(watch.agents().is_empty());
    }

    /// Times the watch on 100 sessions from the last day and 5,000 from 2 to
    /// 30 days ago, 10 to a project folder, a month ahead of the clock so the
    /// folders look old. Run with
    /// `cargo test --release scan_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn scan_bench() {
        use std::time::Instant;

        const DAY: Duration = Duration::from_hours(24);
        let (root, now) = (temp_dir("bench"), SystemTime::now() + 30 * DAY);
        let lines = json::reply("10:00:00", "Done") + "\n";
        let ages = (0..100u32).map(|i| DAY * i / 100);
        let ages = ages.chain((0..5000u32).map(|i| 2 * DAY + 28 * DAY * i / 5000));
        let mut recent = Vec::new();
        for (i, age) in ages.enumerate() {
            let project = root.join(format!("-work-{}", i / 10));
            fs::create_dir_all(&project).unwrap();
            let path = project.join(format!("s{i}.jsonl"));
            let mut file = fs::File::create(&path).unwrap();
            file.write_all(lines.as_bytes()).unwrap();
            file.set_modified(now - age).unwrap();
            recent.extend((i < 100).then_some(path));
        }
        let (window, keep_attention) = (DAY, 7 * DAY);
        let scope = Scope {
            root,
            window,
            keep_attention,
        };
        let mut watch = Watch::new(scope, Thresholds::default());
        let time = |f: &mut dyn FnMut()| {
            let started = Instant::now();
            f();
            started.elapsed()
        };

        let first = time(&mut || assert!(watch.rescan(now, Scan::Full)));
        let tracked = watch.agents().len();
        let polls = time(&mut || {
            for path in &recent {
                let mut file = fs::OpenOptions::new().append(true).open(path).unwrap();
                file.write_all(lines.as_bytes()).unwrap();
                watch.poll();
            }
        });
        let rescans = time(&mut || (0..10).for_each(|_| _ = watch.rescan(now, Scan::Partial)));
        let full = time(&mut || _ = watch.rescan(now, Scan::Full));
        println!(
            "{tracked} tracked: first scan {first:?}, poll {:?}, rescan {:?}, full rescan {full:?}",
            polls / 100,
            rescans / 10
        );
    }

    #[test]
    fn rescan_keeps_older_agents_only_while_they_have_a_sticky_attention() {
        let root = temp_dir("keep-attention");
        let now = SystemTime::now();
        let tool = |name| json::tool_use("10:00:00", "t1", name, json!({}));
        let transcripts = [
            ("asking", tool("AskUserQuestion"), 2 * HOUR),
            ("replied", json::reply("10:00:00", "Done"), 2 * HOUR),
            ("waiting", tool("Agent"), 2 * HOUR),
            ("ancient", tool("AskUserQuestion"), 240 * HOUR),
        ];
        for (name, line, age) in transcripts {
            let dir = root.join(format!("-work-{name}"));
            fs::create_dir_all(&dir).unwrap();
            let file = fs::File::create(dir.join("s.jsonl")).unwrap();
            writeln!(&file, "{line}").unwrap();
            file.set_modified(now - age).unwrap();
        }
        let mut watch = watch(&root);

        watch.rescan(now, Scan::Full);
        let projects: Vec<String> = watch.agents().iter().map(|a| a.project.clone()).collect();
        assert_eq!(projects, ["asking"]);
        watch.rescan(now, Scan::Full);
        assert_eq!(watch.agents().len(), 1);
    }
}
