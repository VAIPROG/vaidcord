export type Mode = "MOCK" | "PROD";

export interface Message {
  id: string;
  channel_id: string;
  content: string;
  author: { id: string; username: string; bot?: boolean };
}

interface SearchOptions {
  sort_order?: "asc" | "desc";
  sort_by?: "timestamp" | "relevance";
  offset?: number;
  limit?: number;
  min_id?: string;
  max_id?: string;
  slop?: number;
}

export interface MessageSearch extends SearchOptions {
  content?: string;
  author_id?: string[];
  channel_id?: string[];
  mentions?: string[];
  author_type?: string[];
  has?: string[];
  pinned?: boolean;
  include_nsfw?: boolean;
}

export interface ThreadSearch extends SearchOptions {
  name?: string;
  archived?: boolean;
  tag?: string[];
  tag_setting?: string;
}

export interface IndexPending {
  code: number;
  message: string;
  retry_after: number;
  documents_indexed: number;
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
    return this.#request<T>("/channels/" + channel + "/messages" + suffix, method, content);
  }

  async #request<T>(path: string, method: string, content?: string): Promise<T> {
    const res = await fetch(this.#base + path, {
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

  async #search<T>(resource: "guilds" | "channels", id: string, options: MessageSearch | ThreadSearch) {
    if (!/^[0-9]+$/.test(id)) throw new Error("Invalid resource ID");
    const params = new URLSearchParams();
    for (const [key, value] of Object.entries(options)) {
      if (value === undefined) continue;
      for (const item of Array.isArray(value) ? value : [value]) params.append(key, String(item));
    }
    const kind = resource === "guilds" ? "messages" : "threads";
    return this.#request<T | IndexPending>(`/${resource}/${id}/${kind}/search?${params}`, "GET");
  }

  searchGuildMessages(guild: string, options: MessageSearch = {}) {
    return this.#search<{ messages: (Message & { hit: boolean })[][]; total_results: number }>("guilds", guild, options);
  }

  searchThreads(channel: string, options: ThreadSearch = {}) {
    return this.#search<{ threads: {id: string; name: string}[]; total_results: number; has_more: boolean }>("channels", channel, options);
  }

  async #ready<T extends object>(fetchPage: () => Promise<T | IndexPending>): Promise<T> {
    let remaining = 10;
    for (let attempt = 0; attempt < 4; attempt++) {
      const page = await fetchPage();
      if (!("documents_indexed" in page && "retry_after" in page)) return page as T;
      const delay = page.retry_after;
      if (!Number.isInteger(delay) || delay < 0) throw Error("Invalid search retry_after");
      if (attempt === 3 || delay > remaining) break;
      remaining -= delay;
      await Bun.sleep(delay * 1000);
    }
    throw Error("Discord search index is still pending");
  }

  searchGuildMessagesReady(guild: string, options: MessageSearch = {}) {
    return this.#ready(() => this.searchGuildMessages(guild, options));
  }

  searchThreadsReady(channel: string, options: ThreadSearch = {}) {
    return this.#ready(() => this.searchThreads(channel, options));
  }

  async *iterSearchHits(guild: string, options: MessageSearch = {}): AsyncGenerator<Message> {
    const { limit = 100, offset = 0 } = options;
    if (!Number.isSafeInteger(limit) || limit < 0 || !Number.isInteger(offset) || offset < 0 || offset > 9975) {
      throw Error("Invalid search limit or offset");
    }
    const seen = new Set<string>();
    let cursor = offset;
    while (seen.size < limit && cursor <= 9975) {
      const page = await this.searchGuildMessagesReady(guild, {
        ...options, offset: cursor, limit: Math.min(25, limit - seen.size),
      });
      if (!page.messages.length) return;
      for (const group of page.messages) {
        for (const message of group) {
          if (!message.hit || seen.has(message.id)) continue;
          seen.add(message.id);
          yield message;
          if (seen.size === limit) return;
        }
      }
      cursor += page.messages.length;
      if (cursor >= page.total_results) return;
    }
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

  indexPending(count = 1, retryAfter = 0) {
    return this.#post("fault", { kind: "index_pending", count, retry_after: retryAfter });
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
