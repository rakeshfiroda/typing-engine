import {
  initSync,
  profile as buildProfile,
  score as runScore,
  type ExamProfile,
  type Report,
  type Step,
} from '../wasm/typing_engine_wasm.js';
import wasmUrl from '../wasm/typing_engine_wasm_bg.wasm?url&inline';

export type { ExamProfile, Report, Step };

// The module travels inside the script, so there is no second download to fail.
const base64 = wasmUrl.slice(wasmUrl.indexOf(',') + 1);
export const wasmModule = new WebAssembly.Module(Uint8Array.from(atob(base64), (c) => c.charCodeAt(0)));
initSync({ module: wasmModule });

export const profile = buildProfile;
export const score = (
  passage: string,
  typed: string,
  seconds: number,
  rules: ExamProfile,
  strokes?: number,
): Report => runScore(passage, typed, seconds, rules, strokes);