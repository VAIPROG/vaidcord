import type { DispatchMap } from "./dispatch";

type Incoming = DispatchMap["MESSAGE_CREATE"];
export type MessageData = Record<string, unknown>;
export type MessageNext = (message?: Incoming, data?: MessageData) => Promise<void>;
export abstract class BaseMiddleware {
  abstract handle(next: MessageNext, message: Incoming, data: MessageData): void | Promise<void>;
}
type Layer = (message: Incoming, next: MessageNext, data: MessageData) => void | Promise<void>;
export type MessageMiddleware = BaseMiddleware | Layer;

/** Resolve one field for downstream middleware and command handlers. */
export function provide(name: string, resolve: (message: Incoming, data: MessageData) => unknown): MessageMiddleware {
  return async (message, next, data) => {
    const value = await resolve(message, data);
    const had = Object.hasOwn(data, name), previous = data[name];
    data[name] = value;
    try { await next(); }
    finally {
      if (had) data[name] = previous;
      else delete data[name];
    }
  };
}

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

export async function runMessage(stack: readonly MessageMiddleware[], message: Incoming, end: (data: MessageData, message: Incoming) => Promise<void>, parent?: MessageData) {
  const data: MessageData = parent ? Object.assign(Object.create(null), parent) : Object.create(null);
  let last = -1;
  async function run(index: number, current: Incoming, context: MessageData): Promise<void> {
    if (index <= last) throw new Error("next() called twice");
    last = index;
    const layer = stack[index];
    if (!layer) return end(context, current);
    const next: MessageNext = (event = current, fields = context) => run(index + 1, event, fields);
    if (typeof layer === "function") await layer(current, next, context);
    else await layer.handle(next, current, context);
  }
  await run(0, message, data);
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
