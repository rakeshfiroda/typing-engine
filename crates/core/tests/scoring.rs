//! Behaviour tests: published examples, edge cases, and properties.

use proptest::prelude::*;
use std::time::Duration;
use typing_engine::*;

fn rules_only() -> ExamProfile {
    Preset::SscCgl.profile(Language::English)
}

fn run_with(profile: &ExamProfile, passage: &str, typed: &str) -> Report {
    score(
        &Attempt::new(passage, typed, Duration::from_secs(600)),
        profile,
    )
    .unwrap()
}

fn run(passage: &str, typed: &str) -> Report {
    run_with(&rules_only(), passage, typed)
}

fn slips(report: &Report) -> Vec<StepKind> {
    report
        .steps
        .iter()
        .map(|s| s.kind)
        .filter(|k| *k != StepKind::Correct)
        .collect()
}

#[test]
fn published_error_examples() {
    use StepKind::*;
    let cases = [
        (
            "The office opens at nine",
            "The office opens nine",
            Omission,
            1,
            0,
        ),
        (
            "Submit the report today",
            "Submit the letter today",
            Substitution,
            1,
            0,
        ),
        (
            "Please sign here",
            "Please kindly sign here",
            Addition,
            1,
            0,
        ),
        ("the government said", "the goverment said", Spelling, 1, 0),
        (
            "Read the notice carefully",
            "Read the the notice carefully",
            Repetition,
            1,
            0,
        ),
        ("the application form", "the applica form", Incomplete, 1, 0),
        ("Send it now", "Sendit now", MissingSpace, 0, 1),
        ("Please wait", "Pl ease wait", SplitWord, 0, 1),
        ("I have it", "I h a ve it", SplitWord, 0, 1),
        ("Meet me in Jaipur", "Meet me in jaipur", Case, 0, 1),
        ("Yes, I agree.", "Yes I agree.", Punctuation, 0, 1),
        ("Pay the fees online", "Pay fees the online", WordSwap, 0, 1),
        ("I hope you win", "hope I you win", WordSwap, 0, 1),
        ("I am here", "I ma here", LetterSwap, 0, 1),
    ];
    for (passage, typed, kind, full, half) in cases {
        let report = run(passage, typed);
        assert_eq!(slips(&report), [kind], "{typed}");
        assert_eq!(
            (report.full_errors, report.half_errors),
            (full, half),
            "{typed}"
        );
    }
}

#[test]
fn a_misspelling_is_full_however_close() {
    let report = run(
        "an international organisation",
        "an internationel organisation",
    );
    assert_eq!((report.full_errors, report.half_errors), (1, 0));
}

#[test]
fn several_slips_in_one_word_cost_at_most_one() {
    let report = run("Yes, sir", "yes sir");
    assert_eq!((report.full_errors, report.half_errors), (0, 2));
    let report = run("Hello, sir", "helo sir");
    assert_eq!(report.total_errors, 1.0);
}

#[test]
fn swapped_words_around_punctuation() {
    let report = run("sign the report.", "sign report the.");
    assert_eq!(slips(&report), [StepKind::WordSwap]);
    assert_eq!((report.full_errors, report.half_errors), (0, 1));
    // The mark travelled with its word: also one swap.
    let report = run("sign the report. Now", "sign report. the Now");
    assert_eq!((report.full_errors, report.half_errors), (0, 1));
    // A lost mark and a lost capital are charged on top.
    let report = run("sign The report. Now", "sign report the Now");
    assert_eq!((report.full_errors, report.half_errors), (0, 3));
}

#[test]
fn a_skipped_line_costs_only_the_skipped_words() {
    let words: Vec<String> = (0..200).map(|i| format!("word{i}x")).collect();
    let typed = [&words[..60], &words[90..]].concat().join(" ");
    let report = run(&words.join(" "), &typed);
    assert_eq!(report.full_errors, 30);
    assert_eq!(report.correct_words, 170);
}

#[test]
fn untyped_tail_follows_the_profile() {
    let mut profile = rules_only();
    assert_eq!(run_with(&profile, "a b c d", "a b").total_errors, 0.0);
    profile.unfinished = Unfinished::Omission;
    assert_eq!(run_with(&profile, "a b c d", "a b").total_errors, 2.0);
}

#[test]
fn punctuation_inside_figures_matters() {
    assert_eq!(run("paid 10.5 lakh", "paid 105 lakh").full_errors, 1);
    assert_eq!(run("paid 105, then", "paid 105 then").half_errors, 1);
    let lone = run("one - two", "one two");
    assert_eq!((lone.full_errors, lone.half_errors), (0, 1));
}

