//! Optional adapter for projects that run an AI-DLC workflow.
//!
//! Such a project keeps an `aidlc-state.md` file with lines like
//! `- **Active Agent**: aidlc-developer-agent` and
//! `- **Current Stage**: code-generation`. When a session's working directory
//! has one, the active agent's role decides the session's room and the stage
//! shows in the details pane. Without the file nothing changes.

use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::agent::Workflow;
use crate::domain::room::Department;

const STATE_FILE: &str = "aidlc-state.md";

/// Reads the workflow state for a working directory, if it has one.
pub fn read(cwd: &Path) -> Option<Workflow> {
    parse(&fs::read_to_string(locate(cwd)?).ok()?)
}

/// Finds the state file: in the directory itself, else the active intent's record.
fn locate(cwd: &Path) -> Option<PathBuf> {
    let direct = cwd.join(STATE_FILE);
    if direct.is_file() {
        return Some(direct);
    }
    let workspace = cwd.join("aidlc");
    let space = read_cursor(&workspace.join("active-space")).unwrap_or_else(|| "default".into());
    let intents = workspace.join("spaces").join(space).join("intents");
    let intent = read_cursor(&intents.join("active-intent"))?;
    let record = intents.join(intent).join(STATE_FILE);
    record.is_file().then_some(record)
}

/// A cursor file's value, when it names one directory.
fn read_cursor(path: &Path) -> Option<String> {
    let value = fs::read_to_string(path).ok()?.trim().to_owned();
    let safe = !value.is_empty() && !value.contains(['/', '\\']) && value != "..";
    safe.then_some(value)
}

/// Reads the `Active Agent` and `Current Stage` fields. The agent is required.
fn parse(text: &str) -> Option<Workflow> {
    let agent = field(text, "Active Agent")?;
    Some(Workflow {
        room: role_room(&agent),
        stage: field(text, "Current Stage"),
    })
}

fn field(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        let key = key.trim_matches(|c: char| c == '-' || c == '*' || c.is_whitespace());
        if key != name {
            return None;
        }
        let value = value.trim_matches(|c: char| c == '*' || c == '`' || c.is_whitespace());
        (!value.is_empty()).then(|| value.to_owned())
    })
}

/// The room for a workflow role such as `aidlc-quality-agent` or `quality`.
fn role_room(agent: &str) -> Option<Department> {
    let role = agent.trim().to_lowercase();
    let role = role.strip_prefix("aidlc-").unwrap_or(&role);
    let role = role.strip_suffix("-agent").unwrap_or(role);
    match role {
        "architect" | "product" | "delivery" | "composer" | "design" => Some(Department::Design),
        "developer" | "aws-platform" | "pipeline-deploy" | "operations" => Some(Department::Dev),
        "quality" => Some(Department::Test),
        "architecture-reviewer" | "product-lead" | "devsecops" | "compliance" => {
            Some(Department::Review)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::temp_dir;

    fn workflow(room: Option<Department>, stage: Option<&str>) -> Option<Workflow> {
        let stage = stage.map(str::to_owned);
        Some(Workflow { room, stage })
    }

    #[test]
    fn parse_reads_markdown_and_plain_fields_and_needs_an_agent() {
        let bold = "# State\n\n- **Active Agent**: aidlc-developer-agent\n- **Current Stage**: `code-generation`\n";
        let coding = workflow(Some(Department::Dev), Some("code-generation"));
        let testing = workflow(Some(Department::Test), None);

        assert_eq!(parse(bold), coding);
        assert_eq!(parse("Active Agent: quality\n"), testing);
        assert_eq!(parse("Active Agent: aidlc-x-agent"), workflow(None, None));
        assert_eq!(parse("- **Current Stage**: build\n"), None);
    }

    #[test]
    fn read_follows_the_active_space_and_intent() {
        let cwd = temp_dir("aidlc");
        let intents = cwd.join("aidlc/spaces/team/intents");
        fs::create_dir_all(intents.join("billing")).unwrap();
        fs::write(cwd.join("aidlc/active-space"), "team\n").unwrap();
        fs::write(intents.join("active-intent"), "billing").unwrap();
        let state = intents.join("billing").join(STATE_FILE);
        fs::write(state, "Active Agent: design").unwrap();

        assert_eq!(read(&cwd), workflow(Some(Department::Design), None));
        fs::write(intents.join("active-intent"), "..").unwrap();
        assert_eq!(read(&cwd), None);
    }
}
