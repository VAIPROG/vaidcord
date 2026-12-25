import type { Gateway } from "./gateway";

export interface SessionStartLimit {
  total: number;
  remaining: number;
  reset_after: number;
  max_concurrency: number;
}

function pause(ms: number, signal: AbortSignal) {
  return new Promise<void>(resolve => {
    const done = () => {
      clearTimeout(timer);
      signal.removeEventListener("abort", done);
      resolve();
    };
    const timer = setTimeout(done, ms);
    signal.addEventListener("abort", done, {once: true});
  });
}

/** One per token per process. Charge only when the socket actually sends IDENTIFY. */
export class IdentifyQueue {
  readonly #next = new Map<number, number>();
  readonly #concurrency: number;
  #remaining: number;
  readonly #reset: number;
  readonly #total: number;
  #refilled = false;

  constructor(limit: SessionStartLimit) {
    const {total, remaining, reset_after, max_concurrency} = limit;
    if (![total, remaining, reset_after, max_concurrency].every(Number.isSafeInteger) ||
        total < 1 || remaining < 0 || remaining > total || reset_after < 0 || max_concurrency < 1)
      throw new RangeError("Invalid Discord session start limit");
    this.#concurrency = max_concurrency;
    this.#remaining = remaining;
    this.#total = total;
    this.#reset = performance.now() + reset_after;
  }

  get remaining() {
    if (!this.#refilled && performance.now() >= this.#reset) {
      this.#remaining = this.#total;
      this.#refilled = true;
    }
    return this.#remaining;
  }

  async identify(shard: number, signal: AbortSignal, send: () => void | false) {
    const bucket = shard % this.#concurrency;
    while (!signal.aborted) {
      const delay = (this.#next.get(bucket) ?? 0) - performance.now();
      if (delay > 0) {
        await pause(Math.ceil(delay), signal);
        continue;
      }
      if (!this.remaining) throw new Error("Discord session start budget exhausted. Refresh /gateway/bot after reset.");
      if (send() === false) return;
      this.#remaining--;
      this.#next.set(bucket, performance.now() + 5000);
      return;
    }
  }
}

export class ShardGroup {
  #running = false;
  constructor(readonly shards: readonly Gateway[], readonly queue: IdentifyQueue) {}

  stop() {
    for (const shard of this.shards) shard.stop();
  }

  async start(signal?: AbortSignal) {
    if (this.#running) throw new Error("Shard group already started");
    this.#running = true;
    const runs = this.shards.map(shard => shard.start(signal));
    try {
      await Promise.all(runs);
    } finally {
      this.stop();
      await Promise.allSettled(runs);
      this.#running = false;
    }
  }
}