#[test]
fn extra_spaces() {
    assert_eq!(
        run("go home. Now rest", "go home.  Now rest").total_errors,
        0.0
    );
    let report = run("go home now", "go  home now");
    assert_eq!(
        (report.half_errors, report.extra_spaces_before),
        (1, vec![1])
    );
    let aiims = Preset::AiimsCre.profile(Language::English);
    assert_eq!(
        run_with(&aiims, "go home now", "go  home now").total_errors,
        0.0
    );
    assert_eq!(run("one\n\n two", "one\n   two").half_errors, 1);
    assert_eq!(run("one\n two", "one\r\n two").half_errors, 0);
}

#[test]
fn untypable_differences_are_free() {
    assert_eq!(
        run("\u{201c}It\u{2019}s\u{201d} on", "\"It's\" on").total_errors,
        0.0
    );
    // Precomposed and decomposed QA, and a zero-width joiner.
    let hindi = Preset::SscCgl.profile(Language::Hindi);
    let report = run_with(
        &hindi,
        "\u{958}लम क्\u{200d}या है।",
        "\u{915}\u{93c}लम क्या है।",
    );
    assert_eq!(report.total_errors, 0.0);
    assert_eq!(run_with(&hindi, "यह है।", "यह है").half_errors, 1);
}

#[test]
fn legacy_fonts_treat_case_and_symbols_as_letters() {
    let mut profile = rules_only();
    profile.script = Script::LegacyFont;
    assert_eq!(run_with(&profile, "Hkkjr esa", "hkkjr esa").full_errors, 1);
    assert_eq!(run_with(&profile, "ns'k esa", "nsk esa").full_errors, 1);
}

fn words(n: usize) -> Vec<String> {
    // Four letters and a space: exactly five strokes, all distinct.
    (0..n)
        .map(|i| {
            let letter = |d: usize| char::from(b'a' + (i / d % 26) as u8);
            format!("{}{}{}q", letter(676), letter(26), letter(1))
        })
        .collect()
}

/// Types `count` words cycling through the passage, replacing `wrong` of them.
fn typed(passage: &[String], count: usize, wrong: usize) -> String {
    let mut out: Vec<String> = passage.iter().cycle().take(count).cloned().collect();
    for i in 0..wrong {
        out[i * (count / wrong.max(1))] = "ZZZZ9".into();
    }
    out.join(" ")
}

fn timed(
    exam: Preset,
    passage: usize,
    count: usize,
    wrong: usize,
    strokes: u32,
    mins: u64,
) -> Report {
    let passage = words(passage);
    let text = typed(&passage, count, wrong);
    let joined = passage.join(" ");
    let mut attempt = Attempt::new(&joined, &text, Duration::from_secs(mins * 60));
    attempt.strokes = Some(strokes);
    score(&attempt, &exam.profile(Language::English)).unwrap()
}

#[test]
fn published_speed_examples() {
    // NTPC: 400 words with 30 mistakes, 300-word passage retyped = 30 WPM.
    let ntpc = timed(Preset::RrbNtpc, 300, 400, 30, 2_000, 10);
    assert_eq!((ntpc.total_errors, ntpc.forgiven_errors), (30.0, 20.0));
    assert!((ntpc.net_wpm - 30.0).abs() < 1e-9);
    assert_eq!(ntpc.verdict, Verdict::Qualified);
    // DSSSB: 2,000 strokes, 10 mistakes = 35 WPM.
    let dsssb = timed(Preset::DsssbLdc, 400, 400, 10, 2_000, 10);
    assert!((dsssb.net_wpm - 35.0).abs() < 1e-9);
    assert_eq!(dsssb.verdict, Verdict::Qualified);
    // UPSSSC: 8 mistakes = a 15-word penalty.
    let up = timed(Preset::UpssscJuniorAssistant, 200, 160, 8, 800, 5);
    assert!((up.net_wpm - (160.0 - 15.0) / 5.0).abs() < 1e-9);
    // AIIMS: 3,000 strokes less 12 x 50 over 10 minutes = 48 WPM.
    let aiims = timed(Preset::AiimsCre, 600, 600, 12, 3_000, 10);
    assert!((aiims.net_wpm - 48.0).abs() < 1e-9);
}

#[test]
fn verdicts() {
    let short = timed(Preset::RrbNtpc, 400, 350, 0, 1_750, 10);
    assert_eq!(
        short.verdict,
        Verdict::NotQualified(vec![FailReason::PassageUnfinished])
    );
    let tiny = timed(Preset::AiimsCre, 600, 100, 0, 500, 15);
    assert_eq!(tiny.verdict, Verdict::InsufficientAttempt);
    assert_eq!(run("a b", "a b").verdict, Verdict::NotAssessed);
    let mut profile = rules_only();
    profile.qualification.max_error_percent = Some(5.0);
    let report = run_with(&profile, "one two three", "one two tree");
    assert_eq!(
        report.verdict,
        Verdict::NotQualified(vec![FailReason::ErrorPercent])
    );
}

