//! Keeps every agent up to date from its transcript, off the UI thread.
//!
//! A `Watch` tracks each transcript modified within the window: it tails the
//! file and folds new lines into the agent. `spawn` runs it on a thread of its
//! own that reads every transcript every `--refresh` and looks for new ones
//! every `SCAN_EVERY`, so the UI never waits on the disk.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use crate::aidlc;
use crate::domain::agent::Agent;
use crate::domain::agent_state::AgentState;
use crate::source::discover::{self, TranscriptRef};
use crate::source::parse;
use crate::source::tail::{self, BACKLOG_BYTES, Tail};

/// How often the watch thread looks for new transcripts.
pub const SCAN_EVERY: Duration = Duration::from_secs(3);

/// One transcript and the state folded from it.
struct Tracked {
    tail: Tail,
    state: AgentState,
}

impl Tracked {
    /// Starts at the transcript's last `BACKLOG_BYTES`. Its start time comes
    /// from its first lines, which may come before them.
    fn new(transcript: TranscriptRef) -> Tracked {
        let TranscriptRef {
            path,
            who,
            project_dir,
            ..
        } = transcript;
        let started = tail::head(&path)
            .iter()
            .filter_map(|l| parse::line(l))
            .find_map(|l| l.at);
        Tracked {
            tail: Tail::new(&path, BACKLOG_BYTES),
            state: AgentState::new(path, project_dir, who, started),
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

/// Every agent whose transcript changed within the window.
pub struct Watch {
    root: PathBuf,
    window: Duration,
    tracked: BTreeMap<PathBuf, Tracked>,
}

impl Watch {
    pub fn new(root: PathBuf, window: Duration) -> Watch {
        Watch {
            root,
            window,
            tracked: BTreeMap::new(),
        }
    }

    /// Tracks exactly the transcripts in the window at `now`, reads every new
    /// line and rereads each session's workflow state. Returns whether
    /// anything changed.
    pub fn rescan(&mut self, now: SystemTime) -> bool {
        let found = discover::scan(&self.root, self.window, now);
        let before = self.tracked.len();
        self.tracked
            .retain(|path, _| found.binary_search_by(|t| t.path.cmp(path)).is_ok());
        let mut changed = self.tracked.len() != before;
        for transcript in found {
            if !self.tracked.contains_key(&transcript.path) {
                let path = transcript.path.clone();
                self.tracked.insert(path, Tracked::new(transcript));
                changed = true;
            }
        }
        changed |= self.poll();
        changed | self.refresh_workflows()
    }

    /// Reads every tracked transcript's new lines. Returns whether any were read.
    pub fn poll(&mut self) -> bool {
        self.tracked
            .iter_mut()
            .fold(false, |read, (path, tracked)| tracked.read_new(path) | read)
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

/// Asks the watch thread to rescan now.
pub struct Rescan(Sender<()>);

impl Rescan {
    pub fn request(&self) {
        let _ = self.0.send(());
    }
}

/// Runs `watch` on its own thread. It reads every transcript every `refresh`
/// and rescans every `SCAN_EVERY` or when asked, then hands the agents to
/// `publish` whenever they changed or a rescan was asked for. It stops once
/// `publish` returns `false` or the returned `Rescan` is dropped.
pub fn spawn(
    mut watch: Watch,
    refresh: Duration,
    publish: impl Fn(Arc<[Agent]>) -> bool + Send + 'static,
) -> Rescan {
    let (requests, requested) = mpsc::channel();
    thread::spawn(move || {
        let mut asked = true;
        let mut last_scan = Instant::now();
        loop {
            let changed = if asked || last_scan.elapsed() >= SCAN_EVERY {
                last_scan = Instant::now();
                watch.rescan(SystemTime::now())
            } else {
                watch.poll()
            };
            if (changed || asked) && !publish(watch.agents()) {
                return;
            }
            let until_scan = SCAN_EVERY.saturating_sub(last_scan.elapsed());
            asked = match requested.recv_timeout(refresh.min(until_scan)) {
                Ok(()) => true,
                Err(RecvTimeoutError::Timeout) => false,
                Err(RecvTimeoutError::Disconnected) => return,
            };
        }
    });
    Rescan(requests)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use serde_json::json;

    use super::*;
    use crate::domain::room::Department;
    use crate::test_utils::{at, json, temp_dir};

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
        let mut watch = Watch::new(project.parent().unwrap().into(), Duration::from_hours(1));

        assert!(watch.rescan(SystemTime::now()));
        let agents = watch.agents();
        assert_eq!(agents.len(), 1);
        assert_eq!(agents[0].started, Some(at("09:00:00")));
        assert_eq!(agents[0].room, Some(Department::Test));
        assert_eq!(agents[0].stage.as_deref(), Some("build"));
        assert_eq!(agents[0].recent[0].label(), "Edit main.rs");

        assert!(!watch.poll());
        let mut file = fs::File::options().append(true).open(&path).unwrap();
        writeln!(file, "{}", json::tool_result("10:00:01", "e1")).unwrap();
        assert!(watch.poll());
        assert_eq!(watch.agents()[0].last_at, Some(at("10:00:01")));

        fs::remove_file(&path).unwrap();
        assert!(watch.rescan(SystemTime::now()));
        assert!(watch.agents().is_empty());
    }
}
