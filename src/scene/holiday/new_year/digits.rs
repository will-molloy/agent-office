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

/// How many pixels tall a digit is.
pub const HEIGHT: i32 = 5;

/// How many pixels wide `digits` is, with a pixel of space between digits.
pub fn width(digits: &str) -> i32 {
    digits.len() as i32 * 4 - 1
}

/// The lit pixels of `digits`, as `(column, row)` from the top-left corner.
/// Anything that is not a digit is left blank.
pub fn pixels(digits: &str) -> Vec<(i32, i32)> {
    let mut lit = Vec::new();
    for (i, c) in digits.chars().enumerate() {
        let Some(d) = c.to_digit(10) else { continue };
        for (row, bits) in DIGITS[d as usize].into_iter().enumerate() {
            for col in 0..3 {
                if bits >> (2 - col) & 1 == 1 {
                    lit.push((i as i32 * 4 + col, row as i32));
                }
            }
        }
    }
    lit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_digits_are_seven_pixels_wide_with_a_gap() {
        assert_eq!(width("27"), 7);
        assert_eq!(
            pixels("7"),
            [(0, 0), (1, 0), (2, 0), (2, 1), (1, 2), (1, 3), (1, 4)]
        );
        assert_eq!(pixels("17").iter().filter(|p| p.0 >= 4).count(), 7);
    }
}
