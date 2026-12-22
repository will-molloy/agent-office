//! Frames printed by `--snapshot` for a synthetic office.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

/// The time every frame is drawn at.
const NOW: &str = "2026-01-01T10:12:00Z";

fn assistant(time: &str, content: Value) -> Value {
    let message = json!({ "model": "claude-opus-5-5", "content": content });
    json!({ "type": "assistant", "timestamp": time, "message": message })
}

/// A call to `name` with id `t<time>`.
fn tool(time: &str, name: &str, input: Value) -> Value {
    let block =
        json!({ "type": "tool_use", "id": format!("t{time}"), "name": name, "input": input });
    assistant(time, json!([block]))
}

/// The result of the call made at `call_time`.
fn result(time: &str, call_time: &str) -> Value {
    let block = json!({ "type": "tool_result", "tool_use_id": format!("t{call_time}") });
    json!({ "type": "user", "timestamp": time, "message": { "content": [block] } })
}

fn reply(time: &str) -> Value {
    assistant(time, json!([{ "type": "text", "text": "Done." }]))
}

fn title(text: &str) -> Value {
    json!({ "type": "custom-title", "timestamp": "09:00:00", "customTitle": text })
}

/// Ten agents: three that need attention in the Idle room, four working in four
/// rooms, one idle at its desk, a subagent in the Idle room, and one gone
/// home. Each transcript sits under a project folder like `-home-dev-api`,
/// works in `/home/dev/api`, and is on `branch`.
fn office() -> PathBuf {
    let root = std::env::temp_dir().join(format!("agent-office-snapshot-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let bash = |time, command| tool(time, "Bash", json!({ "command": command }));
    let edit = tool("10:11:55", "Edit", json!({ "file_path": "/src/main.rs" }));
    let glob = tool("10:11:58", "Glob", json!({ "pattern": "**/nav*.md" }));
    let questions = json!([{ "header": "Which cache store?" }]);
    let ask = tool(
        "10:08:00",
        "AskUserQuestion",
        json!({ "questions": questions }),
    );
    let tested = result("10:11:50", "10:11:00");
    let test = vec![bash("10:11:00", "npm test"), tested, reply("10:11:54")];
    let viewed = result("10:11:40", "10:05:00");
    let docs = vec![
        title("Sidebar docs"),
        bash("10:05:00", "gh pr view 7"),
        viewed,
    ];
    let sessions = [
        (
            "api/s1",
            "feat/abc-123",
            vec![title("Health endpoint"), edit],
        ),
        ("web/s2", "main", vec![bash("10:11:52", "npm run build")]),
        ("billing/s3", "main", test),
        ("docs/s4", "main", docs),
        ("docs/s4/subagents/agent-a1", "main", vec![glob]),
        ("infra/s5", "ops-7", vec![ask]),
        ("notes/s6", "main", vec![reply("10:02:00")]),
        ("lint/s7", "main", vec![reply("10:09:00")]),
        (
            "scratch/s8/subagents/agent-b1",
            "main",
            vec![reply("10:05:00")],
        ),
        ("old/s9", "main", vec![reply("08:00:00")]),
    ];
    for (path, branch, lines) in sessions {
        let cwd = format!("/home/dev/{}", path.split('/').next().unwrap());
        let lines = lines.into_iter().map(|mut line| {
            let at = format!("2026-01-01T{}Z", line["timestamp"].as_str().unwrap());
            let context = json!({ "timestamp": at, "cwd": cwd, "gitBranch": branch });
            line.as_object_mut()
                .unwrap()
                .extend(context.as_object().unwrap().clone());
            line.to_string() + "\n"
        });
        let path = root.join(format!("-home-dev-{path}.jsonl"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, lines.collect::<String>()).unwrap();
    }
    let meta = r#"{"agentType":"Explore","description":"Map the sidebar layout"}"#;
    let meta_path = root.join("-home-dev-docs/s4/subagents/agent-a1.meta.json");
    fs::write(meta_path, meta).unwrap();
    root
}

fn snapshot(root: &Path, size: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-office"))
        .args(["--window", "36500d", "--now", NOW])
        .args(["--snapshot", size, "--root"])
        .arg(root)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn snapshot_fits_the_office_and_table_to_the_terminal() {
    let root = office();

    assert_eq!(snapshot(&root, "80x24"), FRAME_80X24);
    assert_eq!(snapshot(&root, "100x22"), FRAME_100X22);
    assert_eq!(snapshot(&root, "160x40"), FRAME_160X40);
    assert_eq!(snapshot(&root, "36x8"), FRAME_36X8);
}

/// Rooms with more agents than fit as sprites list each agent's face and name.
const FRAME_80X24: &str = "\
┌ Agent Office ──────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
│┌ Research · 1 working ──┐┌ Design · 0 working ────┐┌ Dev · 2 working ───────┐│
││ ▄▀▀▄                   ││                        ││ █oo█ Health endpoint   ││
││ █o █ ┌┬┐               ││                        ││ █oo█ web · main        ││
││ ▐██▌▄│││               ││                        ││                        ││
││ Map the sidebar layout ││                        ││                        ││
│┌ Test · 1 working ──────┐┌ Review · 1 working ────┐┌ Idle · 4 ──────────────┐│
││ ▄▀▀▄                   ││ ▄▀▀▄                   ││ █--█ lint · main       ││
││ █--█                   ││ █o █ ▐=▌               ││ █--█ infra · ops-7     ││
││ ▐██▌ z                 ││ ▐██▌▄▐=▌               ││ █--█ notes · main      ││
││ billing · main         ││ Sidebar docs           ││ █^^█ scratch · main    ││
│└────────────────────────┘└────────────────────────┘└────────────────────────┘│
│  Agent                  Room ▼    Model     Last action         Age  Status  │
│! lint · main            Idle      opus-5.5  Done.               3m   reply   │
│! infra · ops-7          Idle      opus-5.5  Which cache store?  4m   question│
│! notes · main           Idle      opus-5.5  Done.               10m  reply   │
│  Map the sidebar…       Research  opus-5.5  Glob **/nav*.md     2s   active  │
│  Health endpoint        Dev       opus-5.5  Edit main.rs        1h   active  │
│  web · main             Dev       opus-5.5  Bash npm run        8s   active  │
│  billing · main         Test      opus-5.5  Bash npm test       1m   idle 6s │
│  Sidebar docs           Review    opus-5.5  Bash gh pr          1h   active  │
│  scratch · main         Idle      opus-5.5                      7m   idle 7m │
│  old · main                       opus-5.5                      2h   home 2h │
└ q quit · ? help ─────────────────────────────────────────────────────────────┘
";

/// Wide enough for every key hint, so Last action takes the spare width, and
/// for two narrow sprites side by side in Dev.
const FRAME_100X22: &str = "\
┌ Agent Office ──────────────────────────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
│┌ Research · 1 working ─────────┐┌ Design · 0 working ──────────┐┌ Dev · 2 working ──────────────┐│
││ ▄▀▀▄                          ││                              ││ ▄▀▀▄ ┌──┐      ▄▀▀▄ ┌──┐      ││
││ █o █ ┌┬┐                      ││                              ││ █oo█ │▄ │      █oo█ │▄▄│      ││
││ ▐██▌▄│││                      ││                              ││ ▐██▙▄└──┘      ▐██▛▀└──┘      ││
││ Map the sidebar layout        ││                              ││ Health endpoi… web · main     ││
│┌ Test · 1 working ─────────────┐┌ Review · 1 working ──────────┐┌ Idle · 4 ─────────────────────┐│
││ ▄▀▀▄                          ││ ▄▀▀▄                         ││ █--█ lint · main              ││
││ █--█                          ││ █o █ ▐=▌                     ││ █--█ infra · ops-7            ││
││ ▐██▌ z                        ││ ▐██▌▄▐=▌                     ││ █--█ notes · main             ││
││ billing · main                ││ Sidebar docs                 ││ █^^█ scratch · main           ││
│└───────────────────────────────┘└──────────────────────────────┘└───────────────────────────────┘│
│  Agent                   Room ▼    Model     Last action                            Age  Status  │
│! lint · main             Idle      opus-5.5  Done.                                  3m   reply   │
│! infra · ops-7           Idle      opus-5.5  Which cache store?                     4m   question│
│! notes · main            Idle      opus-5.5  Done.                                  10m  reply   │
│  Map the sidebar layout  Research  opus-5.5  Glob **/nav*.md                        2s   active  │
│  Health endpoint         Dev       opus-5.5  Edit main.rs                           1h   active  │
│  web · main              Dev       opus-5.5  Bash npm run                           8s   active  │
│  billing · main          Test      opus-5.5  Bash npm test                          1m   idle 6s │
│  Sidebar docs            Review    opus-5.5  Bash gh pr                             1h   active  │
└ q quit · ↑↓ select · enter details · s sort: room · r rescan · ? help ───────────────────────────┘
";

/// Tall enough for two rows of sprites, so the Idle room wraps its four.
const FRAME_160X40: &str = "\
┌ Agent Office ──────────────────────────────────────────────────────────────────────────────────────────────── 3 need attention · 5 working · 1 idle · 1 home ┐
│┌ Research · 1 working ─────────────────────────────┐┌ Design · 0 working ──────────────────────────────┐┌ Dev · 2 working ──────────────────────────────────┐│
││ ▄▀▀▄                                              ││                                                  ││ ▄▀▀▄ ┌──┐               ▄▀▀▄ ┌──┐                 ││
││ █o █ ┌┬┐                                          ││                                                  ││ █oo█ │▄ │               █oo█ │▄▄│                 ││
││ ▐██▌▄│││                                          ││                                                  ││ ▐██▙▄└──┘               ▐██▛▀└──┘                 ││
││ Map the sidebar layout                            ││                                                  ││ Health endpoint         web · main                ││
││                                                   ││                                                  ││                                                   ││
││                                                   ││                                                  ││                                                   ││
││                                                   ││                                                  ││                                                   ││
││                                                   ││                                                  ││                                                   ││
│┌ Test · 1 working ─────────────────────────────────┐┌ Review · 1 working ──────────────────────────────┐┌ Idle · 4 ─────────────────────────────────────────┐│
││ ▄▀▀▄                                              ││ ▄▀▀▄                                             ││ ▄▀▀▄  ~                 ▄▀▀▄   ~                  ││
││ █--█                                              ││ █o █ ▐=▌                                         ││ █--█   ~                █--█  ~                   ││
││ ▐██▌ z                                            ││ ▐██▌▄▐=▌                                         ││ ▐██▌ ▀█▀                ▐██▌ ▀█▀                  ││
││ billing · main                                    ││ Sidebar docs                                     ││ lint · main             infra · ops-7             ││
││                                                   ││                                                  ││ ▄▀▀▄                    ▄▀▀▄  ~                   ││
││                                                   ││                                                  ││ █--█▀█▀                 █^^█  ~                   ││
││                                                   ││                                                  ││ ▐██▙                    ▐██▌ ▀█▀                  ││
││                                                   ││                                                  ││ notes · main            scratch · main            ││
│└───────────────────────────────────────────────────┘└──────────────────────────────────────────────────┘└───────────────────────────────────────────────────┘│
│  Agent                   Room ▼    Model     Last action                                                                                        Age  Status  │
│! lint · main             Idle      opus-5.5  Done.                                                                                              3m   reply   │
│! infra · ops-7           Idle      opus-5.5  Which cache store?                                                                                 4m   question│
│! notes · main            Idle      opus-5.5  Done.                                                                                              10m  reply   │
│  Map the sidebar layout  Research  opus-5.5  Glob **/nav*.md                                                                                    2s   active  │
│  Health endpoint         Dev       opus-5.5  Edit main.rs                                                                                       1h   active  │
│  web · main              Dev       opus-5.5  Bash npm run                                                                                       8s   active  │
│  billing · main          Test      opus-5.5  Bash npm test                                                                                      1m   idle 6s │
│  Sidebar docs            Review    opus-5.5  Bash gh pr                                                                                         1h   active  │
│  scratch · main          Idle      opus-5.5                                                                                                     7m   idle 7m │
│  old · main                        opus-5.5                                                                                                     2h   home 2h │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
│                                                                                                                                                              │
└ q quit · ↑↓ select · enter details · s sort: room · r rescan · ? help ───────────────────────────────────────────────────────────────────────────────────────┘
";

/// Too small for the office, and too narrow for both titles, so the counts win.
const FRAME_36X8: &str = "\
┌ 3 need attention · 5 working · 1…┐
│Terminal too small for the office │
│  Agent            Last action    │
│! lint · main      Done.          │
│! infra · ops-7    Which cache…   │
│! notes · main     Done.          │
│  Map the…         Glob **/nav*.md│
└ q quit · ? help ─────────────────┘
";
