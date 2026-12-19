import type { DispatchMap } from "./dispatch";

type Incoming = DispatchMap["MESSAGE_CREATE"];
export type MessageMiddleware = (message: Incoming, next: () => Promise<void>) => void | Promise<void>;

export function messageGuard({ channels = [], prefix = "", allowBots = false }: {
  channels?: readonly string[]; prefix?: string; allowBots?: boolean;
} = {}): MessageMiddleware {
  const allowed = new Set(channels);
  return (message, next) => {
    if (!allowBots && message.author?.bot) return;
    if (allowed.size && !allowed.has(message.channel_id ?? "")) return;
    if (!(message.content ?? "").startsWith(prefix)) return;
    return next();
  };
}

export async function runMessage(stack: readonly MessageMiddleware[], message: Incoming, end: () => Promise<void>) {
  let last = -1;
  async function run(index: number): Promise<void> {
    if (index <= last) throw new Error("next() called twice");
    last = index;
    const layer = stack[index];
    if (layer) await layer(message, () => run(index + 1));
    else await end();
  }
  await run(0);
}

/** One in-memory session. Keep separate instances for independent conversations. */
export class Form {
  readonly #steps: string[];
  readonly #name: string;
  #index = -1;
  #answers = new Map<string, unknown>();

  constructor(name: string, ...steps: string[]) {
    if (!steps.length || new Set(steps).size !== steps.length ||
        [name, ...steps].some(s => !s.trim() || s.includes(":"))) throw new Error("Invalid form or duplicate step");
    this.#name = name;
    this.#steps = steps;
  }
  get state() { return this.#index < 0 ? undefined : this.#name + ":" + this.#steps[this.#index]; }
  get data() { return Object.fromEntries(this.#answers); }
  advance() {
    if (this.#index + 1 >= this.#steps.length) return;
    this.#index++;
    return this.state;
  }
  rewind() {
    if (this.#index <= 0) return;
    this.#index--;
    return this.state;
  }
  capture(value: unknown) {
    if (this.#index < 0) throw new Error("Start the form first");
    this.#answers.set(this.#steps[this.#index], value);
    return this.advance();
  }
  finish() {
    const data = this.data;
    this.#index = -1;
    this.#answers.clear();
    return data;
  }
}
