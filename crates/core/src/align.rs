//! Lowest-penalty alignment of typed words to passage words.
//!
//! Dynamic programming over every pairing, so one early slip cannot cascade
//! and the result never depends on a look-ahead window. Costs are packed as
//! `half-mistakes << 32 | tie-break`, which makes the penalty strictly
//! dominant and prefers closer words among equally priced alignments.

use crate::compare::Pair;
use crate::profile::{ErrorRules, Script, Severity, Unfinished};
use crate::token::Token;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Most words fused into one, or pieces one word is broken into.
const MAX_PIECES: usize = 4;
const UNREACHABLE: u64 = u64::MAX / 2;

/// What happened at one point of the alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    /// Typed correctly.
    Correct,
    /// Case differs.
    Case,
    /// Punctuation differs.
    Punctuation,
    /// Case and punctuation both differ.
    CaseAndPunctuation,
    /// Neighbouring letters swapped.
    LetterSwap,
    /// Only the start was typed.
    Incomplete,
    /// Misspelt.
    Spelling,
    /// A different word.
    Substitution,
    /// Skipped passage word.
    Omission,
    /// Extra typed word.
    Addition,
    /// The neighbouring word typed again.
    Repetition,
    /// Words typed without the space between them.
    MissingSpace,
    /// A space inside a word.
    SplitWord,
    /// Neighbouring words swapped.
    WordSwap,
}

/// One aligned group of words, in order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Step {
    /// Classification.
    pub kind: StepKind,
    /// Index of the first passage word. When retyping, it restarts at 0.
    pub expected_index: usize,
    /// Passage words covered.
    pub expected: Vec<String>,
    /// Index of the first typed word.
    pub typed_index: usize,
    /// Typed words covered.
    pub typed: Vec<String>,
    /// Full mistakes charged.
    pub full: u32,
    /// Half mistakes charged.
    pub half: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Op {
    Pair,
    Omit,
    Add,
    Join2,
    Join3,
    Join4,
    Split2,
    Split3,
    Split4,
    Swap,
}

impl Op {
    const JOINS: [Self; 3] = [Self::Join2, Self::Join3, Self::Join4];
    const SPLITS: [Self; 3] = [Self::Split2, Self::Split3, Self::Split4];

    /// Passage words and typed words consumed.
    const fn span(self) -> (usize, usize) {
        match self {
            Self::Pair => (1, 1),
            Self::Omit => (1, 0),
            Self::Add => (0, 1),
            Self::Join2 => (2, 1),
            Self::Join3 => (3, 1),
            Self::Join4 => (4, 1),
            Self::Split2 => (1, 2),
            Self::Split3 => (1, 3),
            Self::Split4 => (1, 4),
            Self::Swap => (2, 2),
        }
    }
}

pub(crate) struct Alignment {
    pub steps: Vec<Step>,
    /// Passage words reached, counting repeats.
    pub reached: usize,
}

/// Word pairs classified once per distinct pair.
struct PairTable {
    expected_ids: Vec<usize>,
    typed_ids: Vec<usize>,
    width: usize,
    pairs: Vec<(Pair, Prefix)>,
}

/// Which word's letters begin the other's. Fused and broken words need this,
/// and it is rare, so it spares most cells the full check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Prefix {
    None,
    ExpectedBeginsTyped,
    TypedBeginsExpected,
}

impl Prefix {
    fn of(expected: &Token, typed: &Token) -> Self {
        let (e, t) = (&expected.letters, &typed.letters);
        if e.is_empty() || t.is_empty() || e.len() == t.len() {
            Self::None
        } else if t.starts_with(e) {
            Self::ExpectedBeginsTyped
        } else if e.starts_with(t) {
            Self::TypedBeginsExpected
        } else {
            Self::None
        }
    }
}

impl PairTable {
    fn new(expected: &[Token], typed: &[Token]) -> Self {
        let (expected_ids, expected_unique) = intern(expected);
        let (typed_ids, typed_unique) = intern(typed);
        let pairs = expected_unique
            .iter()
            .flat_map(|e| {
                typed_unique
                    .iter()
                    .map(|t| (Pair::classify(e, t), Prefix::of(e, t)))
            })
            .collect();
        Self {
            expected_ids,
            typed_ids,
            width: typed_unique.len(),
            pairs,
        }
    }

    fn cell(&self, expected: usize, typed: usize) -> (Pair, Prefix) {
        self.pairs[self.expected_ids[expected] * self.width + self.typed_ids[typed]]
    }

    fn get(&self, expected: usize, typed: usize) -> Pair {
        self.cell(expected, typed).0
    }
}

fn intern(tokens: &[Token]) -> (Vec<usize>, Vec<&Token>) {
    let mut seen = HashMap::new();
    let mut unique = Vec::new();
    let ids = tokens
        .iter()
        .map(|token| {
            *seen.entry(token.text.as_str()).or_insert_with(|| {
                unique.push(token);
                unique.len() - 1
            })
        })
        .collect();
    (ids, unique)
}

