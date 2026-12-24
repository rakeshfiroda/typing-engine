//! Exam rules, expressed as data so a new exam needs no new code.

use serde::{Deserialize, Serialize};

/// How much one slip costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Not an error in this exam.
    Ignore,
    /// Half a mistake.
    Half,
    /// One mistake.
    Full,
}

impl Severity {
    /// Cost in half-mistakes, so totals stay exact integers.
    pub(crate) const fn units(self) -> u32 {
        match self {
            Self::Ignore => 0,
            Self::Half => 1,
            Self::Full => 2,
        }
    }
}

/// How the text is encoded, which decides what counts as case or punctuation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Script {
    /// Unicode text: English, or Hindi in Mangal/Inscript.
    Unicode,
    /// Fonts such as Kruti Dev and DevLys that draw Hindi over ASCII codes.
    /// There `d` and `D` or `;` are different *letters*, so characters are
    /// compared as they are and no case or punctuation leniency applies.
    LegacyFont,
}

/// Cost of each kind of slip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(default, deny_unknown_fields)]
pub struct ErrorRules {
    /// A passage word was skipped.
    pub omission: Severity,
    /// An extra word was typed, including a repeated one.
    pub addition: Severity,
    /// A different word was typed.
    pub substitution: Severity,
    /// The word is misspelt.
    pub spelling: Severity,
    /// Only the start of the word was typed.
    pub incomplete: Severity,
    /// Two neighbouring letters were swapped.
    pub letter_swap: Severity,
    /// Two neighbouring words were swapped.
    pub word_swap: Severity,
    /// Only upper/lower case differs.
    pub case: Severity,
    /// Only punctuation differs.
    pub punctuation: Severity,
    /// A space is missing between words, or splits a word.
    pub spacing: Severity,
    /// More than one space between words. Two after a sentence are accepted.
    pub extra_space: Severity,
}

impl Default for ErrorRules {
    fn default() -> Self {
        Self {
            omission: Severity::Full,
            addition: Severity::Full,
            substitution: Severity::Full,
            spelling: Severity::Full,
            incomplete: Severity::Full,
            letter_swap: Severity::Full,
            word_swap: Severity::Half,
            case: Severity::Half,
            punctuation: Severity::Half,
            spacing: Severity::Half,
            extra_space: Severity::Half,
        }
    }
}

/// What typing past the end of the passage means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum PassageMode {
    /// Anything after the end is an addition.
    Once,
    /// The passage may be typed again from the start.
    Repeating,
}

/// How passage words left untyped at the end are treated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Unfinished {
    /// Time ran out; they cost nothing.
    Ignore,
    /// Each one is an omission.
    Omission,
}

/// Mistakes forgiven before the speed penalty applies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Allowance {
    /// Every mistake counts.
    None,
    /// A fixed number of mistakes.
    Fixed(f64),
    /// A percentage of the words typed.
    PercentOfWords(f64),
}

/// `net = (strokes / strokes_per_word - words_per_error * charged) / minutes`
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct SpeedRule {
    /// Keystrokes that make one standard word, normally 5.
    pub strokes_per_word: f64,
    /// Words deducted for each charged mistake.
    pub words_per_error: f64,
    /// Mistakes forgiven first.
    pub allowance: Allowance,
}

/// Pass conditions. Leave one as `None`/`false` to skip it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(default, deny_unknown_fields)]
pub struct Qualification {
    /// Lowest passing net speed.
    pub min_net_wpm: Option<f64>,
    /// Fewer keystrokes than this is an insufficient attempt.
    pub min_strokes: Option<u32>,
    /// Highest passing error percentage.
    pub max_error_percent: Option<f64>,
    /// The passage must be reached to its end at least once.
    pub full_passage: bool,
}

/// Everything needed to score one exam.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(deny_unknown_fields)]
pub struct ExamProfile {
    /// Display name.
    pub name: String,
    /// Scheduled length of the test.
    pub duration_secs: u32,
    /// Text encoding.
    pub script: Script,
    /// Cost of each slip.
    pub errors: ErrorRules,
    /// Whether retyping is allowed.
    pub passage: PassageMode,
    /// Treatment of the untyped tail.
    pub unfinished: Unfinished,
    /// Net speed formula.
    pub speed: SpeedRule,
    /// Pass conditions.
    pub qualification: Qualification,
}

/// Test language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// English.
    English,
    /// Hindi in Unicode. For Kruti Dev or DevLys, set
    /// [`ExamProfile::script`] to [`Script::LegacyFont`].
    Hindi,
}

/// Starting points for known exams.
///
/// The numbers come from public write-ups, not from the official
/// notifications. Check them against the current notification before relying
/// on a verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    /// SSC CGL. Has no pass mark: set `max_error_percent` for the post.
    SscCgl,
    /// RRB NTPC: 5% of words forgiven, then 10 words per mistake.
    RrbNtpc,
    /// DSSSB LDC with the disputed 5-word penalty (previously 2).
    DsssbLdc,
    /// UPSSSC Junior Assistant: 5 mistakes forgiven, then 5 words each.
    UpssscJuniorAssistant,
    /// AIIMS CRE: 50 strokes (10 words) per mistake.
    AiimsCre,
}

impl Preset {
    /// Every preset.
    pub const ALL: [Self; 5] = [
        Self::SscCgl,
        Self::RrbNtpc,
        Self::DsssbLdc,
        Self::UpssscJuniorAssistant,
        Self::AiimsCre,
    ];

    /// Builds the editable profile.
    #[must_use]
    pub fn profile(self, language: Language) -> ExamProfile {
        let by_language = |english, hindi| match language {
            Language::English => english,
            Language::Hindi => hindi,
        };
        let (name, minutes, words_per_error, allowance, min_net_wpm) = match self {
            Self::SscCgl => ("SSC CGL", 15, 0.0, Allowance::None, None),
            Self::RrbNtpc => (
                "RRB NTPC",
                10,
                10.0,
                Allowance::PercentOfWords(5.0),
                Some(by_language(30.0, 25.0)),
            ),
            Self::DsssbLdc => (
                "DSSSB LDC",
                10,
                5.0,
                Allowance::None,
                Some(by_language(35.0, 30.0)),
            ),
            Self::UpssscJuniorAssistant => (
                "UPSSSC Junior Assistant",
                5,
                5.0,
                Allowance::Fixed(5.0),
                Some(by_language(30.0, 25.0)),
            ),
            Self::AiimsCre => (
                "AIIMS CRE",
                15,
                10.0,
                Allowance::None,
                Some(by_language(35.0, 30.0)),
            ),
        };
        let mut profile = ExamProfile {
            name: name.to_owned(),
            duration_secs: minutes * 60,
            script: Script::Unicode,
            errors: ErrorRules::default(),
            passage: PassageMode::Once,
            unfinished: Unfinished::Ignore,
            speed: SpeedRule {
                strokes_per_word: 5.0,
                words_per_error,
                allowance,
            },
            qualification: Qualification {
                min_net_wpm,
                ..Qualification::default()
            },
        };
        match self {
            Self::SscCgl => profile.errors.letter_swap = Severity::Half,
            Self::RrbNtpc => {
                profile.passage = PassageMode::Repeating;
                profile.qualification.full_passage = true;
            }
            Self::AiimsCre => {
                profile.errors.extra_space = Severity::Ignore;
                // Qualifying speed x 5 strokes x 15 minutes.
                profile.qualification.min_strokes = Some(match language {
                    Language::English => 2_625,
                    Language::Hindi => 2_250,
                });
            }
            Self::DsssbLdc | Self::UpssscJuniorAssistant => {}
        }
        profile
    }
}
