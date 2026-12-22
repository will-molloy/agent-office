//! Reads the new lines of a growing file.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

/// How much of an existing transcript to read when it is first seen.
pub const BACKLOG_BYTES: u64 = 1024 * 1024;

/// Lines read from the start of a transcript to find when it began.
const HEAD_LINES: usize = 64;

/// The read position in one file.
#[derive(Debug)]
pub struct Tail {
    offset: u64,
    partial: Vec<u8>,

    /// Drop the first line read, because the start offset fell mid-line.
    skip_first: bool,
}

impl Tail {
    /// Starts at most `backlog` bytes before the end of the file.
    pub fn new(path: &Path, backlog: u64) -> Tail {
        let len = std::fs::metadata(path).map_or(0, |m| m.len());
        let offset = len.saturating_sub(backlog);
        Tail {
            offset,
            partial: Vec::new(),
            skip_first: offset > 0,
        }
    }

    /// Returns the complete, non-empty lines appended since the last read.
    ///
    /// A trailing line without a newline is held until it is complete. If the
    /// file shrank, reading restarts from the beginning.
    pub fn read_new(&mut self, path: &Path) -> io::Result<Vec<String>> {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        if len < self.offset {
            *self = Tail {
                offset: 0,
                partial: Vec::new(),
                skip_first: false,
            };
        }
        if len == self.offset {
            return Ok(Vec::new());
        }
        file.seek(SeekFrom::Start(self.offset))?;
        let mut bytes = Vec::new();
        file.take(len - self.offset).read_to_end(&mut bytes)?;
        self.offset += bytes.len() as u64;

        self.partial.extend_from_slice(&bytes);
        let Some(last_newline) = self.partial.iter().rposition(|b| *b == b'\n') else {
            return Ok(Vec::new());
        };
        let rest = self.partial.split_off(last_newline + 1);
        let complete = std::mem::replace(&mut self.partial, rest);
        let lines = complete
            .split(|b| *b == b'\n')
            .filter(|l| !l.is_empty())
            .skip(usize::from(std::mem::take(&mut self.skip_first)))
            .map(|l| String::from_utf8_lossy(l).into_owned())
            .collect();
        Ok(lines)
    }
}

/// The first lines of a file, up to the first that is not UTF-8.
pub fn head(path: &Path) -> Vec<String> {
    let Ok(file) = File::open(path) else {
        return Vec::new();
    };
    BufReader::new(file)
        .lines()
        .take(HEAD_LINES)
        .map_while(Result::ok)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::PathBuf;

    use super::*;
    use crate::test_utils::temp_dir;

    fn file(test: &str, text: &str) -> PathBuf {
        let path = temp_dir(test).join("t.jsonl");
        std::fs::write(&path, text).unwrap();
        path
    }

    fn append(path: &Path, text: &str) {
        let mut file = File::options().append(true).open(path).unwrap();
        file.write_all(text.as_bytes()).unwrap();
    }

    #[test]
    fn read_new_returns_only_complete_new_lines() {
        let path = file("tail-grow", "one\n\ntw");
        let mut tail = Tail::new(&path, BACKLOG_BYTES);

        assert_eq!(tail.read_new(&path).unwrap(), ["one"]);
        append(&path, "o\nthree\n");
        assert_eq!(tail.read_new(&path).unwrap(), ["two", "three"]);
        assert_eq!(tail.read_new(&path).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn new_skips_the_cut_line_of_a_large_backlog() {
        let path = file("tail-big", "aaaaaaaaaa\nbbb\nccc\n");
        let mut tail = Tail::new(&path, 10);

        assert_eq!(tail.read_new(&path).unwrap(), ["bbb", "ccc"]);
    }

    #[test]
    fn read_new_restarts_after_truncation() {
        let path = file("tail-shrink", "old line one\nold line two\n");
        let mut tail = Tail::new(&path, 10);
        tail.read_new(&path).unwrap();
        std::fs::write(&path, "new\n").unwrap();

        assert_eq!(tail.read_new(&path).unwrap(), ["new"]);
    }
}
