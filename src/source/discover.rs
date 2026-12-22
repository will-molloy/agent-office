//! Finds recently active transcripts, cheaply as the projects directory grows.
//!
//! Each session and each subagent writes one transcript:
//!
//! ```text
//! <root>/<project>/<session>.jsonl
//! <root>/<project>/<session>/subagents/agent-<id>.jsonl
//! <root>/<project>/<session>/subagents/agent-<id>.meta.json
//! ```
//!
//! `<project>` encodes the session's working directory. Discovery reads only
//! directory listings, file metadata and the small subagent `.meta.json` files.

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::domain::agent::Who;

/// Where sessions keep transcripts: `$CLAUDE_CONFIG_DIR/projects`, else
/// `~/.claude/projects`. `None` when there is no home directory.
pub fn default_root() -> Option<PathBuf> {
    root_in(std::env::var_os("CLAUDE_CONFIG_DIR"), std::env::home_dir())
}

fn root_in(config_dir: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    let config = config_dir
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(home?.join(".claude")))?;
    Some(config.join("projects"))
}

/// Where to look for transcripts, and how far back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub root: PathBuf,

    /// Transcripts modified within this long are tracked.
    pub window: Duration,

    /// An older transcript is tracked while its agent needs the person, up to this old.
    pub keep_attention: Duration,
}

/// How far a scan looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scan {
    /// Every folder, which catches an old transcript that starts changing again.
    Full,

    /// Skips project and `subagents` folders whose own modified time is out of
    /// scope, unless they hold a transcript the last scan found.
    Partial,
}

/// A transcript modified within the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscriptRef {
    pub path: PathBuf,
    pub who: Who,

    /// The encoded working directory: the transcript's project folder name.
    pub project_dir: String,
    pub modified: SystemTime,
}

/// Finds the transcripts in a `Scope`, remembering what the last scan found.
pub struct Discovery {
    scope: Scope,

    /// The transcripts the last scan found, sorted.
    found: Vec<PathBuf>,

    /// Transcripts past the window whose agents needed nothing, by the
    /// modified time they had then.
    settled: HashMap<PathBuf, SystemTime>,
}

