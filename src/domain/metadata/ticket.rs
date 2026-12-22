//! Ticket keys, such as `ABC-123`, found in git branch names and folder
//! names, and the template that links them.

use regex_lite::Regex;

/// The default pattern, matched case-insensitively.
const DEFAULT_PATTERN: &str = r"(?i)[A-Z][A-Z0-9]+-\d+";

/// A compiled ticket pattern.
#[derive(Clone, Debug)]
pub struct TicketPattern(Regex);

impl TicketPattern {
    /// Compiles a custom pattern, used exactly as given. The error leaves the
    /// pattern out.
    pub fn new(pattern: &str) -> Result<TicketPattern, String> {
        Regex::new(pattern)
            .map(TicketPattern)
            .map_err(|_| "the ticket pattern is not a valid regular expression".to_owned())
    }

    /// The first ticket key in `text`, upper-cased.
    pub fn find(&self, text: &str) -> Option<String> {
        self.0.find(text).map(|m| m.as_str().to_uppercase())
    }
}

impl Default for TicketPattern {
    fn default() -> Self {
        TicketPattern(Regex::new(DEFAULT_PATTERN).expect("the default pattern is valid"))
    }
}

/// A ticket URL template such as `https://tracker.example.com/browse/{key}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketUrl(String);

impl TicketUrl {
    pub fn new(template: &str) -> Result<TicketUrl, String> {
        let web = template.starts_with("https://") || template.starts_with("http://");
        match web && template.contains("{key}") {
            true => Ok(TicketUrl(template.to_owned())),
            false => {
                Err("the ticket URL must start with http:// or https:// and contain {key}".into())
            }
        }
    }

    /// The URL for a ticket key, with every character other than letters,
    /// digits, `-`, `_` and `.` percent-encoded.
    pub fn url(&self, key: &str) -> String {
        let encoded: String = key
            .bytes()
            .map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    char::from(b).into()
                }
                _ => format!("%{b:02X}"),
            })
            .collect();
        self.0.replace("{key}", &encoded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_fills_in_the_encoded_key() {
        let template = TicketUrl::new("https://tracker.example.com/browse/{key}").unwrap();

        assert_eq!(
            ["ABC-12", "A&B"].map(|key| template.url(key)),
            [
                "https://tracker.example.com/browse/ABC-12",
                "https://tracker.example.com/browse/A%26B"
            ]
        );
    }

    #[test]
    fn ticket_url_needs_a_web_address_with_a_key() {
        let error = "the ticket URL must start with http:// or https:// and contain {key}";
        let templates = ["https://tracker.example.com/browse", "ftp://{key}"];

        assert_eq!(
            templates.map(|t| TicketUrl::new(t).err()),
            [Some(error.into()), Some(error.into())]
        );
    }

    #[test]
    fn find_reads_keys_in_any_case_or_with_a_custom_pattern() {
        let pattern = TicketPattern::default();
        let custom = TicketPattern::new(r"#\d+").unwrap();

        assert_eq!(
            ["feat/abc-123-health", "XY2-7", "main"].map(|text| pattern.find(text)),
            [Some("ABC-123".into()), Some("XY2-7".into()), None]
        );
        assert_eq!(custom.find("fix-#42-crash"), Some("#42".into()));
        assert_eq!(
            TicketPattern::new("(unclosed").err(),
            Some("the ticket pattern is not a valid regular expression".into())
        );
    }
}
