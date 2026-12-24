import { profile, score, type ExamProfile, type Report } from './engine';
import type { Outcome, TestConfig } from './exams';
import { krutiDevStrokes } from './typewriter';

export const testSeconds = (config: TestConfig): number =>
  (config.practiceMinutes ?? config.exam.minutes) * 60;

/** The exam's rules, adjusted when the test is shorter than the real one. */
export function rulesFor(config: TestConfig): ExamProfile {
  const rules = profile(config.exam.id, config.language);
  const share = testSeconds(config) / rules.duration_secs;
  rules.duration_secs = testSeconds(config);
  if (share < 1) {
    const { min_strokes } = rules.qualification;
    if (min_strokes) rules.qualification.min_strokes = Math.ceil(min_strokes * share);
    rules.qualification.full_passage = false;
  }
  if (config.maxErrorPercent !== null) rules.qualification.max_error_percent = config.maxErrorPercent;
  return rules;
}

export interface Result {
  report: Report;
  rules: ExamProfile;
  /** Stopped before time with passage left over: too little to judge. */
  stoppedEarly: boolean;
}

export function mark(config: TestConfig, outcome: Outcome): Result {
  const rules = rulesFor(config);
  const typed = outcome.typed.trimEnd();
  const strokes = config.keyboard === 'krutidev' ? krutiDevStrokes(typed) : undefined;
  const report = score(config.passage, typed, outcome.elapsedSeconds, rules, strokes);
  const timeLeft = testSeconds(config) - outcome.elapsedSeconds > 0.5;
  return { report, rules, stoppedEarly: timeLeft && !report.passage_completed };
}
