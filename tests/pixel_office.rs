//! The pixel office, drawn by `--snapshot --screenshot` for a synthetic office and
//! compared with the screenshots saved under `tests/screenshots`.

mod common;

use common::{assert_screenshot, office, office_screenshot};

#[test]
fn classic_office_matches_the_saved_screenshot() {
    let screenshot = office_screenshot(&office(), &[]);

    assert_screenshot("classic", "plain", &screenshot);
}
