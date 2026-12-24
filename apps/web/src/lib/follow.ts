import { wasmModule, type ExamProfile, type Step } from './engine';
import FollowWorker from './follow.worker?worker&inline';
import type { FollowRequest, FollowSetup } from './follow.worker';

/**
 * Marks the attempt while it is being typed, off the main thread, so typing
 * never waits for it. Only the newest text matters: older requests are dropped.
 */
export class Follower {
  readonly #worker = new FollowWorker();
  #busy = false;
  #waiting: FollowRequest | null = null;

  constructor(passage: string, rules: ExamProfile, onsteps: (steps: Step[]) => void) {
    this.#worker.postMessage({ module: wasmModule, passage, rules } satisfies FollowSetup);
    this.#worker.onmessage = ({ data }: MessageEvent<Step[]>) => {
      this.#busy = false;
      if (this.#waiting) this.#send(this.#waiting);
      onsteps(data);
    };
  }

  update(typed: string, seconds: number): void {
    const request = { typed, seconds };
    if (this.#busy) this.#waiting = request;
    else this.#send(request);
  }

  stop(): void {
    this.#worker.terminate();
  }

  #send(request: FollowRequest): void {
    this.#busy = true;
    this.#waiting = null;
    this.#worker.postMessage(request);
  }
}
