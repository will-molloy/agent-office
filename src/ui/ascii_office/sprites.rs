//! Agent sprites as data, drawn with block and box-drawing characters.
//!
//! Each animation has a few frames. Every frame is `ROWS` rows of exactly
//! `WIDTH` columns, which a test checks, so sprites line up in a room.

use chrono::{DateTime, Utc};

use crate::domain::presence::{Presence, Status};
use crate::domain::room::Department;

/// Columns of every sprite row.
pub const WIDTH: usize = 9;

/// Rows of every sprite.
pub const ROWS: usize = 3;

/// Seconds each frame shows, matching the main loop's redraw.
const STEP_SECS: i64 = 2;

/// The row and columns that hold the face, drawn alone when a room is too
/// small for whole sprites.
const FACE_ROW: usize = 1;
const FACE_COLS: std::ops::Range<usize> = 0..4;

type Frame = [&'static str; ROWS];

/// What an agent's sprite is doing, which picks its frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animation {
    Reading,
    Sketching,
    Typing,
    Testing,
    Reviewing,
    Snoozing,
    Sipping,
}

impl Animation {
    /// What an agent at `presence` is doing, or `None` once it has gone home.
    pub fn of(presence: &Presence) -> Option<Animation> {
        match *presence {
            Presence::Desk {
                status: Status::Idle(_),
                ..
            } => Some(Animation::Snoozing),
            Presence::Desk {
                room,
                status: Status::Active,
                ..
            } => Some(match room {
                Department::Research => Animation::Reading,
                Department::Design => Animation::Sketching,
                Department::Dev => Animation::Typing,
                Department::Test => Animation::Testing,
                Department::Review => Animation::Reviewing,
            }),
            Presence::IdleRoom { .. } => Some(Animation::Sipping),
            Presence::Home { .. } => None,
        }
    }

