//! Runs the watch on a thread of its own, so the UI never waits on the disk.
//!
//! The thread listens for file system events under the transcript root and
//! reads only the transcripts that changed. When events are unavailable, it polls.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::domain::agent::Agent;
use crate::source::discover::Scan;
use crate::source::watch::Watch;

/// The shortest gap between rescans. While polling, partial rescans run at
/// this rate, and read every transcript.
pub const RESCAN_RATE_LIMIT: Duration = Duration::from_secs(3);

/// How often a full rescan runs, which also catches missed file events.
pub const FULL_SCAN_EVERY: Duration = Duration::from_secs(30);

/// How long to gather a burst of file events before reading.
pub const DEBOUNCE: Duration = Duration::from_millis(100);

/// What the watch thread hears about.
enum Message {
    /// The person asked for a rescan.
    Rescan,

    /// These files or folders changed.
    Changed(Vec<PathBuf>),

    /// Events may have been dropped, so only a rescan is sure to see everything.
    Missed,

    /// The watcher stopped working, so the thread polls from now on.
    Failed,
}

/// Asks the watch thread to rescan now.
pub struct Rescan(Sender<Message>);

impl Rescan {
    pub fn request(&self) {
        let _ = self.0.send(Message::Rescan);
    }
}

/// What to do after waiting.
#[derive(Default)]
struct Work {
    rescan: bool,
    changed: HashSet<PathBuf>,
}

/// Runs `watch` on its own thread, which hands the agents to `publish`
/// whenever they change or a rescan was asked for, and stops once `publish`
/// returns `false`.
///
/// With file events it reads the transcripts that changed once each burst
/// settles for `DEBOUNCE`. A partial rescan runs when an untracked transcript
/// or a new folder appears, at most once per `RESCAN_RATE_LIMIT`. Without
/// events, or once the watcher fails, it polls with a partial rescan every
/// `RESCAN_RATE_LIMIT`. Either way a full rescan runs every
/// `FULL_SCAN_EVERY`, and a requested one runs at once.
pub fn spawn(mut watch: Watch, publish: impl Fn(Arc<[Agent]>) -> bool + Send + 'static) -> Rescan {
    let (send, messages) = mpsc::channel();
    let mut watcher = start_watcher(watch.root(), send.clone());
    thread::spawn(move || {
        let mut work = Work {
            rescan: true,
            ..Work::default()
        };
        let (mut last_scan, mut last_full) = (Instant::now(), Instant::now());

        // A rescan asked for by an untracked file waits out `RESCAN_RATE_LIMIT`, so
        // writes to a file that is never tracked can't rescan nonstop.
        let mut pending = false;
        loop {
            let polling = watcher.is_none();
            pending |= watch.needs_rescan(&work.changed);
            let scan = if work.rescan || last_full.elapsed() >= FULL_SCAN_EVERY {
                Some(Scan::Full)
            } else if (pending || polling) && last_scan.elapsed() >= RESCAN_RATE_LIMIT {
                Some(Scan::Partial)
            } else {
                None
            };
            let changed = match scan {
                Some(scan) => {
                    last_scan = Instant::now();
                    if scan == Scan::Full {
                        last_full = last_scan;
                    }
                    pending = false;
                    watch.rescan(SystemTime::now(), scan)
                }
                None => watch.poll_paths(&work.changed),
            };
            if (changed || work.rescan) && !publish(watch.agents()) {
                return;
            }
            let until = |last: Instant, every: Duration| every.saturating_sub(last.elapsed());
            let full = until(last_full, FULL_SCAN_EVERY);
            let partial = until(last_scan, RESCAN_RATE_LIMIT);
            let wait = match (polling, pending) {
                (false, false) => full,
                (false, true) => full.min(partial),
                (true, _) => full.min(partial),
            };
            match next_work(&messages, wait, &mut watcher) {
                Some(next) => work = next,
                None => return,
            }
        }
    });
    Rescan(send)
}

/// Waits up to `wait` for something to do, then gathers the rest of the
/// burst for `DEBOUNCE`. Drops a watcher that failed. Returns `None` once
/// nothing can send.
fn next_work(
    messages: &Receiver<Message>,
    wait: Duration,
    watcher: &mut Option<RecommendedWatcher>,
) -> Option<Work> {
    let mut work = Work::default();
    let mut until = Instant::now() + wait;
    let mut gathering = false;
    loop {
        let message = match messages.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(message) => message,
            Err(RecvTimeoutError::Timeout) => return Some(work),
            Err(RecvTimeoutError::Disconnected) => return None,
        };
        match message {
            Message::Rescan => {
                work.rescan = true;
                return Some(work);
            }
            Message::Missed => work.rescan = true,
            Message::Failed => {
                *watcher = None;
                work.rescan = true;
            }
            Message::Changed(paths) => work.changed.extend(paths),
        }
        if !gathering {
            gathering = true;
            until = Instant::now() + DEBOUNCE;
        }
    }
}