struct Aligner<'a> {
    /// One pass of the passage; indices wrap around it.
    expected: &'a [Token],
    typed: &'a [Token],
    rules: &'a ErrorRules,
    script: Script,
    pairs: PairTable,
}

pub(crate) fn align(
    expected: &[Token],
    passes: usize,
    typed: &[Token],
    rules: &ErrorRules,
    script: Script,
    unfinished: Unfinished,
) -> Alignment {
    let aligner = Aligner {
        expected,
        typed,
        rules,
        script,
        pairs: PairTable::new(expected, typed),
    };
    let rows = expected.len() * passes;
    let (ops, reached) = aligner.fill(rows, unfinished);
    Alignment {
        steps: aligner.trace(&ops, reached),
        reached,
    }
}

impl Aligner<'_> {
    /// Returns the best operation for every cell and the passage row to end on.
    fn fill(&self, rows: usize, unfinished: Unfinished) -> (Vec<Op>, usize) {
        let columns = self.typed.len() + 1;
        let mut ops = vec![Op::Omit; (rows + 1) * columns];
        // Joins look back four rows, so five live rows are enough.
        let mut costs = vec![vec![UNREACHABLE; columns]; MAX_PIECES + 1];
        let mut end = (UNREACHABLE, 0);

        for row in 0..=rows {
            let live = row % costs.len();
            for column in 0..columns {
                let mut best = (UNREACHABLE, Op::Omit);
                if row == 0 && column == 0 {
                    best.0 = 0;
                }
                let mut consider = |op: Op| {
                    let (up, left) = op.span();
                    if up > row || left > column {
                        return;
                    }
                    let Some(step) = self.cost(op, row - up, column - left) else {
                        return;
                    };
                    let from = costs[(row - up) % costs.len()][column - left];
                    let total = from.saturating_add(step);
                    if total < best.0 {
                        best = (total, op);
                    }
                };
                consider(Op::Pair);
                consider(Op::Swap);
                // Spans end here, so look for the piece that could end one.
                for op in Op::JOINS.into_iter().chain(Op::SPLITS) {
                    if self.may_span(op, row, column) {
                        consider(op);
                    }
                }
                consider(Op::Omit);
                consider(Op::Add);
                costs[live][column] = best.0;
                ops[row * columns + column] = best.1;
            }
            let last = costs[live][columns - 1];
            if last < end.0 || (row == rows && unfinished == Unfinished::Omission) {
                end = (last, row);
            }
        }
        (ops, end.1)
    }

    /// Whether the first piece of a fused or broken word ending at this cell
    /// begins the whole word.
    fn may_span(&self, op: Op, row: usize, column: usize) -> bool {
        let (up, left) = op.span();
        if up > row || left > column {
            return false;
        }
        let needed = if up > 1 {
            Prefix::ExpectedBeginsTyped
        } else {
            Prefix::TypedBeginsExpected
        };
        self.pairs.cell(self.wrap(row - up), column - left).1 == needed
    }

    /// Packed cost of applying `op` at a position, or `None` if it does not fit.
    fn cost(&self, op: Op, row: usize, column: usize) -> Option<u64> {
        let (units, distance) = match op {
            Op::Pair => {
                let pair = self.pairs.get(self.wrap(row), column);
                (pair.units(self.rules), pair.distance())
            }
            Op::Omit => (
                self.lone_units(self.expected_at(row), self.rules.omission),
                0,
            ),
            Op::Add => (self.lone_units(&self.typed[column], self.rules.addition), 3),
            Op::Swap => (self.swap_units(row, column)?, 2),
            Op::Join2 | Op::Join3 | Op::Join4 | Op::Split2 | Op::Split3 | Op::Split4 => {
                let (up, left) = op.span();
                (self.spacing_units(row, up, column, left)?, left as u64)
            }
        };
        Some(u64::from(units) << 32 | distance)
    }

    /// Prices two crossed words. Punctuation may stay in place, as in
    /// "the report." typed as "report the.".
    fn swap_units(&self, row: usize, column: usize) -> Option<u32> {
        let (a, b) = (self.wrap(row), self.wrap(row + 1));
        let crossed = [self.pairs.get(a, column + 1), self.pairs.get(b, column)];
        if !crossed.iter().all(|pair| pair.same_word()) {
            return None;
        }
        let (first, second) = (&self.expected[a], &self.expected[b]);
        if first.core_lower == second.core_lower || first.is_punctuation() {
            return None;
        }
        let in_place = first.marks() == self.typed[column].marks()
            && second.marks() == self.typed[column + 1].marks();
        let slips: u32 = crossed
            .iter()
            .map(|pair| match pair {
                Pair::Punctuation if in_place => 0,
                Pair::CaseAndPunctuation if in_place => self.rules.case.units(),
                other => other.units(self.rules),
            })
            .sum();
        Some((self.rules.word_swap.units() + slips).min(4))
    }

    /// Prices fused or broken words when their letters otherwise agree.
    fn spacing_units(&self, row: usize, up: usize, column: usize, left: usize) -> Option<u32> {
        let many_expected = up > 1;
        let whole = if many_expected {
            &self.typed[column]
        } else {
            self.expected_at(row)
        };
        let count = up.max(left);
        let part = |i: usize| {
            if many_expected {
                self.expected_at(row + i)
            } else {
                &self.typed[column + i]
            }
        };
        // Cheap letter check first; this runs for every cell.
        let mut rest = whole.core_lower.as_str();
        for i in 0..count {
            let piece = part(i);
            if piece.is_punctuation() {
                return None;
            }
            rest = rest.strip_prefix(piece.core_lower.as_str())?;
        }
        if !rest.is_empty() {
            return None;
        }
        let joined = Token::new(
            (0..count).map(|i| part(i).text.as_str()).collect(),
            self.script,
        );
        let pair = Pair::classify(&joined, whole);
        if !pair.same_word() {
            return None;
        }
        let gaps = if many_expected { up as u32 - 1 } else { 1 };
        let units = gaps * self.rules.spacing.units() + pair.units(self.rules);
        Some(units.min(2 * up as u32))
    }

    /// A stray or missing punctuation mark is a punctuation slip, not a word.
    fn lone_units(&self, token: &Token, word: Severity) -> u32 {
        if token.is_punctuation() {
            word.units().min(self.rules.punctuation.units())
        } else {
            word.units()
        }
    }

    fn wrap(&self, row: usize) -> usize {
        row % self.expected.len()
    }

    fn expected_at(&self, row: usize) -> &Token {
        &self.expected[self.wrap(row)]
    }

    fn trace(&self, ops: &[Op], reached: usize) -> Vec<Step> {
        let columns = self.typed.len() + 1;
        let (mut row, mut column) = (reached, self.typed.len());
        let mut steps = Vec::new();
        while row > 0 || column > 0 {
            let op = ops[row * columns + column];
            let (up, left) = op.span();
            row -= up;
            column -= left;
            steps.push(self.step(op, row, column));
        }
        steps.reverse();
        steps
    }

    fn step(&self, op: Op, row: usize, column: usize) -> Step {
        let (up, left) = op.span();
        let units = self
            .cost(op, row, column)
            .map_or(0, |packed| (packed >> 32) as u32);
        // Several half slips stay visible as halves; a lone 2 is a full mistake.
        let halves_only = match op {
            Op::Pair => {
                self.pairs.get(self.wrap(row), column) == Pair::CaseAndPunctuation
                    && self.rules.case.units().max(self.rules.punctuation.units()) < 2
            }
            Op::Join2 | Op::Join3 | Op::Join4 | Op::Split2 | Op::Split3 | Op::Split4 => {
                self.rules.spacing.units() < 2
            }
            Op::Swap => self.rules.word_swap.units() < 2,
            Op::Omit | Op::Add => false,
        };
        let (full, half) = if halves_only {
            (0, units)
        } else {
            (units / 2, units % 2)
        };
        Step {
            kind: self.kind(op, row, column),
            expected_index: self.wrap(row),
            expected: (row..row + up)
                .map(|i| self.expected_at(i).text.clone())
                .collect(),
            typed_index: column,
            typed: self.typed[column..column + left]
                .iter()
                .map(|t| t.text.clone())
                .collect(),
            full,
            half,
        }
    }

    fn kind(&self, op: Op, row: usize, column: usize) -> StepKind {
        match op {
            Op::Pair => match self.pairs.get(self.wrap(row), column) {
                Pair::Exact => StepKind::Correct,
                Pair::Case => StepKind::Case,
                Pair::Punctuation => StepKind::Punctuation,
                Pair::CaseAndPunctuation => StepKind::CaseAndPunctuation,
                Pair::LetterSwap => StepKind::LetterSwap,
                Pair::Incomplete => StepKind::Incomplete,
                Pair::Spelling => StepKind::Spelling,
                Pair::Different => StepKind::Substitution,
            },
            Op::Omit => StepKind::Omission,
            Op::Add => {
                let word = &self.typed[column].lower;
                let same = |i: Option<usize>| {
                    i.and_then(|i| self.typed.get(i))
                        .is_some_and(|t| t.lower == *word)
                };
                if same(column.checked_sub(1)) || same(Some(column + 1)) {
                    StepKind::Repetition
                } else {
                    StepKind::Addition
                }
            }
            Op::Join2 | Op::Join3 | Op::Join4 => StepKind::MissingSpace,
            Op::Split2 | Op::Split3 | Op::Split4 => StepKind::SplitWord,
            Op::Swap => StepKind::WordSwap,
        }
    }
}