    /// The frame shown at `step`, wrapping around.
    pub fn frame(self, step: usize) -> &'static Frame {
        let frames = self.frames();
        &frames[step % frames.len()]
    }

    /// The face of the frame shown at `step`, `FACE_COLS.len()` columns wide.
    pub fn face(self, step: usize) -> String {
        let row = self.frame(step)[FACE_ROW];
        row.chars()
            .skip(FACE_COLS.start)
            .take(FACE_COLS.len())
            .collect()
    }

    #[rustfmt::skip]
    fn frames(self) -> &'static [Frame] {
        match self {
            Animation::Reading => &[
                ["▄▀▀▄     ",
                 "█o █ ┌┬┐ ",
                 "▐██▌▄│││ "],
                ["▄▀▀▄     ",
                 "█ o█ ┌┬┐ ",
                 "▐██▌▄│││ "],
                ["▄▀▀▄     ",
                 "█o █ ┌┬┐ ",
                 "▐██▌▄│││ "],
                ["▄▀▀▄     ",
                 "█oo█ ┌─┐ ",
                 "▐██▌▀│ │ "],
            ],
            Animation::Sketching => &[
                ["▄▀▀▄ ┌──┐",
                 "█oo█ │  │",
                 "▐██▙▖└──┘"],
                ["▄▀▀▄ ┌──┐",
                 "█oo█ │╱ │",
                 "▐██▛▘└──┘"],
                ["▄▀▀▄ ┌──┐",
                 "█oo█ │╱╲│",
                 "▐██▙▖└──┘"],
                ["▄▀▀▄ ┌──┐",
                 "█^^█ │╱╲│",
                 "▐██▌ └──┘"],
            ],
            Animation::Typing => &[
                ["▄▀▀▄ ┌──┐",
                 "█oo█ │▄ │",
                 "▐██▙▄└──┘"],
                ["▄▀▀▄ ┌──┐",
                 "█oo█ │▄▄│",
                 "▐██▛▀└──┘"],
                ["▄▀▀▄ ┌──┐",
                 "█--█ │▀▄│",
                 "▐██▙▄└──┘"],
                ["▄▀▀▄ ┌──┐",
                 "█oo█ │▄▀│",
                 "▐██▛▀└──┘"],
            ],
            Animation::Testing => &[
                ["▄▀▀▄  .  ",
                 "█oo█ │ │ ",
                 "▐██▌▄│▓│ "],
                ["▄▀▀▄   o ",
                 "█oo█ │.│ ",
                 "▐██▌▄│▓│ "],
                ["▄▀▀▄  o  ",
                 "█OO█ │o│ ",
                 "▐██▌▄│▓│ "],
                ["▄▀▀▄ .  .",
                 "█oo█ │ │ ",
                 "▐██▌▄│▒│ "],
            ],
            Animation::Reviewing => &[
                ["▄▀▀▄     ",
                 "█o █ ▐=▌ ",
                 "▐██▌▄▐=▌ "],
                ["▄▀▀▄     ",
                 "█oo█ ▐=▌ ",
                 "▐██▌▄▐=▌ "],
                ["▄▀▀▄     ",
                 "█ o█ ▐=▌ ",
                 "▐██▌▄▐=▌ "],
                ["▄▀▀▄   ✓ ",
                 "█oo█ ▐=▌ ",
                 "▐██▌▄▐=▌ "],
            ],
            Animation::Snoozing => &[
                ["▄▀▀▄     ",
                 "█--█     ",
                 "▐██▌ z   "],
                ["▄▀▀▄     ",
                 "█--█  z  ",
                 "▐██▌     "],
                ["▄▀▀▄   Z ",
                 "█--█     ",
                 "▐██▌ z   "],
                ["▄▀▀▄    Z",
                 "█--█  z  ",
                 "▐██▌     "],
            ],
            Animation::Sipping => &[
                ["▄▀▀▄  ~  ",
                 "█--█   ~ ",
                 "▐██▌ ▀█▀ "],
                ["▄▀▀▄   ~ ",
                 "█--█  ~  ",
                 "▐██▌ ▀█▀ "],
                ["▄▀▀▄     ",
                 "█--█▀█▀  ",
                 "▐██▙     "],
                ["▄▀▀▄  ~  ",
                 "█^^█  ~  ",
                 "▐██▌ ▀█▀ "],
            ],
        }
    }
}

/// The step at `now`, which advances once every `STEP_SECS`.
pub fn step(now: DateTime<Utc>) -> usize {
    now.timestamp().div_euclid(STEP_SECS) as usize
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::test_utils::at;
    use crate::text;

    const ALL: [Animation; 7] = [
        Animation::Reading,
        Animation::Sketching,
        Animation::Typing,
        Animation::Testing,
        Animation::Reviewing,
        Animation::Snoozing,
        Animation::Sipping,
    ];

    #[test]
    fn frames_are_all_the_same_size_with_a_face() {
        for animation in ALL {
            for (step, frame) in animation.frames().iter().enumerate() {
                for row in frame {
                    assert_eq!(text::width(row), WIDTH, "{animation:?} {row:?}");
                }
                assert_eq!(text::width(&animation.face(step)), FACE_COLS.len());
            }
        }
    }

    #[test]
    fn pose_follows_the_department_then_idles() {
        let desk = |status| Presence::Desk {
            room: Department::Test,
            status,
            attention: None,
        };
        let idle = Duration::from_secs(5);
        let presences = [
            desk(Status::Active),
            desk(Status::Idle(idle)),
            Presence::IdleRoom {
                idle,
                attention: None,
            },
        ];

        assert_eq!(
            presences.each_ref().map(Animation::of),
            [
                Some(Animation::Testing),
                Some(Animation::Snoozing),
                Some(Animation::Sipping)
            ]
        );
    }

    #[test]
    fn step_advances_every_two_seconds_and_frames_wrap() {
        assert_eq!(step(at("10:00:01")) + 1, step(at("10:00:02")));
        assert_eq!(Animation::Typing.frame(4), Animation::Typing.frame(0));
        assert_eq!(Animation::Typing.face(2), "█--█");
    }
}
