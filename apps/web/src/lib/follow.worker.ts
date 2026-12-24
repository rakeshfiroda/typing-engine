import { initSync, score, type ExamProfile, type Step } from '../wasm/typing_engine_wasm.js';

export interface FollowSetup {
  module: WebAssembly.Module;
  passage: string;
  rules: ExamProfile;
}
export interface FollowRequest {
  typed: string;
  seconds: number;
}
export type FollowReply = Step[];

let setup: FollowSetup;

addEventListener('message', ({ data }: MessageEvent<FollowSetup | FollowRequest>) => {
  if ('module' in data) {
    setup = data;
    initSync({ module: data.module });
    return;
  }
  postMessage(score(setup.passage, data.typed, data.seconds, setup.rules).steps satisfies FollowReply);
});
