//! Background shells, monitors and subagents that start or end, as transcript
//! lines record them.

use serde_json::Value;

/// Task statuses that mean a background task is over.
const ENDED: &[&str] = &["completed", "failed", "killed", "stopped", "cancelled"];

/// The task a tool started, from the session's own record of the tool's result.
pub fn started(result: &Value) -> Option<String> {
    let owned = |key: &str| result[key].as_str().map(str::to_owned);
    let launched = result["status"] == "async_launched";
    let agent = owned("agentId").filter(|_| launched);
    owned("backgroundTaskId").or(owned("taskId")).or(agent)
}

/// The tasks that `<task-notification>` blocks anywhere in the raw line
/// report ended. A session repeats a notification in queue, attachment and
/// user lines. A monitor's event notifications have no status, so they are
/// skipped.
pub fn finished(text: &str) -> impl Iterator<Item = String> {
    let mut ended: Vec<String> = text
        .split("<task-notification>")
        .skip(1)
        .filter_map(|block| {
            let block = block.split("</task-notification>").next()?;
            let status = tag(block, "status")?;
            let id = tag(block, "task-id")?;
            ENDED.contains(&status).then(|| id.to_owned())
        })
        .collect();
    ended.dedup();
    ended.into_iter()
}

/// The first `<name>value</name>` whose value is an id of 1 to 64 ASCII
/// letters, digits, `_` or `-`.
fn tag<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let (open, close) = (format!("<{name}>"), format!("</{name}>"));
    let id = |b: u8| b.is_ascii_alphanumeric() || b"_-".contains(&b);
    let valid = |v: &&str| (1..=64).contains(&v.len()) && v.bytes().all(id);
    let mut values = text.split(&open).skip(1);
    values.find_map(|rest| Some(rest.split_once(&close)?.0).filter(valid))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn started_reads_the_task_id_and_only_launched_agents() {
        let launched = json!({ "status": "async_launched", "agentId": "a1" });
        let completed = json!({ "status": "completed", "agentId": "a1" });
        let shell = json!({ "backgroundTaskId": "b1" });

        assert_eq!(started(&shell), Some("b1".into()));
        assert_eq!(started(&json!({ "taskId": "m1" })), Some("m1".into()));
        assert_eq!(started(&launched), Some("a1".into()));
        assert_eq!(started(&completed), None);
    }

    #[test]
    fn finished_reads_each_ended_task_once() {
        let ended = |id: &str, status: &str| {
            format!("<task-notification><task-id>{id}</task-id>{status}</task-notification>")
        };
        let notifications = [
            ended("b1", "<status>completed</status>"),
            ended("b1", "<status>completed</status>"),
            ended("m1", ""),
            ended("bad id", "<status>failed</status>"),
            ended("a1", "<status>killed</status>"),
        ];
        let ids: Vec<_> = finished(&notifications.concat()).collect();

        assert_eq!(ids, ["b1", "a1"]);
    }
}
