//! Shortens text for display.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Characters a cut can fall after, so it lands at the end of a word.
const BREAKS: &[char] = &[' ', '-', '_', '/', '.', ':', ','];

/// Display width in terminal columns.
pub fn width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// Fits `text` into `columns` terminal columns.
///
/// Text that fits is returned unchanged. Longer text is cut, preferably at a
/// word boundary, and ends in `…`. A wide character is never split.
pub fn fit(text: &str, columns: usize) -> String {
    if width(text) <= columns {
        return text.to_owned();
    }
    let Some(budget) = columns.checked_sub(1) else {
        return String::new();
    };
    let mut kept = String::new();
    let mut used = 0;
    for c in text.chars() {
        used += c.width().unwrap_or(0);
        if used > budget {
            break;
        }
        kept.push(c);
    }

    let at_boundary = text[kept.len()..].starts_with(BREAKS);
    if !at_boundary
        && let Some(cut) = kept.rfind(BREAKS)
        && width(&kept[..cut]) * 2 >= budget
    {
        kept.truncate(cut);
    }
    format!("{}…", kept.trim_end_matches(BREAKS))
}

/// The first line of `text` without control characters, trimmed and cut to
/// `max` characters, ending in `…` when cut.
pub fn truncate(text: &str, max: usize) -> String {
    let line: String = text
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let line = line.trim();
    if line.chars().count() <= max {
        return line.to_owned();
    }
    let kept: String = line.chars().take(max.saturating_sub(1)).collect();
    format!("{kept}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_keeps_text_that_fits() {
        assert_eq!(fit("api-repo", 8), "api-repo");
    }

    #[test]
    fn fit_cuts_at_a_word_boundary() {
        assert_eq!(fit("Map the sidebar layout", 18), "Map the sidebar…");
    }

    #[test]
    fn fit_cuts_mid_word_when_the_last_boundary_is_too_early() {
        assert_eq!(fit("bank-reconciliation", 12), "bank-reconc…");
    }

    #[test]
    fn fit_never_splits_a_wide_character() {
        assert_eq!(fit("🧪🧪🧪", 4), "🧪…");
    }

    #[test]
    fn fit_handles_tiny_widths() {
        assert_eq!(fit("abc", 1), "…");
        assert_eq!(fit("abc", 0), "");
    }

    #[test]
    fn truncate_keeps_the_first_line_without_control_characters() {
        assert_eq!(truncate("first\nsecond", 24), "first");
        assert_eq!(
            truncate(" Bell\u{7} and \u{1b}[31mred ", 40),
            "Bell and [31mred"
        );
        assert_eq!(truncate("abcdef", 4), "abc…");
    }
}
