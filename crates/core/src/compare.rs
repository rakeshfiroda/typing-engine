//! Classifies one passage word against one typed word.

use crate::profile::ErrorRules;
use crate::token::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pair {
    Exact,
    Case,
    Punctuation,
    CaseAndPunctuation,
    LetterSwap,
    Incomplete,
    Spelling,
    Different,
}

impl Pair {
    pub fn classify(expected: &Token, typed: &Token) -> Self {
        if expected.text == typed.text {
            return Self::Exact;
        }
        if expected.is_punctuation() || typed.is_punctuation() {
            return if expected.is_punctuation() && typed.is_punctuation() {
                Self::Punctuation
            } else {
                Self::Different
            };
        }
        if expected.core_lower == typed.core_lower {
            return match (expected.core != typed.core, expected.lower != typed.lower) {
                (true, true) => Self::CaseAndPunctuation,
                (true, false) => Self::Case,
                (false, _) => Self::Punctuation,
            };
        }
        let (a, b) = (&expected.letters[..], &typed.letters[..]);
        if is_letter_swap(a, b) {
            Self::LetterSwap
        } else if a.starts_with(b) {
            Self::Incomplete
        } else if is_similar(a, b) {
            Self::Spelling
        } else {
            Self::Different
        }
    }

    /// Same word apart from case and punctuation.
    pub fn same_word(self) -> bool {
        matches!(
            self,
            Self::Exact | Self::Case | Self::Punctuation | Self::CaseAndPunctuation
        )
    }

    /// Cost in half-mistakes. One word never costs more than one mistake.
    pub fn units(self, rules: &ErrorRules) -> u32 {
        match self {
            Self::Exact => 0,
            Self::Case => rules.case.units(),
            Self::Punctuation => rules.punctuation.units(),
            Self::CaseAndPunctuation => (rules.case.units() + rules.punctuation.units()).min(2),
            Self::LetterSwap => rules.letter_swap.units(),
            Self::Incomplete => rules.incomplete.units(),
            Self::Spelling => rules.spelling.units(),
            Self::Different => rules.substitution.units(),
        }
    }

    /// Breaks ties between equally priced alignments: lower is a closer word.
    pub fn distance(self) -> u64 {
        match self {
            Self::Exact => 0,
            Self::Case | Self::Punctuation | Self::CaseAndPunctuation => 1,
            Self::LetterSwap | Self::Incomplete | Self::Spelling => 2,
            Self::Different => 3,
        }
    }
}

fn is_letter_swap(a: &[char], b: &[char]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let Some(i) = a.iter().zip(b).position(|(x, y)| x != y) else {
        return false;
    };
    i + 1 < a.len() && a[i] == b[i + 1] && a[i + 1] == b[i] && a[i + 2..] == b[i + 2..]
}

/// At most half of the longer word needs editing.
fn is_similar(a: &[char], b: &[char]) -> bool {
    let limit = a.len().max(b.len()) / 2;
    if a.len().abs_diff(b.len()) > limit {
        return false;
    }
    // Every edit fixes at most one letter of `b` that `a` lacks.
    if b.iter().filter(|c| !a.contains(c)).count() > limit {
        return false;
    }
    edit_distance(a, b) <= limit
}

fn edit_distance(a: &[char], b: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(x != y))
                .min(above + 1)
                .min(row[j] + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}
