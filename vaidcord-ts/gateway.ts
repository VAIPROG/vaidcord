import { USER_AGENT } from "./metadata";
import type { Logger } from "./logging";
import type { IdentifyQueue } from "./shards";
import type { Router } from "./router";
import { runMessage, type MessageData, type MessageMiddleware } from "./conversation";
import { Intents, type IntentName } from "./intents";
import type { DispatchMap, DispatchName } from "./dispatch";

export interface GatewayOptions {
  logger?: Logger;
  mode?: "MOCK" | "PROD";
  token?: string;
  localBotId?: string;
  intents: number | readonly IntentName[];
  queue?: IdentifyQueue;
  shard?: [number, number];
  onError?: (error: unknown) => void;
}

type Handler = (data: Record<string, unknown>, sequence: number, dataContext: MessageData) => unknown;
const fatal = new Set([4004, 4010, 4011, 4012, 4013, 4014]);
const local = "ws://127.0.0.1:18081/gateway";
const discord = "wss://gateway.discord.gg/";

/** Discord Gateway v10, uncompressed JSON. Each instance owns one session. */
export class Gateway {
  #middleware: MessageMiddleware[] = [];

  include(...routers: Router[]) {
    for (const router of routers) router.mount(this);
    return this;
  }

  use(...layers: MessageMiddleware[]) {
    this.#middleware = [...this.#middleware, ...layers];
    return this;
  }

  readonly #handlers = new Map<string, Set<Handler>>();
  readonly #options: GatewayOptions;
  readonly #base: string;
  readonly #token: string;
  #session?: string;
  #resumeUrl?: string;
  #sequence: number | null = null;
  #socket?: WebSocket;
  #ready = false;
  #controller?: AbortController;
  #identified = 0;
  #failures = 0;

  constructor(options: GatewayOptions) {
    const { mode = "MOCK", token, shard } = options;
    const intents = typeof options.intents === "number" ? options.intents : Intents.select(...options.intents);
    if (!Number.isSafeInteger(intents) || intents < 0) throw new RangeError("Invalid intents");
    if (shard && (shard.length !== 2 || !shard.every(Number.isSafeInteger) || shard[0] < 0 || shard[0] >= shard[1]))
      throw new RangeError("Invalid shard");
    if (mode !== "MOCK" && (mode !== "PROD" || !token?.trim())) throw new Error("Expected MOCK or PROD with a token");
    this.#options = { logger: options.logger?.withLibrary("vaidcord.gateway"), intents, shard, queue: options.queue, onError: options.onError };
    this.#base = mode === "MOCK" ? local : discord;
    const id = options.localBotId;
    if (id !== undefined && !/^[1-9][0-9]{0,19}$/.test(id)) throw new TypeError("Invalid local bot ID");
    this.#token = mode === "MOCK" ? (id ? "local-" + id : "local") : token!;
  }

  on<K extends DispatchName>(name: K, handler: (data: DispatchMap[K], sequence: number, dataContext: MessageData) => unknown) {
    const set = this.#handlers.get(name) ?? new Set<Handler>();
    set.add(handler as Handler);
    this.#handlers.set(name, set);
    return () => set.delete(handler as Handler);
  }

