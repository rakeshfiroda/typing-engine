import type { Language, Preset } from '../wasm/typing_engine_wasm.js';
import type { TypewriterLayout } from './typewriter';

export type { Language };

/** `free`, `off`, or how many of the last words can be corrected. */
export type BackspaceRule = 'free' | 'off' | number;

export interface Exam {
  id: Preset;
  name: string;
  minutes: number;
  languages: Language[];
  backspace: BackspaceRule;
  /** The real screen marks wrong words. */
  marksErrors: boolean;
  rule: string;
}

export const exams: Exam[] = [
  {
    id: 'ssc_cgl',
    name: 'SSC CGL',
    minutes: 15,
    languages: ['english'],
    backspace: 'free',
    marksErrors: false,
    rule: 'Backspace allowed. Judged on mistakes, not speed.',
  },
  {
    id: 'rrb_ntpc',
    name: 'RRB NTPC',
    minutes: 10,
    languages: ['english', 'hindi'],
    backspace: 'off',
    marksErrors: false,
    rule: 'No backspace. You may retype the passage. 5% of words forgiven.',
  },
  {
    id: 'dsssb_ldc',
    name: 'DSSSB LDC',
    minutes: 10,
    languages: ['english', 'hindi'],
    backspace: 'free',
    marksErrors: false,
    rule: 'Backspace allowed. Each mistake costs 5 words (reported as 2 before).',
  },
  {
    id: 'upsssc_junior_assistant',
    name: 'UPSSSC Junior Assistant',
    minutes: 5,
    languages: ['english', 'hindi'],
    backspace: 2,
    marksErrors: true,
    rule: 'Backspace reaches 2 words back. First 5 mistakes forgiven.',
  },
  {
    id: 'aiims_cre',
    name: 'AIIMS CRE',
    minutes: 15,
    languages: ['english', 'hindi'],
    backspace: 'free',
    marksErrors: false,
    rule: 'Backspace allowed. Each mistake costs 10 words.',
  },
];

/** `system` leaves the keys to the device. */
export type Keyboard = 'system' | 'inscript' | TypewriterLayout;

export interface TestConfig {
  exam: Exam;
  language: Language;
  /** Shorter practice time, or `null` for the exam's own. */
  practiceMinutes: number | null;
  /** Mark the place and wrong words in the passage. */
  follow: boolean;
  passage: string;
  /** How key presses become Hindi. */
  keyboard: Keyboard;
  /** Pass mark for exams judged on mistakes. */
  maxErrorPercent: number | null;
}

export interface Outcome {
  typed: string;
  elapsedSeconds: number;
  corrections: number;
}
