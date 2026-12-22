//! Opens a link the person picked in their default browser.
//!
//! This is the only action the app takes. Only a `SafeUrl` can be opened,
//! and it goes to the OS opener as a single argument, never through a shell.

use std::io;
use std::process::{Command, Stdio};

/// Longest URL that is opened.
const MAX_URL: usize = 2048;

/// A plain `http` or `https` URL that is safe to hand to the opener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeUrl(String);

impl SafeUrl {
    /// `url` when it is a web address of at most `MAX_URL` printable ASCII
    /// characters, without the quote, angle-bracket, caret, pipe, backtick
    /// and backslash characters that command interpreters treat specially,
    /// and with every `%` starting a percent-encoded byte.
    pub fn parse(url: &str) -> Option<SafeUrl> {
        let web = url.starts_with("https://") || url.starts_with("http://");
        let bytes = url.as_bytes();
        let hex = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_hexdigit);
        let clean = bytes.iter().enumerate().all(|(i, b)| match b {
            b'%' => hex(i + 1) && hex(i + 2),
            b'"' | b'\'' | b'<' | b'>' | b'^' | b'|' | b'`' | b'\\' => false,
            b => b.is_ascii_graphic(),
        });
        (web && clean && url.len() <= MAX_URL).then(|| SafeUrl(url.to_owned()))
    }
}

/// Opens `url` with the OS opener, without waiting for the browser.
pub fn open(url: &SafeUrl) -> io::Result<()> {
    let mut child = opener()
        .arg(&url.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(target_os = "macos")]
fn opener() -> Command {
    Command::new("open")
}

/// `rundll32` hands the URL to the default browser without going through
/// `cmd`, which would interpret `&` in it.
#[cfg(target_os = "windows")]
fn opener() -> Command {
    let mut command = Command::new("rundll32");
    command.arg("url.dll,FileProtocolHandler");
    command
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn opener() -> Command {
    Command::new("xdg-open")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_takes_plain_web_links_only() {
        let urls = [
            "https://github.com/example/app/pull/7",
            "http://tracker.example.com/browse/ABC-1?x=1&y=2",
            "https://tracker.example.com/browse/A%26B",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "https://example.com/a b",
            "https://example.com/\"&calc",
            "https://example.com/a|b",
            "https://example.com/a^b",
            "https://example.com/%zz",
            "https://example.com/\n",
            "-https://example.com",
        ];
        let long = format!("https://example.com/{}", "a".repeat(MAX_URL));

        assert_eq!(
            urls.map(|url| SafeUrl::parse(url).is_some()),
            [
                true, true, true, false, false, false, false, false, false, false, false, false
            ]
        );
        assert_eq!(SafeUrl::parse(&long), None);
    }
}
