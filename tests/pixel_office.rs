//! The pixel office in every listed theme, drawn by `--snapshot --screenshot`
//! for a synthetic office and compared with the screenshots saved under
//! `tests/screenshots`.

mod common;

use std::thread;

use agent_office::scene::theme::THEMES;

#[test]
fn every_theme_matches_its_saved_screenshots() {
    // Each theme has its own thread, so one mismatch doesn't hide the others.
    thread::scope(|scope| {
        for theme in THEMES {
            scope.spawn(|| common::assert_office_screenshots(theme.name));
        }
    });
}
