import { runMessage, type MessageMiddleware } from "./conversation";
import type { DispatchMap, DispatchName } from "./dispatch";
import type { Gateway } from "./gateway";

/** Compose feature modules before mounting them on one or more Gateway sessions. */
export class Router {
  readonly #bindings: Array<(gateway: Gateway) => () => void> = [];
  readonly #messages: Array<(data: DispatchMap["MESSAGE_CREATE"], seq: number) => unknown> = [];
  readonly #layers: MessageMiddleware[] = [];

  use(...layers: MessageMiddleware[]) {
    this.#layers.push(...layers);
    return this;
  }

  on<K extends DispatchName>(event: K, handler: (data: DispatchMap[K], seq: number) => unknown) {
    if (event === "MESSAGE_CREATE") {
      this.#messages.push(handler as (data: DispatchMap["MESSAGE_CREATE"], seq: number) => unknown);
    } else {
      this.#bindings.push(gateway => gateway.on(event, handler));
    }
    return this;
  }

  command(name: string, handler: (message: DispatchMap["MESSAGE_CREATE"], args: string) => unknown) {
    if (!name || /\s/.test(name)) throw new Error("Expected a command without spaces");
    return this.on("MESSAGE_CREATE", message => {
      const text = message.content ?? "";
      if (message.author?.bot || text.split(/\s/, 1)[0] !== name) return;
      return handler(message, text.slice(name.length).trim());
    });
  }

  mount(gateway: Gateway) {
    const remove = this.#bindings.map(bind => bind(gateway));
    const messages = [...this.#messages], layers = [...this.#layers];
    if (messages.length) remove.push(gateway.on("MESSAGE_CREATE", (data, seq) =>
      runMessage(layers, data, async () => {
        await Promise.all(messages.map(async handler => handler(data, seq)));
      })));
    return () => remove.forEach(off => off());
  }
}
