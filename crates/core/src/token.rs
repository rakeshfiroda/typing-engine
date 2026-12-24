//! Splits text into words and prepares the forms used for comparison.

use crate::profile::Script;
use unicode_normalization::UnicodeNormalization;

/// One whitespace-separated word.
#[derive(Debug, Clone)]
pub(crate) struct Token {
    /// Cleaned word as compared.
    pub text: String,
    /// `text` in lower case.
    pub lower: String,
    /// `text` without punctuation.
    pub core: String,
    /// `core` in lower case.
    pub core_lower: String,
    /// Characters of `core_lower`, for edit distance.
    pub letters: Vec<char>,
    /// Preceded by more spaces than allowed.
    pub extra_space: bool,
}

impl Token {
    pub fn new(text: String, script: Script) -> Self {
        let (lower, core) = match script {
            Script::Unicode => (text.to_lowercase(), strip_punctuation(&text)),
            Script::LegacyFont => (text.clone(), text.clone()),
        };
        let core_lower = match script {
            Script::Unicode => core.to_lowercase(),
            Script::LegacyFont => core.clone(),
        };
        Self {
            text,
            lower,
            core,
            letters: core_lower.chars().collect(),
            core_lower,
            extra_space: false,
        }
    }

    pub fn is_punctuation(&self) -> bool {
        self.core.is_empty()
    }

    /// Only the punctuation of the word.
    pub fn marks(&self) -> String {
        self.text.chars().filter(|&c| is_punctuation(c)).collect()
    }
}

pub(crate) fn tokenize(source: &str, script: Script) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut gap = 0_usize;
    let mut rest = source;
    while let Some(first) = rest.chars().next() {
        if first.is_whitespace() {
            // Line breaks and tabs are layout, so only runs of spaces count.
            gap = if matches!(first, ' ' | '\u{a0}') {
                gap.saturating_add(1)
            } else {
                usize::MIN
            };
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let text = clean(&rest[..end], script);
        rest = &rest[end..];
        if text.is_empty() {
            continue;
        }
        let allowed = match tokens.last() {
            None => usize::MAX,
            Some(previous) if ends_sentence(&previous.text, script) => 2,
            Some(_) => 1,
        };
        let mut token = Token::new(text, script);
        token.extra_space = gap > allowed;
        tokens.push(token);
        gap = 0;
    }
    tokens
}

fn ends_sentence(word: &str, script: Script) -> bool {
    script == Script::Unicode && word.ends_with(['.', '?', '!', '\u{964}'])
}

/// Removes differences a candidate cannot see or type: Unicode composition,
/// invisible characters, and curly quotes or long dashes.
fn clean(word: &str, script: Script) -> String {
    if script == Script::LegacyFont {
        return word.to_owned();
    }
    word.nfc()
        .filter_map(|c| match c {
            '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}' | '\u{ad}' => None,
            '\u{2018}' | '\u{2019}' => Some('\''),
            '\u{201c}' | '\u{201d}' => Some('"'),
            '\u{2010}'..='\u{2015}' => Some('-'),
            other => Some(other),
        })
        .collect()
}

fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation() || matches!(c, '\u{964}' | '\u{965}' | '\u{2026}')
}

/// Drops punctuation, except between digits: 10.5 and 105 are different
/// figures, not a punctuation slip.
fn strip_punctuation(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let digit = |index: Option<usize>| {
        index
            .and_then(|i| chars.get(i))
            .is_some_and(|c| c.is_numeric())
    };
    chars
        .iter()
        .enumerate()
        .filter(|&(i, &c)| !is_punctuation(c) || (digit(i.checked_sub(1)) && digit(Some(i + 1))))
        .map(|(_, &c)| c)
        .collect()
}
