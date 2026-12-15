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

  async #messages<T>(channel: string, content?: string): Promise<T> {
    if (!/^[0-9]+$/.test(channel)) throw new Error("Invalid channel ID");
    const res = await fetch(this.#base + "/channels/" + channel + "/messages", {
      method: content === undefined ? "GET" : "POST",
      headers: { Authorization: "Bot " + this.#token, "Content-Type": "application/json" },
      body: content === undefined ? undefined : JSON.stringify({ content, allowed_mentions: { parse: [] } }),
      redirect: "error",
      signal: AbortSignal.timeout(10000),
    });
    if (!res.ok) throw new Error("Message request failed with status " + res.status);
    return (await res.json()) as T;
  }

  sendMessage(channel: string, content: string) {
    return this.#messages<Message>(channel, content);
  }

  listMessages(channel: string) {
    return this.#messages<Message[]>(channel);
  }
}
