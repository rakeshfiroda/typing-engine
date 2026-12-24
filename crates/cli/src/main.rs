//! Command-line front end for the scoring engine.

use clap::{Parser, Subcommand, ValueEnum};
use std::{error::Error, fs, path::PathBuf, process::ExitCode, time::Duration};
use typing_engine::{
    Attempt, ExamProfile, Language, Preset, Report, Script, StepKind, Verdict, score,
};

#[derive(Parser)]
#[command(version, about = "Score typing tests against exam rules")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Score a typed file against its passage
    Score {
        /// Passage text file
        passage: PathBuf,
        /// Typed text file
        typed: PathBuf,
        /// Built-in exam
        #[arg(long, value_enum, default_value_t = Exam::SscCgl)]
        exam: Exam,
        #[arg(long, value_enum, default_value_t = Lang::English)]
        language: Lang,
        /// Text is in a legacy Hindi font such as Kruti Dev
        #[arg(long)]
        legacy_font: bool,
        /// Custom profile JSON; replaces the exam, language and font options
        #[arg(long, conflicts_with_all = ["exam", "language", "legacy_font"])]
        profile: Option<PathBuf>,
        /// Seconds taken [default: the exam's duration]
        #[arg(long)]
        seconds: Option<f64>,
        /// Keystrokes from your own log [default: typed characters]
        #[arg(long)]
        strokes: Option<u32>,
        /// Print the full report as JSON
        #[arg(long)]
        json: bool,
    },
    /// Print a built-in exam as JSON, to edit and pass to --profile
    Profile {
        #[arg(value_enum)]
        exam: Exam,
        #[arg(long, value_enum, default_value_t = Lang::English)]
        language: Lang,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Exam {
    SscCgl,
    RrbNtpc,
    DsssbLdc,
    UpssscJuniorAssistant,
    AiimsCre,
}

#[derive(Clone, Copy, ValueEnum)]
enum Lang {
    English,
    Hindi,
}

fn preset(exam: Exam, language: Lang) -> ExamProfile {
    let preset = match exam {
        Exam::SscCgl => Preset::SscCgl,
        Exam::RrbNtpc => Preset::RrbNtpc,
        Exam::DsssbLdc => Preset::DsssbLdc,
        Exam::UpssscJuniorAssistant => Preset::UpssscJuniorAssistant,
        Exam::AiimsCre => Preset::AiimsCre,
    };
    preset.profile(match language {
        Lang::English => Language::English,
        Lang::Hindi => Language::Hindi,
    })
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: &PathBuf) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn run(command: Command) -> Result<(), Box<dyn Error>> {
    match command {
        Command::Profile { exam, language } => {
            println!("{}", serde_json::to_string_pretty(&preset(exam, language))?);
        }
        Command::Score {
            passage,
            typed,
            exam,
            language,
            legacy_font,
            profile,
            seconds,
            strokes,
            json,
        } => {
            let profile = match profile {
                Some(path) => serde_json::from_str(&read(&path)?)?,
                None => {
                    let mut profile = preset(exam, language);
                    if legacy_font {
                        profile.script = Script::LegacyFont;
                    }
                    profile
                }
            };
            let seconds = seconds.unwrap_or(f64::from(profile.duration_secs));
            let (passage, typed) = (read(&passage)?, read(&typed)?);
            let mut attempt = Attempt::new(&passage, &typed, Duration::try_from_secs_f64(seconds)?);
            attempt.strokes = strokes;
            let report = score(&attempt, &profile)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                print_summary(&profile.name, &report);
            }
        }
    }
    Ok(())
}

fn print_summary(name: &str, report: &Report) {
    println!("{name}");
    println!(
        "  Speed     {:.2} WPM gross, {:.2} WPM net",
        report.gross_wpm, report.net_wpm
    );
    println!(
        "  Mistakes  {} full, {} half = {} ({:.2} forgiven)",
        report.full_errors, report.half_errors, report.total_errors, report.forgiven_errors
    );
    println!("  Accuracy  {:.2}%", report.accuracy_percent);
    let verdict = match &report.verdict {
        Verdict::NotAssessed => "not assessed (no pass conditions set)".to_owned(),
        Verdict::Qualified => "qualified".to_owned(),
        Verdict::InsufficientAttempt => "insufficient attempt".to_owned(),
        Verdict::NotQualified(reasons) => format!("not qualified {reasons:?}"),
    };
    println!("  Result    {verdict}");
    for step in report.steps.iter().filter(|s| s.kind != StepKind::Correct) {
        println!(
            "    word {:>4}  {:<18} [{}] -> [{}]",
            step.expected_index + 1,
            format!("{:?}", step.kind),
            step.expected.join(" "),
            step.typed.join(" ")
        );
    }
    if !report.extra_spaces_before.is_empty() {
        println!("    extra spaces: {}", report.extra_spaces_before.len());
    }
}
