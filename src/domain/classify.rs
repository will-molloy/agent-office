//! Picks a department from a tool call by walking `rules::RULES`.
//!
//! The first matching rule wins. A call that matches no rule leaves the agent
//! where it is.

use crate::domain::room::Department;
use crate::domain::rules::{RULES, When, Words};
use crate::domain::transcript::{Ask, Builtin, Tool, ToolCall};
use crate::shell;

/// The room a tool call belongs in, or `None` when no rule matches.
///
/// `current` is the room the agent's tool calls put it in so far.
pub fn classify(call: &ToolCall, current: Option<Department>) -> Option<Department> {
    let input = &call.input;
    let segments = input.command.as_deref().map(shell::segments);
    let segments = segments.unwrap_or_default();
    let mentions =
        |text: &Option<String>, words| text.as_deref().is_some_and(|t| has_word(t, words));
    let mcp = match &call.tool {
        Tool::Mcp { server, tool } => Some((server.as_str(), tool.as_deref().unwrap_or(""))),
        _ => None,
    };
    let matches = |when: &When| match when {
        When::Planning => {
            matches!(
                call.tool,
                Tool::Builtin(Builtin::EnterPlanMode) | Tool::Ask(Ask::Plan(_))
            )
        }
        When::AskingIn(room) => {
            matches!(call.tool, Tool::Ask(Ask::Question(_))) && current == Some(*room)
        }
        When::Delegation(words) => {
            matches!(call.tool, Tool::Builtin(Builtin::Task | Builtin::Agent))
                && (mentions(&input.subagent_type, words) || mentions(&input.description, words))
        }
        When::Skill(words) => {
            call.tool == Tool::Builtin(Builtin::Skill) && mentions(&input.skill, words)
        }
        When::McpServer(servers) => mcp.is_some_and(|(server, _)| has_word(server, servers)),
        When::McpServerVerb(servers, verbs) => {
            mcp.is_some_and(|(server, tool)| has_word(server, servers) && has_word(tool, verbs))
        }
        When::McpVerb(verbs) => mcp.is_some_and(|(_, tool)| has_word(tool, verbs)),
        When::Builtin(builtins) => matches!(call.tool, Tool::Builtin(b) if builtins.contains(&b)),
        When::CommandWord(words) => segments.iter().any(|segment| {
            segment[1..].iter().any(|word| {
                words.iter().any(|w| {
                    word.strip_prefix(w)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
                })
            })
        }),
        When::CommandStarts(prefixes) => segments
            .iter()
            .any(|segment| prefixes.iter().any(|prefix| segment.starts_with(prefix))),
        When::CommandMentions(part) => segments.iter().flatten().any(|word| word.contains(part)),
        When::AnyCommand => input.command.is_some(),
    };
    RULES
        .iter()
        .find_map(|(when, room)| matches(when).then_some(*room))
}

/// The room a subagent's type or description puts it in before its first tool call.
pub fn delegation(text: &str) -> Option<Department> {
    RULES.iter().find_map(|(when, room)| match when {
        When::Delegation(words) if has_word(text, words) => Some(*room),
        _ => None,
    })
}

/// Whether a word of `text`, lower-cased and split on non-alphanumerics, starts with one of `words`.
fn has_word(text: &str, words: Words) -> bool {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|part| words.iter().any(|w| part.starts_with(w)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::room::Department::{Design, Dev, Research, Review, Test};
    use crate::test_utils::{ask, call};

    fn room(name: &str, fields: &[(&str, &str)]) -> Option<Department> {
        classify(&call(name, fields), None)
    }

    /// The room of each tool named in `names`.
    fn tools(names: &str) -> Vec<Option<Department>> {
        names
            .split_whitespace()
            .map(|name| room(name, &[]))
            .collect()
    }

    /// The room of each `Bash` command in a comma-separated list.
    fn commands(list: &str) -> Vec<Option<Department>> {
        list.split(", ")
            .map(|c| room("Bash", &[("command", c)]))
            .collect()
    }

    fn agent(kind: &str, about: &str) -> Option<Department> {
        room("Agent", &[("subagent_type", kind), ("description", about)])
    }

    #[test]
    fn classify_routes_tools_by_name() {
        let research = tools(
            "Read Grep Glob LS WebFetch WebSearch mcp__docs__search_pages mcp__atlassian__search",
        );
        let dev = tools(
            "Edit Write NotebookEdit mcp__newrelic__run_query mcp__linear__create_issue mcp__slack__send_message",
        );
        let rest = tools("EnterPlanMode mcp__figma__get_frame mcp__docs__create_page SomethingNew");

        assert_eq!(research, [Some(Research); 8]);
        assert_eq!(dev, [Some(Dev); 6]);
        assert_eq!(rest, [Some(Design), Some(Design), None, None]);
    }

    #[test]
    fn classify_keeps_a_question_in_design_only_while_designing() {
        let question = ask("q1", Ask::Question(None));
        let plan = ask("p1", Ask::Plan(String::new()));

        assert_eq!(classify(&question, Some(Design)), Some(Design));
        assert_eq!(classify(&question, Some(Dev)), None);
        assert_eq!(classify(&plan, Some(Dev)), Some(Design));
    }

    #[test]
    fn classify_routes_delegations_and_skills_by_their_words() {
        let skill = |name| room("Skill", &[("skill", name)]);

        assert_eq!(agent("Plan", "Design the API"), Some(Design));
        assert_eq!(agent("general-purpose", "Review the diff"), Some(Review));
        assert_eq!(agent("Explore", "Map the code"), Some(Research));
        assert_eq!(agent("general-purpose", "Prototype the form"), Some(Design));
        assert_eq!(agent("general-purpose", "Rename things"), None);
        assert_eq!(skill("code-review"), Some(Review));
        assert_eq!(skill("ux-mockup"), Some(Design));
        assert_eq!(skill("commit"), None);
    }

    #[test]
    fn classify_routes_commands_by_their_words() {
        let test = "cargo test, cd app && cargo test --all, pytest -q, npx jest, go test ./..., \
            npm run test:unit, cargo nextest run";
        let dev = "cargo build --release, test -f Cargo.toml, make linux, terraform plan, \
            kubectl get pods, aws s3 ls, ./scripts/deploy.sh prod";

        assert_eq!(commands(test), [Some(Test); 7]);
        assert_eq!(commands(dev), [Some(Dev); 7]);
        assert_eq!(commands("gh pr list, git diff"), [Some(Review); 2]);
        assert_eq!(commands("rg TODO, git log"), [Some(Research); 2]);
    }
}
