//! The pixel office, drawn by `--snapshot --picture` for a synthetic office and
//! compared with the pictures saved under `tests/pictures`.

mod common;

use common::{assert_picture, office, office_picture};

#[test]
fn classic_office_matches_the_saved_picture() {
    let picture = office_picture(&office(), &[]);

    assert_picture("classic", "plain", &picture);
}
