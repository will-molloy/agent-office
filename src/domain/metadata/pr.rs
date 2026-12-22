//! Pull requests a session creates, views, merges or closes with `gh` or
//! `glab`, or that the agent links to it.
//!
//! Only the output of the session's own `gh pr` and `glab mr` commands is
//! read, so pull requests in other tools' output or in relayed messages never
//! count. A pull request is known by its label, such as `GH #7`.

use std::sync::LazyLock;

use regex_lite::Regex;

use crate::shell;

/// A GitHub pull request or GitLab merge request URL, capturing its number.
static PULL_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https?://[^\s"'<>()]+/(?:pull|merge_requests)/(\d+)"#)
        .expect("the pull request pattern is valid")
});

/// `gh pr view` and `glab mr view` output naming a merged or closed state,
/// in text (`state:\tMERGED`) or JSON (`"state":"CLOSED"`).
static CLOSED_STATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""?state"?\s*:\s*"?(?:MERGED|CLOSED|merged|closed)\b"#)
        .expect("the closed state pattern is valid")
});

/// A pull request or merge request: its number to show and its URL to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PullRequest {
    pub number: u64,
    pub url: String,
}

impl PullRequest {
    /// The source and number, such as `GH #12` or `GL !45`, or the host name
    /// and number for other hosts. GitHub Enterprise and self-hosted GitLab
    /// are recognised by their path shape.
    pub fn label(&self) -> String {
        let rest = self.url.split_once("://").map_or(&*self.url, |(_, r)| r);
        let host = rest.split('/').next().unwrap_or_default();
        if host == "github.com" || rest.contains("/pull/") {
            format!("GH #{}", self.number)
        } else if host == "gitlab.com" || rest.contains("/merge_requests/") {
            format!("GL !{}", self.number)
        } else {
            format!("{host} #{}", self.number)
        }
    }
}

/// The verdict of a `gh pr checks` run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checks {
    Passing,
    Failing,
    Pending,
}

/// What a `gh pr` or `glab mr` command does to a pull request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrCommand {
    Create,
    View,
    Close,
    Checks,
}

impl PrCommand {
    /// The command, read from the first three words of the segment that does
    /// the work, such as `gh pr create`.
    pub fn of(command: &str) -> Option<PrCommand> {
        let segments = shell::work_segments(command);
        let head = segments.first()?.iter().take(3).copied();
        let head = head.collect::<Vec<_>>().join(" ");
        let commands = [
            ("gh pr create", PrCommand::Create),
            ("glab mr create", PrCommand::Create),
            ("gh pr view", PrCommand::View),
            ("glab mr view", PrCommand::View),
            ("gh pr merge", PrCommand::Close),
            ("gh pr close", PrCommand::Close),
            ("glab mr merge", PrCommand::Close),
            ("glab mr close", PrCommand::Close),
            ("gh pr checks", PrCommand::Checks),
        ];
        let found = commands.into_iter().find(|(c, _)| head.starts_with(c));
        found.map(|(_, command)| command)
    }
}

/// A pull request the session created and has not closed, with its checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ready {
    pub label: String,
    pub checks: Option<Checks>,
}

impl Ready {
    /// Such as `GH #7 ready for review, checks passing`.
    pub fn detail(&self) -> String {
        let checks = match self.checks {
            Some(Checks::Passing) => ", checks passing",
            Some(Checks::Failing) => ", checks failing",
            Some(Checks::Pending) => ", checks pending",
            None => "",
        };
        format!("{} ready for review{checks}", self.label)
    }
}

/// The latest pull request a session created or viewed, the label of the
/// one it created and has not closed, and the latest checks it read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrState {
    latest: Option<PullRequest>,
    created: Option<String>,
    checks: Option<Checks>,
}

impl PrState {
    pub fn latest(&self) -> Option<&PullRequest> {
        self.latest.as_ref()
    }

    pub fn ready(&self) -> Option<Ready> {
        let (label, checks) = (self.created.clone()?, self.checks);
        Some(Ready { label, checks })
    }

    /// Records a pull request the agent linked to the session as created.
    /// The checks read so far stay.
    pub fn link(&mut self, pull_request: PullRequest) {
        self.created = Some(pull_request.label());
        self.latest = Some(pull_request);
    }

