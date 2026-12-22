//! Token usage: how full an agent's context is, and how much it has written.
//!
//! An assistant response spans several transcript lines that repeat its
//! message id and its usage so far, so each id's output counts once, at its
//! largest.

use std::collections::HashMap;

/// The token usage an assistant line reports for its response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usage {
    pub message_id: String,

    /// Input, cache creation and cache read tokens: how much context the response read.
    pub context: u64,
    pub output: u64,
}

/// The usage folded so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    totals: Totals,

    /// The output counted for each response, by message id.
    by_message: HashMap<String, u64>,
}

/// The latest response's context and the output of every response.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub context: u64,
    pub output: u64,
}

impl Tokens {
    pub fn add(&mut self, usage: Usage) {
        self.totals.context = usage.context;
        let counted = self.by_message.entry(usage.message_id).or_default();
        if usage.output > *counted {
            self.totals.output += usage.output - *counted;
            *counted = usage.output;
        }
    }

    pub fn totals(&self) -> Totals {
        self.totals
    }
}

/// A count in at most four characters, such as `850`, `1.2k`, `12k` or `1.2M`.
pub fn format(count: u64) -> String {
    if count < 1_000 {
        return count.to_string();
    }
    let (value, unit) = match count {
        ..999_500 => (count as f64 / 1e3, "k"),
        _ => (count as f64 / 1e6, "M"),
    };
    let number = match value < 9.95 {
        true => format!("{value:.1}"),
        false => format!("{value:.0}"),
    };
    format!("{}{unit}", number.trim_end_matches(".0"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_counts_each_response_once_at_its_largest_output() {
        let usage = |id: &str, context, output| {
            let message_id = id.to_owned();
            Usage {
                message_id,
                context,
                output,
            }
        };
        let mut tokens = Tokens::default();
        for step in [
            usage("m1", 100, 5),
            usage("m1", 100, 30),
            usage("m2", 150, 20),
        ] {
            tokens.add(step);
        }
        tokens.add(usage("m1", 120, 10));

        assert_eq!(
            tokens.totals(),
            Totals {
                context: 120,
                output: 50
            }
        );
    }

    #[test]
    fn format_keeps_four_characters() {
        let counts = [
            850, 1_000, 1_234, 9_940, 9_950, 999_499, 999_500, 1_200_000, 12_000_000,
        ];

        assert_eq!(
            counts.map(format),
            [
                "850", "1k", "1.2k", "9.9k", "10k", "999k", "1M", "1.2M", "12M"
            ]
        );
    }
}