impl Discovery {
    pub fn new(scope: Scope) -> Discovery {
        Discovery {
            scope,
            found: Vec::new(),
            settled: HashMap::new(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.scope.root
    }

    /// The transcripts `scan` reaches at `now`, sorted by path: those in the
    /// window, and older ones within `keep_attention` that changed since they
    /// settled. Finished subagents are left out.
    pub fn find(&mut self, now: SystemTime, scan: Scan) -> Vec<TranscriptRef> {
        let window = self.scope.window.max(self.scope.keep_attention);
        let found = {
            let folders: HashSet<&Path> = self
                .found
                .iter()
                .flat_map(|p| p.ancestors().skip(1))
                .collect();
            let recent = |dir: &Path| {
                let modified = fs::metadata(dir).and_then(|m| m.modified());
                modified.is_ok_and(|m| now.duration_since(m).unwrap_or_default() <= window)
            };
            let enter = |dir: &Path| scan == Scan::Full || folders.contains(dir) || recent(dir);
            walk(&self.scope.root, window, now, enter)
        };
        self.found = found.iter().map(|t| t.path.clone()).collect();
        self.settled
            .retain(|path, _| self.found.binary_search(path).is_ok());
        let settled = |t: &TranscriptRef| self.settled.get(&t.path) == Some(&t.modified);
        found
            .into_iter()
            .filter(|t| !self.past_window(t, now) || !settled(t))
            .collect()
    }

    /// Whether `transcript` last changed before the window.
    pub fn past_window(&self, transcript: &TranscriptRef, now: SystemTime) -> bool {
        let age = now.duration_since(transcript.modified).unwrap_or_default();
        age > self.scope.window
    }

    /// Stops finding `transcript` until it changes.
    pub fn settle(&mut self, transcript: &TranscriptRef) {
        let path = transcript.path.clone();
        self.settled.insert(path, transcript.modified);
    }
}

/// Lists the transcripts under `root` modified within `window` of `now`,
/// sorted by path. A future modified time counts as now, and unreadable
/// entries are skipped. It looks only in the project and `subagents` folders
/// that `enter` accepts.
fn walk(
    root: &Path,
    window: Duration,
    now: SystemTime,
    enter: impl Fn(&Path) -> bool,
) -> Vec<TranscriptRef> {
    let mut found = Vec::new();
    for project in entries(root).filter(is_dir) {
        let project_path = project.path();
        if !enter(&project_path) {
            continue;
        }
        let project_dir = project.file_name().to_string_lossy().into_owned();
        for entry in entries(&project_path) {
            let path = entry.path();
            if is_jsonl(&entry) {
                let subagent = entry.file_name().to_string_lossy().starts_with("agent-");
                found.extend(consider(path, subagent, &project_dir, window, now));
            } else if is_dir(&entry) {
                let subagents = path.join("subagents");
                if !enter(&subagents) {
                    continue;
                }
                for sub in entries(&subagents).filter(is_jsonl) {
                    found.extend(consider(sub.path(), true, &project_dir, window, now));
                }
            }
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// The transcript at `path` when it is in the window. A subagent's metadata
/// is read only then.
fn consider(
    path: PathBuf,
    subagent: bool,
    project_dir: &str,
    window: Duration,
    now: SystemTime,
) -> Option<TranscriptRef> {
    let modified = fs::metadata(&path).and_then(|m| m.modified()).ok()?;
    if now.duration_since(modified).unwrap_or_default() > window {
        return None;
    }
    let who = if subagent {
        subagent_who(&path)?
    } else {
        Who::session()
    };
    Some(TranscriptRef {
        path,
        who,
        project_dir: project_dir.to_owned(),
        modified,
    })
}

/// A subagent as its metadata describes it, or `None` once it has finished.
/// Missing or malformed metadata describes nothing.
fn subagent_who(path: &Path) -> Option<Who> {
    let meta = fs::read_to_string(path.with_extension("meta.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_default();
    let string = |key: &str| meta.get(key).and_then(Value::as_str).map(str::to_owned);
    let finished = meta.get("finished") == Some(&Value::Bool(true));
    (!finished).then(|| Who::Subagent {
        agent_type: string("agentType"),
        description: string("description"),
    })
}

fn entries(dir: &Path) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(dir).into_iter().flatten().flatten()
}

fn is_dir(entry: &fs::DirEntry) -> bool {
    entry.file_type().is_ok_and(|t| t.is_dir())
}

fn is_jsonl(entry: &fs::DirEntry) -> bool {
    entry.path().extension().is_some_and(|e| e == "jsonl")
        && entry.file_type().is_ok_and(|t| t.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::temp_dir;

    const HOUR: Duration = Duration::from_hours(1);

    /// Writes an empty transcript at `path` last modified at `modified`.
    fn touch(path: &Path, modified: SystemTime) {
        let file = fs::File::create(path).unwrap();
        file.set_modified(modified).unwrap();
    }

    fn names(found: Vec<TranscriptRef>) -> Vec<String> {
        let names = found.iter().map(|t| t.path.file_name().unwrap().to_owned());
        names.map(|n| n.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn root_in_prefers_a_non_empty_config_dir() {
        let root = |config: Option<&str>| root_in(config.map(Into::into), Some("/home/dev".into()));

        let config = Some("/etc/claude");
        assert_eq!(root(config), Some("/etc/claude/projects".into()));
        assert_eq!(root(Some("")), Some("/home/dev/.claude/projects".into()));
        assert_eq!(root_in(None, None), None);
    }

    #[test]
    fn walk_finds_sessions_and_unfinished_subagents_in_the_window() {
        let root = temp_dir("discover");
        let project = root.join("-home-dev-api");
        let subagents = project.join("s1/subagents");
        fs::create_dir_all(&subagents).unwrap();
        fs::create_dir_all(project.join("s1/deeper")).unwrap();
        let files = [
            "s1.jsonl",
            "agent-x.jsonl",
            "old.jsonl",
            "notes.txt",
            "s1/deeper/d.jsonl",
            "s1/subagents/agent-a1.jsonl",
            "s1/subagents/agent-a2.jsonl",
        ];
        for file in files {
            fs::write(project.join(file), "").unwrap();
        }
        let meta = |name: &str, json: &str| fs::write(subagents.join(name), json).unwrap();
        meta(
            "agent-a1.meta.json",
            r#"{"agentType":"Explore","description":"Map"}"#,
        );
        meta("agent-a2.meta.json", r#"{"finished":true}"#);
        let now = SystemTime::now();
        let old = project.join("old.jsonl");
        let old = fs::File::options().write(true).open(old).unwrap();
        old.set_modified(now - 2 * HOUR).unwrap();

        let found: Vec<(PathBuf, Who)> = walk(&root, HOUR, now, |_| true)
            .into_iter()
            .inspect(|t| assert_eq!(t.project_dir, "-home-dev-api"))
            .map(|t| (t.path.strip_prefix(&project).unwrap().to_owned(), t.who))
            .collect();

        let subagent = |agent_type: Option<&str>, description: Option<&str>| Who::Subagent {
            agent_type: agent_type.map(Into::into),
            description: description.map(Into::into),
        };
        let a1 = PathBuf::from("s1/subagents/agent-a1.jsonl");
        let explore = subagent(Some("Explore"), Some("Map"));
        let x = ("agent-x.jsonl".into(), subagent(None, None));
        let s1 = ("s1.jsonl".into(), Who::session());
        assert_eq!(found, [x, (a1, explore), s1]);
    }

    /// Finds three hours ahead of the clock, so every folder looks out of scope.
    #[test]
    fn find_skips_old_folders_until_a_full_scan_and_settled_transcripts_until_they_change() {
        let root = temp_dir("find");
        let (recent, old) = (root.join("-recent"), root.join("-old"));
        fs::create_dir_all(&recent).unwrap();
        fs::create_dir_all(&old).unwrap();
        let now = SystemTime::now() + 3 * HOUR;
        let (r1, o1, o2) = (
            recent.join("r1.jsonl"),
            old.join("o1.jsonl"),
            old.join("o2.jsonl"),
        );
        touch(&r1, now);
        touch(&o1, now - 3 * HOUR);
        let scope = Scope {
            root: root.clone(),
            window: HOUR,
            keep_attention: 2 * HOUR,
        };
        let mut discovery = Discovery::new(scope);

        assert_eq!(names(discovery.find(now, Scan::Full)), ["r1.jsonl"]);
        touch(&o1, now - Duration::from_mins(90));
        touch(&o2, now);
        assert_eq!(names(discovery.find(now, Scan::Partial)), ["r1.jsonl"]);
        let found = discovery.find(now, Scan::Full);
        assert_eq!(names(found.clone()), ["o1.jsonl", "o2.jsonl", "r1.jsonl"]);
        let past = found.iter().map(|t| discovery.past_window(t, now));
        assert_eq!(past.collect::<Vec<_>>(), [true, false, false]);

        discovery.settle(&found[0]);
        let found = discovery.find(now, Scan::Full);
        assert_eq!(names(found), ["o2.jsonl", "r1.jsonl"]);
        touch(&o1, now - Duration::from_mins(80));
        assert_eq!(
            names(discovery.find(now, Scan::Full)),
            ["o1.jsonl", "o2.jsonl", "r1.jsonl"]
        );
    }
}
