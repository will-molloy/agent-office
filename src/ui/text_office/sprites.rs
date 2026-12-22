//! Agent sprites as data, drawn with block and box-drawing characters.
//!
//! Each pose has a few frames. Every frame is `ROWS` rows of exactly
//! `WIDTH` columns, which a test checks, so sprites line up in a room.

use chrono::{DateTime, Utc};

use crate::domain::presence::{Presence, Status};
use crate::domain::room::Department;

/// Columns of every sprite row.
pub const WIDTH: usize = 9;

/// Rows of every sprite.
pub const ROWS: usize = 3;

/// Seconds each frame shows, matching the main loop's redraw.
const BEAT_SECS: i64 = 2;

/// The row and columns that hold the face, drawn alone when a room is too
/// small for whole sprites.
const FACE_ROW: usize = 1;
const FACE_COLS: std::ops::Range<usize> = 0..4;

type Frame = [&'static str; ROWS];

/// What an agent's sprite is doing, which picks its frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Reading,
    Sketching,
    Typing,
    Testing,
    Reviewing,
    Snoozing,
    Sipping,
}

impl Pose {
    /// What an agent at `presence` is doing, or `None` once it has gone home.
    pub fn of(presence: &Presence) -> Option<Pose> {
        match *presence {
            Presence::Desk {
                status: Status::Idle(_),
                ..
            } => Some(Pose::Snoozing),
            Presence::Desk {
                room,
                status: Status::Active,
                ..
            } => Some(match room {
                Department::Research => Pose::Reading,
                Department::Design => Pose::Sketching,
                Department::Dev => Pose::Typing,
                Department::Test => Pose::Testing,
                Department::Review => Pose::Reviewing,
            }),
            Presence::IdleRoom { .. } => Some(Pose::Sipping),
            Presence::Home { .. } => None,
        }
    }

    /// The frame shown at `beat`, wrapping around.
    pub fn frame(self, beat: usize) -> &'static Frame {
        let frames = self.frames();
        &frames[beat % frames.len()]
    }

    /// The face of the frame shown at `beat`, `FACE_COLS.len()` columns wide.
    pub fn face(self, beat: usize) -> String {
        let row = self.frame(beat)[FACE_ROW];
        row.chars()
            .skip(FACE_COLS.start)
            .take(FACE_COLS.len())
            .collect()
    }

    #[rustfmt::skip]
    fn frames(self) -> &'static [Frame] {
        match self {
            Pose::Reading => &[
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
            Pose::Sketching => &[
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
            Pose::Typing => &[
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
            Pose::Testing => &[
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
            Pose::Reviewing => &[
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
            Pose::Snoozing => &[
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
            Pose::Sipping => &[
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

/// The beat at `now`, which steps once every `BEAT_SECS`.
pub fn beat(now: DateTime<Utc>) -> usize {
    now.timestamp().div_euclid(BEAT_SECS) as usize
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::test_utils::at;
    use crate::text;

    const ALL: [Pose; 7] = [
        Pose::Reading,
        Pose::Sketching,
        Pose::Typing,
        Pose::Testing,
        Pose::Reviewing,
        Pose::Snoozing,
        Pose::Sipping,
    ];

    #[test]
    fn frames_are_all_the_same_size_with_a_face() {
        for pose in ALL {
            for (beat, frame) in pose.frames().iter().enumerate() {
                for row in frame {
                    assert_eq!(text::width(row), WIDTH, "{pose:?} {row:?}");
                }
                assert_eq!(text::width(&pose.face(beat)), FACE_COLS.len());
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
            presences.each_ref().map(Pose::of),
            [
                Some(Pose::Testing),
                Some(Pose::Snoozing),
                Some(Pose::Sipping)
            ]
        );
    }

    #[test]
    fn beat_steps_every_two_seconds_and_frames_wrap() {
        assert_eq!(beat(at("10:00:01")) + 1, beat(at("10:00:02")));
        assert_eq!(Pose::Typing.frame(4), Pose::Typing.frame(0));
        assert_eq!(Pose::Typing.face(2), "█--█");
    }
}
