import type { Step } from './engine';
import type { BackspaceRule } from './exams';

/**
 * Enforces the backspace rule on the text itself, not on key presses, so
 * Ctrl+Backspace, selections, undo and touch keyboards all obey it.
 */
export class CorrectionGuard {
  /** Characters that can no longer change. */
  locked = 0;
  readonly #rule: BackspaceRule;

  constructor(rule: BackspaceRule) {
    this.#rule = rule;
  }

  /** Returns the text to keep: `next` if the rule allows it, else `previous`. */
  accept(previous: string, next: string): string {
    if (!next.startsWith(previous.slice(0, this.locked))) return previous;
    this.locked = Math.max(this.locked, this.#lockPoint(next));
    return next;
  }

  /** Whether typing may start at this caret. */
  canTypeAt(caret: number): boolean {
    return caret >= this.locked;
  }

  /** Records text from a keyboard that rewrites a letter as it is built. */
  compose(next: string): void {
    this.locked = this.#rule === 'off' ? next.length : Math.max(this.locked, this.#lockPoint(next));
  }

  #lockPoint(text: string): number {
    if (this.#rule === 'free') return 0;
    if (this.#rule === 'off') return text.length;
    const starts = [...text.matchAll(/\S+/g)].map((match) => match.index);
    return starts.at(-this.#rule) ?? 0;
  }
}

export interface Progress {
  /** Passage word to type next. */
  next: number;
  /** Passage words typed wrongly or skipped, in the current pass. */
  wrong: Set<number>;
}

export function progress(steps: Step[], passageWords: number): Progress {
  let next = 0;
  let wrong = new Set<number>();
  for (const step of steps) {
    if (step.expected.length === 0) continue;
    if (step.expected_index < next) wrong = new Set(); // Retyping from the top.
    if (step.kind !== 'correct') {
      step.expected.forEach((_, i) => wrong.add((step.expected_index + i) % passageWords));
    }
    next = step.expected_index + step.expected.length;
  }
  return { next: next % passageWords, wrong };
}

/** The text up to the last space: the word being typed is not wrong yet. */
export const finishedWords = (typed: string): string => typed.replace(/\S+$/, '');

export function clock(seconds: number): string {
  const whole = Math.max(0, Math.ceil(seconds));
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`;
}
