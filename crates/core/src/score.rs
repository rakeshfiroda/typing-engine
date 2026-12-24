//! Turns an alignment into totals, speeds and a verdict.

use crate::align::{Step, StepKind, align};
use crate::profile::{Allowance, ExamProfile, PassageMode};
use crate::token::tokenize;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Bounds memory: one byte per passage-word/typed-word pair.
const MAX_CELLS: usize = 64_000_000;

/// One finished test.
#[derive(Debug, Clone, Copy)]
pub struct Attempt<'a> {
    /// The passage.
    pub passage: &'a str,
    /// What was typed, after any corrections.
    pub typed: &'a str,
    /// Time to divide by. Not rounded.
    pub elapsed: Duration,
    /// Keystrokes from the caller's own log. `None` counts typed characters.
    pub strokes: Option<u32>,
}

impl<'a> Attempt<'a> {
    /// An attempt whose keystrokes are counted from the typed text.
    #[must_use]
    pub const fn new(passage: &'a str, typed: &'a str, elapsed: Duration) -> Self {
        Self {
            passage,
            typed,
            elapsed,
            strokes: None,
        }
    }
}

/// Why an attempt could not be scored.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ScoreError {
    /// No words to compare against.
    #[error("the passage has no words")]
    EmptyPassage,
    /// Speed would be undefined.
    #[error("elapsed time must be greater than zero")]
    ZeroElapsed,
    /// Comparison would need too much memory.
    #[error("the passage and typed text are too long to compare")]
    TooLong,
    /// A profile number is negative, infinite or not a number.
    #[error("invalid profile value: {0}")]
    InvalidProfile(&'static str),
}

/// Outcome against the profile's pass conditions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "status", content = "reasons", rename_all = "snake_case")]
pub enum Verdict {
    /// The profile sets no pass conditions.
    NotAssessed,
    /// Every condition is met.
    Qualified,
    /// Too little was typed to be judged.
    InsufficientAttempt,
    /// At least one condition failed.
    NotQualified(Vec<FailReason>),
}

/// A pass condition that was not met.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum FailReason {
    /// Net speed is too low.
    NetSpeed,
    /// Error percentage is too high.
    ErrorPercent,
    /// The end of the passage was not reached.
    PassageUnfinished,
}

/// Full result. Speeds are exact; round them only for display.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct Report {
    /// Full mistakes.
    pub full_errors: u32,
    /// Half mistakes.
    pub half_errors: u32,
    /// `full + half / 2`.
    pub total_errors: f64,
    /// Mistakes forgiven by the allowance.
    pub forgiven_errors: f64,
    /// Words typed exactly right.
    pub correct_words: usize,
    /// Words typed.
    pub typed_words: usize,
    /// Passage words reached, counting repeats.
    pub passage_words_reached: usize,
    /// The passage was reached to its end at least once.
    pub passage_completed: bool,
    /// Keystrokes used for speed.
    pub strokes: u32,
    /// Speed before penalties.
    pub gross_wpm: f64,
    /// Speed after penalties, never below zero.
    pub net_wpm: f64,
    /// Mistakes as a percentage of the passage words reached, at most 100.
    pub error_percent: f64,
    /// `100 - error_percent`, or 0 when nothing was typed.
    pub accuracy_percent: f64,
    /// Outcome.
    pub verdict: Verdict,
    /// Word-by-word alignment, including correct words.
    pub steps: Vec<Step>,
    /// Typed words preceded by too many spaces.
    pub extra_spaces_before: Vec<usize>,
}

