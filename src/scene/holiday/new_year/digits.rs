//! A three by five pixel font for the digits.

/// The rows of each digit, three bits a row, leftmost bit first.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [6, 1, 2, 4, 7],
    [6, 1, 2, 1, 6],
    [5, 5, 7, 1, 1],
    [7, 4, 6, 1, 6],
    [3, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 6],
];

/// The lit pixels of `number`, as `(column, row)` from its top-left corner,
/// with a pixel of space between digits.
pub fn pixels(number: u16) -> Vec<(i32, i32)> {
    let text = number.to_string();
    let mut out = Vec::new();
    for (i, c) in text.chars().enumerate() {
        let rows = DIGITS[c.to_digit(10).expect("a digit") as usize];
        for (row, bits) in rows.into_iter().enumerate() {
            for col in 0..3 {
                if bits >> (2 - col) & 1 == 1 {
                    out.push((i as i32 * 4 + col, row as i32));
                }
            }
        }
    }
    out
}

/// How many pixels wide `number` is.
pub fn width(number: u16) -> i32 {
    number.to_string().len() as i32 * 4 - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_year_is_four_digits_wide_with_gaps() {
        assert_eq!(width(2027), 15);
        assert_eq!(
            pixels(7),
            [(0, 0), (1, 0), (2, 0), (2, 1), (1, 2), (1, 3), (1, 4)]
        );
    }
}