#[test]
fn retyping_is_an_error_unless_allowed() {
    assert_eq!(run("one two", "one two one two").full_errors, 2);
    let mut profile = rules_only();
    profile.passage = PassageMode::Repeating;
    let report = run_with(&profile, "one two", "one two one");
    assert_eq!(
        (report.total_errors, report.passage_words_reached),
        (0.0, 3)
    );
}

#[test]
fn time_is_not_rounded() {
    let attempt = Attempt::new("abcd efgh", "abcd efgh", Duration::from_secs(90));
    let report = score(&attempt, &rules_only()).unwrap();
    assert!((report.gross_wpm - 9.0 / 5.0 / 1.5).abs() < 1e-12);
}

#[test]
fn bad_input() {
    let profile = rules_only();
    let minute = Duration::from_secs(60);
    let check = |p: &str, t: &str, d, profile: &ExamProfile| score(&Attempt::new(p, t, d), profile);
    assert_eq!(
        check(" ", "a", minute, &profile),
        Err(ScoreError::EmptyPassage)
    );
    assert_eq!(
        check("a", "a", Duration::ZERO, &profile),
        Err(ScoreError::ZeroElapsed)
    );
    let huge = "a ".repeat(9_000);
    assert_eq!(
        check(&huge, &huge, minute, &profile),
        Err(ScoreError::TooLong)
    );
    let mut bad = profile.clone();
    bad.speed.strokes_per_word = 0.0;
    assert_eq!(
        check("a", "a", minute, &bad),
        Err(ScoreError::InvalidProfile("strokes_per_word"))
    );
    let empty = check("a", "", minute, &profile).unwrap();
    assert_eq!((empty.total_errors, empty.accuracy_percent), (0.0, 0.0));
}

#[test]
fn profiles_round_trip_as_json() {
    for preset in Preset::ALL {
        for language in [Language::English, Language::Hindi] {
            let profile = preset.profile(language);
            let json = serde_json::to_string(&profile).unwrap();
            assert_eq!(serde_json::from_str::<ExamProfile>(&json).unwrap(), profile);
        }
    }
}

/// Exhaustive search over pair/omit/add, sharing no code with the engine.
fn brute_force(expected: &[&str], typed: &[&str]) -> u32 {
    let Some((t, typed_rest)) = typed.split_first() else {
        return 0; // The untyped tail is free.
    };
    let add = 2 + brute_force(expected, typed_rest);
    let Some((e, expected_rest)) = expected.split_first() else {
        return add;
    };
    let pair = if e == t { 0 } else { 2 } + brute_force(expected_rest, typed_rest);
    add.min(pair).min(2 + brute_force(expected_rest, typed))
}

proptest! {
    #[test]
    fn finds_the_cheapest_alignment(
        e in prop::collection::vec(prop::sample::select(vec!["cat", "dog", "sun"]), 1..7),
        t in prop::collection::vec(prop::sample::select(vec!["cat", "dog", "sun"]), 0..7),
    ) {
        let mut profile = rules_only();
        profile.errors.word_swap = Severity::Full;
        // A full-price swap still beats two mistakes, so compare as a bound.
        let report = run_with(&profile, &e.join(" "), &t.join(" "));
        let units = report.full_errors * 2 + report.half_errors;
        let best = brute_force(&e, &t);
        prop_assert!(units <= best);
        if !slips(&report).contains(&StepKind::WordSwap) {
            prop_assert_eq!(units, best);
        }
    }

    #[test]
    fn any_text_is_scored_consistently(passage in "\\PC{0,80}", typed in "\\PC{0,80}", legacy: bool) {
        let mut profile = rules_only();
        if legacy { profile.script = Script::LegacyFont; }
        let attempt = Attempt::new(&passage, &typed, Duration::from_secs(60));
        let Ok(report) = score(&attempt, &profile) else {
            return Ok(());
        };
        // Every typed word appears once, in order.
        let mut next = 0;
        for step in &report.steps {
            prop_assert_eq!(step.typed_index, next);
            next += step.typed.len();
        }
        prop_assert_eq!(next, report.typed_words);
        let reached: usize = report.steps.iter().map(|s| s.expected.len()).sum();
        prop_assert_eq!(reached, report.passage_words_reached);
        prop_assert!((0.0..=100.0).contains(&report.accuracy_percent));
        prop_assert!(report.net_wpm <= report.gross_wpm);
    }

    #[test]
    fn a_perfect_copy_has_no_errors(text in "[a-zA-Z.,0-9' ]{1,120}") {
        let mut profile = rules_only();
        profile.errors.extra_space = Severity::Ignore;
        if let Ok(report) = score(&Attempt::new(&text, &text, Duration::from_secs(60)), &profile) {
            prop_assert_eq!(report.total_errors, 0.0);
            prop_assert_eq!(report.correct_words, report.typed_words);
        }
    }
}
