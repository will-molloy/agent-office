//! Which department each kind of tool call puts an agent in.
//!
//! `RULES` is an ordered table and the first matching rule wins. `classify`
//! walks it.

use crate::domain::room::Department::{self, Design, Dev, Research, Review, Test};
use crate::domain::transcript::Builtin;

pub(super) type Words = &'static [&'static str];

/// When a rule applies to a tool call.
///
/// Word lists match words or word prefixes, where words are split on anything
/// that is not a letter or digit. `ux` matches `ux-review`, not `linux`.
pub(super) enum When {
    /// `EnterPlanMode` or `ExitPlanMode`.
    Planning,

    /// `AskUserQuestion` while the agent is already in this room.
    AskingIn(Department),

    /// `Task` or `Agent` whose subagent type or description has one of these words.
    Delegation(Words),

    /// `Skill` whose skill name has one of these words.
    Skill(Words),

    /// An MCP tool whose server name has one of these words.
    McpServer(Words),

    /// An MCP tool whose server name has one of the first words and whose tool name one of the second.
    McpServerVerb(Words, Words),

    /// An MCP tool whose tool name has one of these words.
    McpVerb(Words),
    Builtin(&'static [Builtin]),

    /// A command segment has, after its first word, a word equal to one of these or to one followed by `:`.
    CommandWord(Words),

    /// A command segment starts with one of these word sequences.
    CommandStarts(&'static [Words]),

    /// A word of a command segment contains this text, such as `deploy` in `./scripts/deploy.sh`.
    CommandMentions(&'static str),

    /// The call has a command, whatever the tool.
    AnyCommand,
}

#[rustfmt::skip]
const DESIGNING: Words = &["plan", "architect", "adr", "erd", "spec", "diagram", "design", "mockup", "prototyp", "ux", "figma", "wireframe"];
const REVIEWING: Words = &["review", "audit", "critique"];
const TESTING: Words = &["test", "qa", "verify"];
const RESEARCHING: Words = &["explore", "research", "search", "investigat", "find"];

#[rustfmt::skip]
pub(super) const RULES: &[(When, Department)] = &[
    (When::Planning, Design),
    (When::AskingIn(Design), Design),
    (When::Delegation(REVIEWING), Review),
    (When::Delegation(DESIGNING), Design),
    (When::Delegation(TESTING), Test),
    (When::Delegation(RESEARCHING), Research),
    (When::Skill(REVIEWING), Review),
    (When::Skill(DESIGNING), Design),
    (When::Skill(TESTING), Test),
    (When::McpServer(&["figma", "design", "canva", "excalidraw"]), Design),
    (When::McpServer(&["newrelic", "datadog", "grafana", "aws", "gcp", "azure", "cloudwatch", "sentry", "pagerduty", "launchdarkly", "statsig"]), Dev),
    (When::McpServerVerb(
        &["confluence", "jira", "notion", "slack", "linear", "atlassian"],
        &["create", "update", "add", "edit", "post", "send", "comment", "transition", "write", "publish", "reply"],
    ), Dev),
    (When::Builtin(&[Builtin::Read, Builtin::Grep, Builtin::Glob, Builtin::Ls, Builtin::WebFetch, Builtin::WebSearch, Builtin::ToolSearch, Builtin::NotebookRead]), Research),
    (When::McpVerb(&["search", "fetch", "read", "get", "list", "query", "lookup", "find"]), Research),
    (When::Builtin(&[Builtin::Edit, Builtin::MultiEdit, Builtin::Write, Builtin::NotebookEdit]), Dev),
    (When::CommandWord(&["test", "pytest", "jest", "vitest", "mocha", "nextest", "rspec", "phpunit", "playwright", "tox", "ctest"]), Test),
    (When::CommandStarts(&[&["pytest"], &["jest"], &["vitest"], &["rspec"], &["phpunit"], &["tox"]]), Test),
    (When::CommandStarts(&[&["gh", "pr"], &["gh", "run"], &["glab", "mr"], &["git", "diff"]]), Review),
    (When::CommandStarts(&[&["terraform"], &["tofu"], &["kubectl"], &["helm"], &["docker"], &["aws"], &["gcloud"], &["az"], &["pulumi"], &["ansible-playbook"]]), Dev),
    (When::CommandMentions("deploy"), Dev),
    (When::CommandStarts(&[
        &["ls"], &["cat"], &["head"], &["tail"], &["less"], &["grep"], &["rg"], &["find"], &["fd"], &["tree"], &["wc"], &["jq"], &["curl"],
        &["git", "log"], &["git", "show"], &["git", "status"], &["git", "blame"],
    ]), Research),
    (When::AnyCommand, Dev),
];
