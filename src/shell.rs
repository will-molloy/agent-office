//! Splits shell commands into words, without running or expanding them.

/// Commands that only set up the environment for the real command.
const SETUP: &[&str] = &["cd", "pushd", "export", "set", "source", "."];

/// Prefixes that wrap another command.
const WRAPPERS: &[&str] = &["sudo", "env", "time", "nice", "command"];

/// Splits a command line on every `&`, `|`, `;` and newline, then into words.
///
/// Leading `NAME=value` assignments and wrappers such as `sudo` are dropped,
/// so each segment starts with the program it runs. Quotes are not parsed.
pub fn segments(command: &str) -> Vec<Vec<&str>> {
    command
        .split(['\n', ';', '|', '&'])
        .map(|segment| {
            segment
                .split_whitespace()
                .skip_while(|w| is_assignment(w) || WRAPPERS.contains(w))
                .collect::<Vec<_>>()
        })
        .filter(|words| !words.is_empty())
        .collect()
}

/// The segments that do the work, skipping `cd` and other setup, or every
/// segment when all are setup.
pub fn work_segments(command: &str) -> Vec<Vec<&str>> {
    let all = segments(command);
    let work: Vec<_> = all
        .iter()
        .filter(|words| !SETUP.contains(&words[0]))
        .cloned()
        .collect();
    if work.is_empty() { all } else { work }
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The last component of a path, accepting `/` and `\` separators.
pub fn file_name(path: &str) -> &str {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_splits_on_operators_and_drops_assignments_and_wrappers() {
        assert_eq!(
            segments("cd app && RUST_LOG=debug sudo cargo build | tee log; echo done"),
            [
                vec!["cd", "app"],
                vec!["cargo", "build"],
                vec!["tee", "log"],
                vec!["echo", "done"],
            ]
        );
    }

    #[test]
    fn work_segments_skips_setup_unless_nothing_else_is_left() {
        assert_eq!(
            work_segments("cd app && export A=1 && npm test"),
            [["npm", "test"]]
        );
        assert_eq!(work_segments("cd app"), [["cd", "app"]]);
    }

    #[test]
    fn file_name_handles_both_separators() {
        assert_eq!(file_name("/home/dev/app/src/main.rs"), "main.rs");
        assert_eq!(file_name(r"C:\dev\app\lib.rs"), "lib.rs");
        assert_eq!(file_name("src/"), "src");
        assert_eq!(file_name("plain"), "plain");
    }
}