    /// Reads the `output` strings of `command`'s result.
    ///
    /// A create or view names the latest pull request, and a create resets
    /// the checks. A merge or close that did not fail, or a view that shows a
    /// merged or closed state, closes the created pull request, unless the
    /// output names another one.
    pub fn settle(&mut self, command: PrCommand, is_error: bool, output: &[String]) {
        let closes = match command {
            PrCommand::Checks => {
                self.checks = output.iter().find_map(|text| checks(text)).or(self.checks);
                return;
            }
            PrCommand::Create => false,
            PrCommand::View => output.iter().any(|text| CLOSED_STATE.is_match(text)),
            PrCommand::Close => !is_error,
        };
        let named = output.iter().rev().find_map(|text| {
            let found = PULL_REQUEST.captures_iter(text).last()?;
            let number = found[1].parse().ok()?;
            let url = found[0].to_owned();
            Some(PullRequest { number, url })
        });
        if closes
            && named
                .as_ref()
                .is_none_or(|p| self.created == Some(p.label()))
        {
            self.created = None;
        }
        match (command, named) {
            (PrCommand::Create, Some(pull_request)) => {
                (self.created, self.checks) = (Some(pull_request.label()), None);
                self.latest = Some(pull_request);
            }
            (PrCommand::View, Some(pull_request)) => self.latest = Some(pull_request),
            _ => {}
        }
    }
}

/// Reads `gh pr checks` output, whose rows are tab separated like
/// `build\tpass\t1m\t<url>`. Any failure fails, then any pending is pending.
fn checks(text: &str) -> Option<Checks> {
    let states: Vec<&str> = text
        .lines()
        .filter_map(|line| Some(line.split('\t').nth(1)?.trim()))
        .collect();
    let verdicts = [
        ("fail", Checks::Failing),
        ("pending", Checks::Pending),
        ("pass", Checks::Passing),
    ];
    let found = verdicts.into_iter().find(|(s, _)| states.contains(s));
    found.map(|(_, checks)| checks)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CREATED: &str = "Creating pull request\nhttps://github.com/acme/app/pull/7\n";

    #[test]
    fn label_names_the_host_by_url_shape() {
        let labels = [
            "https://github.com/acme/app/pull/7",
            "https://git.acme.dev/acme/app/pull/7",
            "https://gitlab.com/acme/app/-/issues/7",
            "https://git.acme.dev/acme/app/-/merge_requests/7",
            "https://code.acme.dev/acme/app/changes/7",
        ]
        .map(|url| {
            PullRequest {
                number: 7,
                url: url.into(),
            }
            .label()
        });

        assert_eq!(
            labels,
            ["GH #7", "GH #7", "GL !7", "GL !7", "code.acme.dev #7"]
        );
    }

    #[test]
    fn of_reads_the_working_command() {
        let commands = [
            "cd app && gh pr create --fill",
            "GH_TOKEN=x glab mr view 7",
            "gh pr merge 7 --squash",
            "gh pr checks",
            "gh pr list",
        ];
        let (create, view, close, checks) = (
            PrCommand::Create,
            PrCommand::View,
            PrCommand::Close,
            PrCommand::Checks,
        );

        assert_eq!(
            commands.map(PrCommand::of),
            [Some(create), Some(view), Some(close), Some(checks), None]
        );
    }

    #[test]
    fn settle_keeps_a_created_pull_request_until_the_session_closes_it() {
        let other = "https://github.com/acme/app/pull/9";
        let after = |command, is_error, output: &str| {
            let mut state = PrState::default();
            state.settle(PrCommand::Create, false, &[CREATED.into()]);
            state.settle(command, is_error, &["ok".into(), output.into()]);
            let ready = state.ready().map(|r| r.detail());
            (ready, state.latest().map(|p| p.number))
        };
        let ready = |checks: &str| Some(format!("GH #7 ready for review{checks}"));
        let checked = "build\tpass\t1m\nlint\tpending\t0\n";

        assert_eq!(
            after(PrCommand::Checks, false, checked),
            (ready(", checks pending"), Some(7))
        );
        assert_eq!(after(PrCommand::Close, false, "Merged"), (None, Some(7)));
        assert_eq!(
            after(PrCommand::View, false, "state:\tMERGED"),
            (None, Some(7))
        );
        assert_eq!(after(PrCommand::Close, false, other), (ready(""), Some(7)));
        assert_eq!(after(PrCommand::Close, true, ""), (ready(""), Some(7)));
        assert_eq!(after(PrCommand::View, false, other), (ready(""), Some(9)));
    }

    #[test]
    fn link_creates_and_keeps_the_checks() {
        let mut state = PrState::default();
        state.settle(PrCommand::Checks, false, &["build\tfail\t1m".into()]);
        let url = "https://gitlab.com/acme/app/-/merge_requests/3".into();
        state.link(PullRequest { number: 3, url });

        assert_eq!(
            state.ready().map(|r| r.detail()),
            Some("GL !3 ready for review, checks failing".into())
        );
    }
}
