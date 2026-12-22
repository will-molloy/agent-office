//! Short model names, such as `opus-5.5` for `claude-opus-5-5`.

const FAMILIES: &[&str] = &["opus", "sonnet", "haiku", "fable"];

/// Shortens a model id. Returns `None` for blanks and placeholders such as `<synthetic>`.
pub fn short(id: &str) -> Option<String> {
    let id = id.trim();
    if id.is_empty() || id.starts_with('<') {
        return None;
    }
    let id = id.split('[').next().unwrap_or(id);
    let id = id.strip_prefix("claude-").unwrap_or(id);
    let parts: Vec<&str> = id.split(['-', '.', '@']).collect();
    let version: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|p| (1..=2).contains(&p.len()) && p.chars().all(|c| c.is_ascii_digit()))
        .collect();
    Some(match parts.iter().find(|p| FAMILIES.contains(p)) {
        Some(family) if version.is_empty() => (*family).to_owned(),
        Some(family) => format!("{family}-{}", version.join(".")),
        None => crate::text::fit(id, 14),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_a_model_by_family_and_version() {
        let cases = [
            ("claude-opus-5-5", "opus-5.5"),
            ("claude-sonnet-4-5-20250929", "sonnet-4.5"),
            ("claude-haiku-4-5[1m]", "haiku-4.5"),
            ("claude-3-5-sonnet-20241022", "sonnet-3.5"),
            ("claude-fable", "fable"),
            ("some-other-model", "some-other…"),
        ];
        for (id, name) in cases {
            assert_eq!(short(id).as_deref(), Some(name), "{id}");
        }
    }

    #[test]
    fn short_skips_placeholders() {
        assert_eq!(short("<synthetic>"), None);
        assert_eq!(short(" "), None);
    }
}
