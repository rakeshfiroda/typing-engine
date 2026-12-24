//! Scores a typing test: finds the lowest-penalty alignment between a passage
//! and what was typed, classifies every slip, and applies an exam's speed rule.
//!
//! ```
//! use std::time::Duration;
//! use typing_engine::{Attempt, Language, Preset, score};
//!
//! let profile = Preset::RrbNtpc.profile(Language::English);
//! let attempt = Attempt::new("Meet me in Jaipur", "Meet me in jaipur", Duration::from_secs(60));
//! let report = score(&attempt, &profile)?;
//! assert_eq!((report.full_errors, report.half_errors), (0, 1));
//! # Ok::<(), typing_engine::ScoreError>(())
//! ```

mod align;
mod compare;
mod profile;
mod score;
mod token;

pub use align::{Step, StepKind};
pub use profile::{
    Allowance, ErrorRules, ExamProfile, Language, PassageMode, Preset, Qualification, Script,
    Severity, SpeedRule, Unfinished,
};
pub use score::{Attempt, FailReason, Report, ScoreError, Verdict, score};
