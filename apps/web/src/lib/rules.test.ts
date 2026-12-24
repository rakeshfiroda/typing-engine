import { expect, it } from 'vitest';
import { exams, type TestConfig } from './exams';
import { mark, rulesFor } from './rules';

const config = (id: string, extra: Partial<TestConfig> = {}): TestConfig => ({
  exam: exams.find((e) => e.id === id)!,
  language: 'english',
  practiceMinutes: null,
  follow: false,
  passage: 'the red fox ran over the hill',
  keyboard: 'system',
  maxErrorPercent: null,
  ...extra,
});

it('keeps the exam rules at full time and scales them for practice', () => {
  expect(rulesFor(config('aiims_cre')).qualification.min_strokes).toBe(2625);
  expect(rulesFor(config('aiims_cre', { practiceMinutes: 5 })).qualification.min_strokes).toBe(875);
  expect(rulesFor(config('rrb_ntpc')).qualification.full_passage).toBe(true);
  expect(rulesFor(config('rrb_ntpc', { practiceMinutes: 1 })).qualification.full_passage).toBe(false);
});

it('gives no verdict when stopped early, unless the passage is done', () => {
  const typed = (text: string, elapsedSeconds: number) =>
    mark(config('rrb_ntpc'), { typed: text, elapsedSeconds, corrections: 0 }).stoppedEarly;
  expect(typed('the red fox', 5)).toBe(true);
  expect(typed('the red fox', 600)).toBe(false);
  expect(typed('the red fox ran over the hill', 10)).toBe(false);
});

it('marks an empty attempt', () => {
  const { report } = mark(config('ssc_cgl'), { typed: '', elapsedSeconds: 900, corrections: 0 });
  expect(report.typed_words).toBe(0);
});

it('applies the pass mark chosen for the post', () => {
  const { report } = mark(config('ssc_cgl', { maxErrorPercent: 5 }), { typed: 'the rxxd fox', elapsedSeconds: 900, corrections: 0 });
  expect(report.verdict).toEqual({ status: 'not_qualified', reasons: ['error_percent'] });
});

it('counts font keystrokes for Kruti Dev only', () => {
  const strokes = (keyboard: TestConfig['keyboard']) =>
    mark(config('rrb_ntpc', { language: 'hindi', passage: 'क्षत्र', keyboard }), { typed: 'क्षत्र ', elapsedSeconds: 60, corrections: 0 }).report.strokes;
  expect(strokes('krutidev')).toBe(3);
  expect(strokes('remington_gail')).toBe(6);
});
