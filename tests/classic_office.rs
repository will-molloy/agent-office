//! The pixel office in the classic theme, drawn by `--snapshot --picture` for
//! a synthetic office and compared with the pictures saved under
//! `tests/pictures/classic`.

mod common;

use common::{assert_picture, office, office_picture};

#[test]
fn plain_office_matches_the_saved_picture() {
    let picture = office_picture(&office(), &[]);

    assert_picture("classic", "plain", &picture);
}
