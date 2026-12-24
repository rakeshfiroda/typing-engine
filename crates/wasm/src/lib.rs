//! JavaScript bindings.

use std::time::Duration;
use tsify::{Ts, Tsify};
use typing_engine::{Attempt, ExamProfile, Language, Preset, Report};
use wasm_bindgen::prelude::*;

/// Builds an editable exam profile.
#[wasm_bindgen]
pub fn profile(exam: Ts<Preset>, language: Ts<Language>) -> Result<Ts<ExamProfile>, JsError> {
    let profile = exam.to_rust()?.profile(language.to_rust()?);
    Ok(profile.into_ts()?)
}

/// Scores an attempt. Throws if the input is invalid.
#[wasm_bindgen]
pub fn score(
    passage: &str,
    typed: &str,
    seconds: f64,
    profile: Ts<ExamProfile>,
    strokes: Option<u32>,
) -> Result<Ts<Report>, JsError> {
    let mut attempt = Attempt::new(passage, typed, Duration::try_from_secs_f64(seconds)?);
    attempt.strokes = strokes;
    let report = typing_engine::score(&attempt, &profile.to_rust()?)?;
    Ok(report.into_ts()?)
}
