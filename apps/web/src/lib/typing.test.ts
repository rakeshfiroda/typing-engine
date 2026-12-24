import { describe, expect, it } from 'vitest';
import { exams } from './exams';
import { profile, score } from './engine';
import { inscript } from './inscript';
import { passages } from './passages';
import { CorrectionGuard, clock, finishedWords, progress } from './typing';

/** Applies each text in turn, as the screen does. */
function type(guard: CorrectionGuard, ...texts: string[]): string {
  return texts.reduce((kept, next) => guard.accept(kept, next), '');
}

describe('backspace rules', () => {
  it('free allows anything', () => {
    expect(type(new CorrectionGuard('free'), 'one two', 'on')).toBe('on');
  });

  it('off keeps every letter, wherever the change is made', () => {
    const guard = new CorrectionGuard('off');
    expect(type(guard, 'one tow', 'one to')).toBe('one tow');
    expect(guard.accept('one tow', 'Xone tow')).toBe('one tow');
    expect(guard.accept('one tow', 'one tow ')).toBe('one tow ');
  });

  it('a word limit does not slide back as words are deleted', () => {
    const guard = new CorrectionGuard(2);
    let text = type(guard, 'one two three four', 'one two three ', 'one two ');
    expect(text).toBe('one two ');
    text = guard.accept(text, 'one two');
    expect(text).toBe('one two ');
    expect(guard.accept(text, 'one two 3')).toBe('one two 3');
  });
});

describe('following the passage', () => {
  const rules = profile('rrb_ntpc', 'english');
  const at = (passage: string, typed: string) =>
    progress(score(passage, typed, 60, rules).steps, passage.split(' ').length);

  it('finds the place after a skipped word', () => {
    expect(at('a cat sat on the mat today', 'a sat on ')).toEqual({ next: 4, wrong: new Set([1]) });
  });

  it('starts clean when retyping', () => {
    expect(at('red blue green', 'red bXXXXXue green red ')).toEqual({ next: 1, wrong: new Set() });
  });

  it('ignores the unfinished word', () => {
    expect(finishedWords('one tw')).toBe('one ');
    expect(finishedWords('one ')).toBe('one ');
  });
});

it('formats the clock', () => {
  expect([600, 59.2, 0, -3].map(clock)).toEqual(['10:00', '1:00', '0:00', '0:00']);
});

it('has an Inscript key for every Hindi letter used', () => {
  const codes = ['Minus', 'Equal', 'BracketLeft', 'BracketRight', 'Backslash', 'Semicolon', 'Quote', 'Comma', 'Period', 'Slash',
    ...Array.from({ length: 10 }, (_, i) => `Digit${i}`),
    ...Array.from({ length: 26 }, (_, i) => `Key${String.fromCharCode(65 + i)}`)];
  const typeable = new Set(codes.flatMap((c) => [inscript(c, false), inscript(c, true)]).join(''));
  const used = new Set(passages.filter((p) => p.language === 'hindi').map((p) => p.text.normalize('NFC')).join('').replace(/\s/g, ''));
  expect([...used].filter((c) => !typeable.has(c))).toEqual([]);
});

it('exam times match the engine', () => {
  for (const exam of exams) expect(profile(exam.id, 'english').duration_secs).toBe(exam.minutes * 60);
});

it('has a long enough passage for every exam and language', () => {
  for (const exam of exams) for (const language of exam.languages) {
    const needed = profile(exam.id, language).qualification?.min_strokes ?? 0;
    const longest = Math.max(...passages.filter((p) => p.language === language).map((p) => p.text.length));
    expect(longest, `${exam.id} ${language}`).toBeGreaterThanOrEqual(needed);
  }
});
