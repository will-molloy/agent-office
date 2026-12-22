//! The synthetic office the snapshot tests draw, and the binary runs they share.

// Each test file uses a different part of this module.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};
use serde_json::{Value, json};

use agent_office::scene::holiday::HOLIDAYS;

/// The time every frame is drawn at.
pub const NOW: &str = "2026-01-01T10:12:00Z";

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

/// The result of the call made at `call_time`, with `output`.
fn result(time: &str, call_time: &str, output: &str) -> Value {
    let id = format!("t{call_time}");
    let block = json!({ "type": "tool_result", "tool_use_id": id, "content": output });
    json!({ "type": "user", "timestamp": time, "message": { "content": [block] } })
}

/// A reply that read 41k tokens of context and wrote 900.
fn reply(time: &str) -> Value {
    let mut reply = assistant(time, json!([{ "type": "text", "text": "Done." }]));
    let usage =
        json!({ "input_tokens": 3, "cache_read_input_tokens": 41_000, "output_tokens": 900 });
    reply["message"]["id"] = json!(format!("m{time}"));
    reply["message"]["usage"] = usage;
    reply
}

fn title(text: &str) -> Value {
    json!({ "type": "custom-title", "timestamp": "09:00:00", "customTitle": text })
}

/// Ten agents: three that need attention in the Idle room, one with a pull
/// request ready, four working in four rooms, one of them viewing a pull
/// request, one idle at its desk, a subagent in the Idle room, and one gone
/// home. Each transcript sits under a project folder like `-home-dev-api`,
/// works in `/home/dev/api`, and is on `branch`.
///
/// Each call writes a fresh tree under the target directory.
pub fn office() -> PathBuf {
    static OFFICES: AtomicUsize = AtomicUsize::new(0);
    let office = OFFICES.fetch_add(1, Ordering::Relaxed);
    let name = format!("office-{}-{office}", std::process::id());
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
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
    let tested = result("10:11:50", "10:11:00", "ok");
    let test = vec![bash("10:11:00", "npm test"), tested, reply("10:11:54")];
    let viewed = result(
        "10:11:40",
        "10:05:00",
        "https://github.com/acme/docs/pull/7",
    );
    let docs = vec![
        title("Sidebar docs"),
        bash("10:05:00", "gh pr view 7"),
        viewed,
    ];
    let created = result(
        "10:08:40",
        "10:08:30",
        "https://github.com/acme/lint/pull/12",
    );
    let lint = vec![
        bash("10:08:30", "gh pr create --fill"),
        created,
        reply("10:09:00"),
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
        ("lint/s7", "main", lint),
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

/// The size in cells of the terminal the screenshots are drawn for.
pub const SCREENSHOT_SIZE: &str = "240x80";

/// The pixel office as the binary draws it at `NOW`, with `args` after the
/// common ones.
pub fn office_screenshot(root: &Path, args: &[&str]) -> RgbaImage {
    let path = root.with_extension("png");
    let mut args = args.to_vec();
    args.extend([
        "--snapshot",
        SCREENSHOT_SIZE,
        "--screenshot",
        path.to_str().unwrap(),
    ]);
    run(root, &args);
    image::open(path).unwrap().into_rgba8()
}

/// Asserts that the office drawn in the theme called `theme` matches its saved
/// screenshots, one with no holiday and one for each listed holiday.
///
/// Each screenshot names its holiday, or none, so none depends on the date. The
/// clock is 1 January, which a holiday may claim.
pub fn assert_office_screenshots(theme: &str) {
    let plain = office_screenshot(&office(), &["--office-theme", theme, "--holiday", "none"]);
    assert_screenshot(theme, &plain);
    for holiday in HOLIDAYS {
        let args = ["--office-theme", theme, "--holiday", holiday.name];
        let screenshot = office_screenshot(&office(), &args);
        assert_screenshot(&format!("{theme}-{}", holiday.name), &screenshot);
    }
}

/// Asserts that `actual` has the pixels of `tests/screenshots/<name>.png`.
///
/// A mismatch saves `actual` under the target directory and names both files.
/// With `UPDATE_SCREENSHOTS` set, it rewrites the saved screenshot instead.
pub fn assert_screenshot(name: &str, actual: &RgbaImage) {
    let saved = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/screenshots")
        .join(format!("{name}.png"));
    let expected = image::open(&saved).ok().map(DynamicImage::into_rgba8);
    if expected.as_ref() == Some(actual) {
        return;
    }
    if std::env::var_os("UPDATE_SCREENSHOTS").is_some() {
        fs::create_dir_all(saved.parent().unwrap()).unwrap();
        save(actual, &saved);
        return;
    }
    let failed = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("screenshots")
        .join(format!("{name}.png"));
    fs::create_dir_all(failed.parent().unwrap()).unwrap();
    save(actual, &failed);
    let why = match expected {
        None => "is missing or unreadable".to_owned(),
        Some(e) if e.dimensions() != actual.dimensions() => {
            format!(
                "is {:?} pixels, not {:?}",
                e.dimensions(),
                actual.dimensions()
            )
        }
        Some(e) => {
            let differing = e.pixels().zip(actual.pixels()).filter(|(a, b)| a != b);
            format!("differs in {} pixels", differing.count())
        }
    };
    panic!(
        "the saved screenshot {} {why}\nthe actual screenshot is {}\nrun UPDATE_SCREENSHOTS=1 cargo test --locked to save it",
        saved.display(),
        failed.display(),
    );
}

/// Saves `image` as a PNG at `path`, compressed as far as it goes so the
/// saved screenshots stay small.
fn save(image: &RgbaImage, path: &Path) {
    let file = fs::File::create(path).unwrap();
    let encoder = PngEncoder::new_with_quality(file, CompressionType::Best, FilterType::Adaptive);
    let (w, h) = image.dimensions();
    encoder
        .write_image(image.as_raw(), w, h, ExtendedColorType::Rgba8)
        .unwrap();
}

/// `agent-office` over the office in `root` at `NOW`, with `args` after the
/// common ones. Panics unless it succeeds.
pub fn run(root: &Path, args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-office"))
        .args(["--window", "36500d", "--now", NOW])
        .args(args)
        .arg("--root")
        .arg(root)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "agent-office failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}
