//! Finds recently active transcripts.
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

/// A transcript modified within the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranscriptRef {
    pub path: PathBuf,
    pub who: Who,

    /// The encoded working directory: the transcript's project folder name.
    pub project_dir: String,
    pub modified: SystemTime,
}

/// Lists the transcripts under `root` modified within `window` of `now`,
/// sorted by path. A future modified time counts as now. Finished subagents
/// are left out, and unreadable entries are skipped.
pub fn scan(root: &Path, window: Duration, now: SystemTime) -> Vec<TranscriptRef> {
    let mut found = Vec::new();
    for project in entries(root).filter(is_dir) {
        let project_dir = project.file_name().to_string_lossy().into_owned();
        for entry in entries(&project.path()) {
            let path = entry.path();
            if is_jsonl(&entry) {
                let subagent = entry.file_name().to_string_lossy().starts_with("agent-");
                found.extend(consider(path, subagent, &project_dir, window, now));
            } else if is_dir(&entry) {
                for sub in entries(&path.join("subagents")).filter(is_jsonl) {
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

    #[test]
    fn root_in_prefers_a_non_empty_config_dir() {
        let root = |config: Option<&str>| root_in(config.map(Into::into), Some("/home/dev".into()));

        let config = Some("/etc/claude");
        assert_eq!(root(config), Some("/etc/claude/projects".into()));
        assert_eq!(root(Some("")), Some("/home/dev/.claude/projects".into()));
        assert_eq!(root_in(None, None), None);
    }

    #[test]
    fn scan_finds_sessions_and_unfinished_subagents_in_the_window() {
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
        old.set_modified(now - Duration::from_hours(2)).unwrap();

        let found: Vec<(PathBuf, Who)> = scan(&root, Duration::from_hours(1), now)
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
}