  #reset() {
    this.#session = this.#resumeUrl = undefined;
    this.#sequence = null;
  }

  /** Set the voice icon or leave with channelId=null. Media needs a voice worker. */
  setVoiceMuted(guildId: string, channelId: string, mute: boolean, deaf: boolean) {
    this.updateVoiceState(guildId, channelId, {mute, deaf});
  }

  updateVoiceState(guildId: string, channelId: string | null, {mute = false, deaf = true} = {}) {
    if (!this.#ready || this.#socket?.readyState !== WebSocket.OPEN) throw Error("Gateway is not ready");
    if (!/^[1-9]\d*$/.test(guildId) || (channelId !== null && !/^[1-9]\d*$/.test(channelId)))
      throw RangeError("Invalid voice target");
    this.#socket.send(JSON.stringify({op: 4, d: {
      guild_id: guildId, channel_id: channelId, self_mute: mute, self_deaf: deaf,
    }}));
  }

  requestGuildMembers(guildId: string, { query = "", limit = 0, nonce }: { query?: string; limit?: number; nonce?: string } = {}) {
    if (!this.#ready || this.#socket?.readyState !== WebSocket.OPEN) throw new Error("Gateway is not ready");
    if (!/^\d+$/.test(guildId) || !Number.isInteger(limit) || limit < 0 || limit > 1000 ||
        (nonce && new TextEncoder().encode(nonce).length > 32)) throw new RangeError("Invalid member request");
    this.#socket.send(JSON.stringify({ op: 8, d: { guild_id: guildId, query, limit, nonce } }));
  }

  stop() {
    this.#controller?.abort();
    this.#socket?.close(1000);
  }

  async start(signal?: AbortSignal) {
    if (this.#controller) throw new Error("Gateway already started");
    const controller = this.#controller = new AbortController();
    const stop = () => this.stop();
    signal?.addEventListener("abort", stop, { once: true });
    try {
      while (!controller.signal.aborted && !signal?.aborted) {
        const code = await this.#connect();
        if (controller.signal.aborted) break;
        if (fatal.has(code)) {
          this.#options.logger?.failed("Gateway rejected session: " + code);
          throw new Error("Gateway rejected session: " + code);
        }
        this.#options.logger?.retrying("Gateway reconnect");
        if ([4003, 4005, 4007, 4009].includes(code)) this.#reset();
        const delay = Math.max(Math.min(30000, 250 * 2 ** this.#failures++),
          this.#base === discord && !this.#session ? this.#identified + 5000 - Date.now() : 0,
          (code === 4009 || code === 4099) ? 1000 + Math.random() * 4000 : 0);
        await new Promise<void>(resolve => {
          const done = () => {
            clearTimeout(timer);
            controller.signal.removeEventListener("abort", done);
            resolve();
          };
          const timer = setTimeout(done, delay);
          controller.signal.addEventListener("abort", done, { once: true });
        });
      }
    } finally {
      signal?.removeEventListener("abort", stop);
      this.#failures = 0;
      this.#controller = undefined;
      this.#reset();
    }
  }

  #connect(): Promise<number> {
    const url = new URL(this.#resumeUrl ?? this.#base);
    url.search = "v=10&encoding=json";
    return new Promise((resolve, reject) => {
      const pending = new AbortController();
      const ws = this.#socket = new WebSocket(url.href, { headers: { "User-Agent": USER_AGENT } });
      let heartbeat: ReturnType<typeof setTimeout> | undefined;
      let waiting = false, finished = false;
      let deadline = setTimeout(() => finish(4000), 30000);
      const finish = (code: number, failure?: unknown) => {
        if (finished) return;
        finished = true;
        pending.abort();
        clearTimeout(deadline);
        clearTimeout(heartbeat);
        this.#ready = false;
        this.#socket = undefined;
        ws.onmessage = ws.onclose = ws.onerror = null;
        if (ws.readyState < 2) ws.close(4000);
        if (failure) reject(failure);
        else resolve(code);
      };
      const send = (op: number, d: unknown) => {
        if (ws.readyState !== WebSocket.OPEN) return finish(4000);
        ws.send(JSON.stringify({ op, d }));
      };
      const beat = () => { waiting = true; send(1, this.#sequence); };
      ws.onclose = event => finish(event.code);
      ws.onerror = () => { /* close carries the fatal code */ };
      ws.onmessage = ({ data }) => {
        let frame;
        try { frame = JSON.parse(String(data)); } catch { return finish(4000); }
        if (!frame || typeof frame !== "object") return finish(4000);
        const { op, s, t, d } = frame;
        switch (op) {
          case 10: {
            const interval = d?.heartbeat_interval;
            if (!Number.isFinite(interval) || interval <= 0 || heartbeat) return finish(4000);
            const tick = () => {
              if (waiting) return finish(4000);
              beat();
              if (!finished) heartbeat = setTimeout(tick, interval);
            };
            heartbeat = setTimeout(tick, Math.random() * interval);
            if (this.#session && this.#sequence !== null) {
              send(6, { token: this.#token, session_id: this.#session, seq: this.#sequence });
            } else {
              const identify = () => {
                if (finished || ws.readyState !== WebSocket.OPEN) return false;
                this.#identified = Date.now();
                send(2, { token: this.#token, intents: this.#options.intents, shard: this.#options.shard,
                  properties: { os: process.platform, browser: "vaidcord", device: "vaidcord" } });
                clearTimeout(deadline);
                deadline = setTimeout(() => finish(4000), 30000);
              };
              if (this.#options.queue) {
                clearTimeout(deadline);
                void this.#options.queue.identify(this.#options.shard?.[0] ?? 0, pending.signal, identify)
                  .catch(error => finish(4000, error));
              } else identify();
            }
            break;
          }
          case 1: beat(); break;
          case 11: waiting = false; break;
          case 7: finish(4000); break;
          case 9: finish(d === true ? 4099 : 4009); break;
          case 0: {
            if (!Number.isSafeInteger(s) || typeof t !== "string" || !d || typeof d !== "object") return;
            if (t === "READY") {
              if (typeof d.session_id !== "string" || !d.session_id) return finish(4009);
              this.#session = d.session_id;
              // Never forward a token to a host supplied by an arbitrary dispatch.
              if (this.#base === discord && typeof d.resume_gateway_url === "string") {
                try {
                  const u = new URL(d.resume_gateway_url);
                  if (u.protocol === "wss:" && /^(?:[a-z0-9-]+\.)*discord\.gg$/.test(u.hostname) &&
                      !u.username && !u.password && !u.port) this.#resumeUrl = u.href;
                } catch { this.#resumeUrl = undefined; }
              }
            }
            if (t === "READY" || t === "RESUMED") {
              this.#ready = true;
              this.#options.logger?.success(t);
              clearTimeout(deadline);
              this.#failures = 0;
            }
            this.#sequence = s;
            if (t === "MESSAGE_CREATE" && this.#middleware.length) {
              const handlers = [...(this.#handlers.get(t) ?? [])];
              void runMessage(this.#middleware, d, async (data, event) => {
                await Promise.all(handlers.map(async fn => fn(event, s, data)));
              }).catch(this.#options.onError ?? console.error);
              break;
            }
            const context = Object.create(null);
            for (const fn of this.#handlers.get(t) ?? []) {
              Promise.resolve().then(() => fn(d, s, context)).catch(this.#options.onError ?? console.error);
            }
            break;
          }
        }
      };
    });
  }
}