/// Scores an attempt.
///
/// # Errors
/// See [`ScoreError`].
pub fn score(attempt: &Attempt<'_>, profile: &ExamProfile) -> Result<Report, ScoreError> {
    validate(profile)?;
    if attempt.elapsed.is_zero() {
        return Err(ScoreError::ZeroElapsed);
    }
    let expected = tokenize(attempt.passage, profile.script);
    if expected.is_empty() {
        return Err(ScoreError::EmptyPassage);
    }
    let typed = tokenize(attempt.typed, profile.script);

    let passes = match profile.passage {
        PassageMode::Once => 1,
        PassageMode::Repeating => typed.len() / expected.len() + 1,
    };
    let fits = expected
        .len()
        .checked_mul(passes)
        .and_then(|rows| (rows + 1).checked_mul(typed.len() + 1))
        .is_some_and(|cells| cells <= MAX_CELLS);
    let strokes = match attempt.strokes {
        Some(strokes) => Some(strokes),
        None => u32::try_from(attempt.typed.trim().chars().count()).ok(),
    };
    let (true, Some(strokes)) = (fits, strokes) else {
        return Err(ScoreError::TooLong);
    };

    let alignment = align(
        &expected,
        passes,
        &typed,
        &profile.errors,
        profile.script,
        profile.unfinished,
    );
    let extra_spaces_before: Vec<usize> =
        (0..typed.len()).filter(|&i| typed[i].extra_space).collect();
    let extra_units = profile.errors.extra_space.units();
    let extra = extra_spaces_before.len() as u32;

    let steps = alignment.steps;
    let full_errors = steps.iter().map(|s| s.full).sum::<u32>() + extra * (extra_units / 2);
    let half_errors = steps.iter().map(|s| s.half).sum::<u32>() + extra * (extra_units % 2);
    let total_errors = f64::from(full_errors) + f64::from(half_errors) / 2.0;

    let minutes = attempt.elapsed.as_secs_f64() / 60.0;
    let gross_words = f64::from(strokes) / profile.speed.strokes_per_word;
    let forgiven_errors = match profile.speed.allowance {
        Allowance::None => 0.0,
        Allowance::Fixed(count) => count,
        Allowance::PercentOfWords(percent) => gross_words * percent / 100.0,
    }
    .min(total_errors);
    let penalty = (total_errors - forgiven_errors) * profile.speed.words_per_error;

    let error_percent = if total_errors > 0.0 {
        (total_errors / alignment.reached.max(1) as f64 * 100.0).min(100.0)
    } else {
        0.0
    };
    let mut report = Report {
        full_errors,
        half_errors,
        total_errors,
        forgiven_errors,
        correct_words: steps.iter().filter(|s| s.kind == StepKind::Correct).count(),
        typed_words: typed.len(),
        passage_words_reached: alignment.reached,
        passage_completed: alignment.reached >= expected.len(),
        strokes,
        gross_wpm: gross_words / minutes,
        net_wpm: ((gross_words - penalty) / minutes).max(0.0),
        error_percent,
        accuracy_percent: if typed.is_empty() {
            0.0
        } else {
            100.0 - error_percent
        },
        verdict: Verdict::NotAssessed,
        steps,
        extra_spaces_before,
    };
    report.verdict = verdict(&report, profile);
    Ok(report)
}

fn verdict(report: &Report, profile: &ExamProfile) -> Verdict {
    let rules = &profile.qualification;
    if *rules == Default::default() {
        return Verdict::NotAssessed;
    }
    if report.typed_words == 0 || rules.min_strokes.is_some_and(|min| report.strokes < min) {
        return Verdict::InsufficientAttempt;
    }
    // Absorbs floating-point noise so an exact pass mark passes.
    const EPSILON: f64 = 1e-9;
    let checks = [
        (
            rules
                .min_net_wpm
                .is_some_and(|min| report.net_wpm + EPSILON < min),
            FailReason::NetSpeed,
        ),
        (
            rules
                .max_error_percent
                .is_some_and(|max| report.error_percent > max + EPSILON),
            FailReason::ErrorPercent,
        ),
        (
            rules.full_passage && !report.passage_completed,
            FailReason::PassageUnfinished,
        ),
    ];
    let failed: Vec<FailReason> = checks
        .into_iter()
        .filter_map(|(failed, reason)| failed.then_some(reason))
        .collect();
    if failed.is_empty() {
        Verdict::Qualified
    } else {
        Verdict::NotQualified(failed)
    }
}

fn validate(profile: &ExamProfile) -> Result<(), ScoreError> {
    let usable = |value: f64| value.is_finite() && value >= 0.0;
    let check = |ok: bool, field| ok.then_some(()).ok_or(ScoreError::InvalidProfile(field));
    let speed = &profile.speed;
    check(
        usable(speed.strokes_per_word) && speed.strokes_per_word > 0.0,
        "strokes_per_word",
    )?;
    check(usable(speed.words_per_error), "words_per_error")?;
    check(
        match speed.allowance {
            Allowance::None => true,
            Allowance::Fixed(value) | Allowance::PercentOfWords(value) => usable(value),
        },
        "allowance",
    )?;
    let rules = &profile.qualification;
    check(rules.min_net_wpm.is_none_or(usable), "min_net_wpm")?;
    check(
        rules.max_error_percent.is_none_or(usable),
        "max_error_percent",
    )
}