/// Watches `root` and everything under it, sending what changed. `None` when
/// the platform's watcher can't start, such as on some network drives or when
/// inotify is out of watches.
fn start_watcher(root: &Path, send: Sender<Message>) -> Option<RecommendedWatcher> {
    // Events name real paths, so a root reached through a symbolic link is
    // mapped back to the paths the watch tracks.
    let real_root = root.canonicalize().ok()?;
    let watched = real_root.clone();
    let root = root.to_path_buf();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        let message = match event {
            Ok(event) if event.need_rescan() => Message::Missed,
            Ok(event) if matches!(event.kind, EventKind::Access(_)) => return,
            Ok(event) => {
                let paths = event.paths.iter();
                Message::Changed(paths.map(|p| under(&root, &real_root, p)).collect())
            }
            Err(_) => Message::Failed,
        };
        let _ = send.send(message);
    })
    .ok()?;
    watcher.watch(&watched, RecursiveMode::Recursive).ok()?;
    Some(watcher)
}

/// `path`, an event path under `real_root`, as the same path under `root`.
fn under(root: &Path, real_root: &Path, path: &Path) -> PathBuf {
    match path.strip_prefix(real_root) {
        Ok(rest) => root.join(rest),
        Err(_) => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;

    use serde_json::json;

    use super::*;
    use crate::domain::agent::Activity;
    use crate::domain::presence::Thresholds;
    use crate::source::discover::Scope;
    use crate::test_utils::{json, temp_dir};

    /// Spawns a watch on `root` that sends what it publishes.
    fn spawned(root: &Path) -> (Rescan, Receiver<Arc<[Agent]>>) {
        let scope = Scope {
            root: root.to_owned(),
            window: Duration::from_hours(1),
            keep_attention: Duration::ZERO,
        };
        let (send, published) = mpsc::channel();
        let watch = Watch::new(scope, Thresholds::default());
        let rescan = spawn(watch, move |agents| send.send(agents).is_ok());
        (rescan, published)
    }

    fn asking(agents: &[Agent]) -> Vec<bool> {
        let asking = agents
            .iter()
            .map(|a| matches!(a.activity, Activity::Asking { .. }));
        asking.collect()
    }

    fn question() -> String {
        let ask = json!({ "questions": [] });
        json::tool_use("10:00:00", "q1", "AskUserQuestion", ask) + "\n"
    }

    /// With no rescan due for 30 seconds, only an event can bring the new
    /// line in within 2 seconds.
    #[test]
    fn spawn_reads_a_write_from_file_events() {
        let root = temp_dir("events");
        fs::create_dir_all(root.join("-work")).unwrap();
        let path = root.join("-work/s.jsonl");
        fs::write(&path, json::reply("10:00:00", "Done") + "\n").unwrap();
        let (_rescan, published) = spawned(&root);
        let first = published.recv_timeout(Duration::from_secs(5)).unwrap();
        thread::sleep(Duration::from_millis(500));

        let mut file = fs::File::options().append(true).open(&path).unwrap();
        file.write_all(question().as_bytes()).unwrap();
        drop(file);
        let next = published.recv_timeout(Duration::from_secs(2)).unwrap();

        assert_eq!((asking(&first), asking(&next)), (vec![false], vec![true]));
    }

    #[test]
    fn spawn_polls_when_the_root_can_not_be_watched() {
        let root = temp_dir("polling").join("missing");
        let (_rescan, published) = spawned(&root);
        let first = published.recv_timeout(Duration::from_secs(5)).unwrap();
        fs::create_dir_all(root.join("-work")).unwrap();
        fs::write(root.join("-work/s.jsonl"), question()).unwrap();
        let next = published.recv_timeout(RESCAN_RATE_LIMIT + Duration::from_secs(2));

        assert_eq!(
            (asking(&first), asking(&next.unwrap())),
            (vec![], vec![true])
        );
    }

    #[test]
    fn under_maps_real_paths_back_to_the_root_given() {
        let (root, real) = (Path::new("/link/projects"), Path::new("/real/projects"));
        let under = |path| under(root, real, Path::new(path));

        assert_eq!(
            under("/real/projects/-work/s.jsonl"),
            Path::new("/link/projects/-work/s.jsonl")
        );
        assert_eq!(under("/elsewhere/x"), Path::new("/elsewhere/x"));
    }
}
