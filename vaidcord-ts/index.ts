export type Mode = "MOCK" | "PROD";

export interface Message {
  id: string;
  channel_id: string;
  content: string;
  author: { id: string; username: string; bot?: boolean };
}

export class Client {
  readonly #base: string;
  readonly #token: string;

  constructor(mode: Mode = "MOCK", token = "") {
    if (mode === "MOCK") {
      this.#base = "http://127.0.0.1:18081/api/v10";
      this.#token = "local";
    } else if (mode === "PROD" && token.trim()) {
      this.#base = "https://discord.com/api/v10";
      this.#token = token;
    } else {
      throw new Error("Expected MOCK or PROD with a token");
    }
  }

  async #messages<T>(channel: string, method: "GET" | "PATCH" | "POST" | "DELETE", content?: string, id?: string): Promise<T> {
    if (!/^[0-9]+$/.test(channel)) throw new Error("Invalid channel ID");
    if (id !== undefined && !/^[0-9]+$/.test(id)) throw new Error("Invalid message ID");
    const suffix = id === undefined ? "" : "/" + id;
    const res = await fetch(this.#base + "/channels/" + channel + "/messages" + suffix, {
      method,
      headers: { Authorization: "Bot " + this.#token, "Content-Type": "application/json" },
      body: content === undefined ? undefined : JSON.stringify({ content, allowed_mentions: { parse: [] } }),
      redirect: "error",
      signal: AbortSignal.timeout(10000),
    });
    if (!res.ok) throw new Error("Message request failed with status " + res.status);
    if (res.status === 204) return undefined as T;
    return (await res.json()) as T;
  }

  sendMessage(channel: string, content: string) {
    return this.#messages<Message>(channel, "POST", content);
  }

  listMessages(channel: string) {
    return this.#messages<Message[]>(channel, "GET");
  }

  getMessage(channel: string, id: string) {
    return this.#messages<Message>(channel, "GET", undefined, id);
  }

  editMessage(channel: string, id: string, content: string) {
    return this.#messages<Message>(channel, "PATCH", content, id);
  }

  deleteMessage(channel: string, id: string) {
    return this.#messages<void>(channel, "DELETE", undefined, id);
  }
}

/** Scenario controls always use loopback, independent of production clients. */
export class MockCord {
  readonly api = new Client("MOCK");

  async #post<T>(action: "fsm" | "messages" | "reset" | "fault" | "events", data?: Record<string, unknown>): Promise<T> {
    const response = await fetch("http://127.0.0.1:18081/api/v10/mock/" + action, {
      method: data ? "POST" : "GET",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(data),
      redirect: "error",
      signal: AbortSignal.timeout(10000),
    });
    if (!response.ok) throw new Error("MockCord status " + response.status);
    return (await response.json()) as T;
  }

  injectMessage(channel: string, user: string, content: string) {
    return this.#post<Message>("messages", { channel_id: channel, user_id: user, content });
  }

  async resetChannel(channel: string) {
    return (await this.#post<{ removed: number }>("reset", { channel_id: channel })).removed;
  }

  states() {
    return this.#post<StateReport[]>("fsm");
  }

  reportState(message: Message, scope: StateReport["scope"], before: string | null, after: string | null) {
    return this.#post<StateReport>("fsm", {
      channel_id: message.channel_id, message_id: message.id, scope, before, after,
    });
  }

  events() {
    return this.#post<Array<{id: number; time: number; type: string; data: Record<string, unknown>}>>("events");
  }

  dropConnection(onConnect = false) {
    return this.#post("fault", { kind: "drop_connection", next: onConnect });
  }

  httpError(status: 403 | 429 | 500 | 503) {
    return this.#post("fault", { kind: "http_error", status });
  }

  clearFaults() {
    return this.#post("fault", { kind: "clear" });
  }
}

export interface StateReport {
  channel_id: string;
  message_id: string;
  user_id: string;
  guild_id: string;
  scope: "member" | "user" | "channel" | "guild";
  before: string | null;
  after: string | null;
}
