import { USER_AGENT } from "./metadata";
export { USER_AGENT, VERSION } from "./metadata";
export { listenRadio, playRadio, type RadioOptions } from "./radio";
import { IdentifyQueue, ShardGroup, type SessionStartLimit } from "./shards";
import { Router } from "./router";
export { IdentifyQueue, ShardGroup, Router, type SessionStartLimit };
export { socks5Proxy, withNetwork, type NetworkOptions } from "./network";
export { BaseMiddleware, type MessageNext, Form, messageGuard, provide, type MessageData, type MessageMiddleware } from "./conversation";
import { WebhookClient, invitePath, readTargets, snowflake, targetsForm } from "./webhooks";
import { segment, withRateLimitRetry } from "./rest";
export { WebhookClient, type SendOptions } from "./webhooks";
export { Intents, type IntentName } from "./intents";
import { Gateway, type GatewayOptions } from "./gateway";
import { resources } from "./resources.gen";
export type Mode = "MOCK" | "PROD";

export interface Embed {
  title?: string;
  description?: string;
  color?: number;
  fields?: { name: string; value: string; inline?: boolean }[];
}

export interface Button {
  type: 2;
  label: string;
  custom_id: string;
  style: 1 | 2 | 3 | 4;
  disabled?: boolean;
}

export function button(label: string, customId: string, style: Button["style"] = 1): Button {
  if (!label.trim() || label.length > 80 || !customId.trim() || customId.length > 100)
    throw new RangeError("Expected a label of 1–80 characters and a custom ID of 1–100");
  return { type: 2, label, custom_id: customId, style };
}

export function actionRow(...buttons: Button[]) {
  if (!buttons.length || buttons.length > 5) throw new RangeError("Expected 1–5 buttons");
  return { type: 1 as const, components: buttons };
}

export interface MessagePayload {
  content?: string;
  embeds?: Embed[];
  components?: ReturnType<typeof actionRow>[];
}

export interface ButtonInteraction {
  id: string;
  token: string;
  type: 3;
  data: { component_type: 2; custom_id: string };
  message: Message;
  member: { user: Message["author"] };
}

export interface Message extends MessagePayload {
  pinned?: boolean;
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
  #metrics?: RestMetrics;

  withMetrics(metrics: RestMetrics) {
    this.#metrics = metrics;
    return this;
  }

  createForum(guild: string, name: string, tags: readonly string[] = [], gallery = false) {
    if (tags.length > 20 || tags.some(tag => !tag.trim() || [...tag].length > 20))
      throw new RangeError("Expected at most 20 tags of 1–20 characters");
    return this.rest.createGuildChannel(snowflake(guild), {
      name, type: 15, default_forum_layout: gallery ? 2 : 1,
      available_tags: tags.map(name => ({ name })),
    });
  }

  forumPost(channel: string, title: string, content: string, ...tagIds: string[]) {
    if (tagIds.length > 5) throw new RangeError("Expected at most five tag IDs");
    return this.rest.startThreadWithoutMessage(snowflake(channel), {
      name: title, applied_tags: tagIds.map(id => snowflake(id)),
      message: { content, allowed_mentions: { parse: [] } },
    });
  }

  readonly rest = resources(<T>(path: string, method: string, body?: object) => this.#request<T>(path, method, body));
  readonly #mode: Mode;
  readonly #base: string;
  readonly #token: string;

  readonly #proxy?: string;
  #socks?: ReturnType<typeof import("./socks").socksTransport>;

  constructor(mode: Mode = "MOCK", token = "", localBotId = "1", options: {proxyUrl?: string} = {}) {
    if (options.proxyUrl !== undefined) {
      if (mode !== "PROD" || typeof Bun === "undefined") throw Error("REST proxy requires Bun in PROD");
      try {
        const endpoint = new URL(options.proxyUrl);
        const socks = ["socks4:", "socks4a:", "socks5:", "socks5h:"].includes(endpoint.protocol);
        if ((!socks && !["http:", "https:"].includes(endpoint.protocol)) ||
            !endpoint.hostname || (socks && !endpoint.port) || endpoint.port === "0" ||
            (endpoint.protocol.startsWith("socks4") && (endpoint.username || endpoint.password)) ||
            !["", "/"].includes(endpoint.pathname) || endpoint.search || endpoint.hash) throw Error();
        this.#proxy = endpoint.href;
      } catch { throw Error("Invalid or unsupported REST proxy"); }
    }
    this.#mode = mode;
    if (mode === "MOCK") {
      this.#base = "http://127.0.0.1:18081/api/v10";
      this.#token = localBotId === "1" ? "local" : "local-" + snowflake(localBotId);
    } else if (mode === "PROD" && token.trim()) {
      this.#base = "https://discord.com/api/v10";
      this.#token = token;
    } else {
      throw new Error("Expected MOCK or PROD with a token");
    }
  }

  gateway(options: Omit<GatewayOptions, "mode" | "token">) {
    return new Gateway({ ...options, mode: this.#mode, token: this.#token, localBotId: this.#mode === "MOCK" ? this.#token.split("-")[1] : undefined });
  }

  /** Discover the recommended shard count and share one IDENTIFY budget. */
  async shards({ count, routers = [], ...options }: Pick<GatewayOptions, "intents" | "onError" | "logger"> & {
    count?: number; routers?: readonly Router[];
  }) {
    const info = await this.rest.getBotGateway();
    const total = count ?? info?.shards;
    if (typeof total !== "number" || !Number.isSafeInteger(total) || total < 1 || !info?.session_start_limit)
      throw new Error("Invalid Gateway shard metadata");
    const queue = new IdentifyQueue(info.session_start_limit as SessionStartLimit);
    if (total > queue.remaining) throw new Error("Insufficient Discord session starts for this shard group");
    const shards = Array.from({length: total}, (_, id) =>
      this.gateway({...options, shard: [id, total], queue}).include(...routers));
    return new ShardGroup(shards, queue);
  }

  async #messages<T>(channel: string, method: "GET" | "PATCH" | "POST" | "DELETE", content?: string | MessagePayload, id?: string): Promise<T> {
    if (!/^[0-9]+$/.test(channel)) throw new Error("Invalid channel ID");
    if (id !== undefined && !/^[0-9]+$/.test(id)) throw new Error("Invalid message ID");
    const suffix = id === undefined ? "" : "/" + id;
    const data = content === undefined ? undefined : this.#payload(content);
    return this.#request<T>("/channels/" + channel + "/messages" + suffix, method, data);
  }

  #payload(message: string | MessagePayload) {
    return { ...(typeof message === "string" ? { content: message } : message), allowed_mentions: { parse: [] } };
  }

  webhook(id: string, token: string) {
    const path = "/webhooks/" + snowflake(id) + "/" + segment(token);
    return new WebhookClient(<T>(method: string, suffix: string, payload?: object, event?: string) =>
      this.#request<T>(path + suffix, method, payload, undefined, false, event));
  }

  async getInviteTargetUsers(code: string) {
    return readTargets(await this.#request<string>(invitePath(code), "GET"));
  }

  updateInviteTargetUsers(code: string, ids: readonly string[]) {
    return this.#request<void>(invitePath(code), "PUT", targetsForm(ids));
  }

  async #request<T>(path: string, method: string, body?: object, bearer?: string, png = false, event?: string): Promise<T> {
    const metrics = this.#metrics;
    const start = metrics && performance.now();
    try {
      return await this.#send<T>(path, method, body, bearer, png, event, metrics);
    } finally {
      if (metrics && start !== undefined) metrics.observe((performance.now() - start) / 1000);
    }
  }

  async #send<T>(path: string, method: string, body?: object, bearer?: string, png = false, event?: string, metrics?: RestMetrics): Promise<T> {
    const csv = method === "GET" && path.startsWith("/invites/") && path.endsWith("/target-users");
    const headers = new Headers({ "User-Agent": USER_AGENT, Accept: png ? "image/png" : csv ? "text/csv" : "application/json" });
    if (!/^\/webhooks\/[^/]+\//.test(path)) headers.set("Authorization", bearer === undefined ? "Bot " + this.#token : "Bearer " + bearer);
    if (!(body instanceof FormData)) headers.set("Content-Type", "application/json");
    if (event !== undefined) headers.set("X-GitHub-Event", event);
    if (this.#proxy?.startsWith("socks") && !this.#socks) {
      const transport = await import("./socks").catch(() => {
        throw Error("SOCKS requires bun add socks@^2.8.7 undici@^7");
      });
      this.#socks = transport.socksTransport(new URL(this.#proxy));
    }
    const send = this.#socks ?? fetch;
    let attempts = 0;
    const res = await withRateLimitRetry(() => send(this.#base + path, {
      ...(this.#proxy && !this.#socks ? {proxy: this.#proxy} : {}),
      method,
      headers,
      body: body instanceof FormData ? body : JSON.stringify(body),
      redirect: "error",
      signal: AbortSignal.timeout(10000),
    }).then(response => {
      metrics?.attempt(response.status, attempts++ > 0);
      return response;
    }, error => {
      metrics?.attempt(0, attempts++ > 0);
      throw error;
    }), method);
    if (!res.ok) throw new Error("Message request failed with status " + res.status);
    if (csv) return await res.text() as T;
    if (png) {
      const bytes = new Uint8Array(await res.arrayBuffer());
      if (![137,80,78,71,13,10,26,10].every((v,i) => bytes[i] === v)) throw new Error("Expected a PNG widget");
      return bytes as T;
    }
    if (res.status === 204) return undefined as T;
    return (await res.json()) as T;
  }

  #userRequest<T>(path: string, token: string, method: string, body?: object) {
    if (!token || /\s/.test(token)) throw new TypeError("Expected an OAuth2 access token");
    return this.#request<T>(path, method, body, token);
  }

  uploadApplicationAttachment(applicationId: string, file: File) {
    const form = new FormData();
    form.set("file", file);
    return this.#request<Record<string, unknown>>(`/applications/${snowflake(applicationId)}/attachment`, "POST", form);
  }

  editApplicationCommandPermissions(applicationId: string, guildId: string, commandId: string, token: string, payload: Record<string, unknown>) {
    return this.#userRequest<Record<string, unknown>>(`/applications/${snowflake(applicationId)}/guilds/${snowflake(guildId)}/commands/${snowflake(commandId)}/permissions`, token, "PUT", payload);
  }

  updateApplicationRoleConnectionMetadata(applicationId: string, payload: readonly Record<string, unknown>[]) {
    return this.#request<Record<string, unknown>[] | null>(`/applications/${snowflake(applicationId)}/role-connections/metadata`, "PUT", payload);
  }

  groupDmAddRecipient(channelId: string, userId: string, payload: Record<string, unknown>) {
    return this.#request<Record<string, unknown> | undefined>(`/channels/${snowflake(channelId)}/recipients/${snowflake(userId)}`, "PUT", payload);
  }

  getGuildNewMemberWelcome(guildId: string) {
    return this.#request<Record<string, unknown> | undefined>(`/guilds/${snowflake(guildId)}/new-member-welcome`, "GET");
  }

  createGuildSticker(guildId: string, name: string, description: string, tags: string, file: File) {
    const form = new FormData();
    form.set("name", name);
    form.set("description", description);
    form.set("tags", tags);
    form.set("file", file);
    return this.#request<Record<string, unknown>>(`/guilds/${snowflake(guildId)}/stickers`, "POST", form);
  }

  bulkUpdateLobbyMembers(lobbyId: string, payload: readonly Record<string, unknown>[]) {
    return this.#request<Record<string, unknown>[] | null>(`/lobbies/${snowflake(lobbyId)}/members/bulk`, "POST", payload);
  }

  updateUserMessageExternalModerationMetadata(userId1: string, userId2: string, messageId: string, payload: Record<string, unknown>) {
    return this.#request<void>(`/partner-sdk/dms/${snowflake(userId1)}/${snowflake(userId2)}/messages/${snowflake(messageId)}/moderation-metadata`, "PUT", payload);
  }

  partnerSdkUnmergeProvisionalAccount(payload: Record<string, unknown>) {
    return this.#request<void>(`/partner-sdk/provisional-accounts/unmerge`, "POST", payload);
  }

  botPartnerSdkUnmergeProvisionalAccount(payload: Record<string, unknown>) {
    return this.#request<void>(`/partner-sdk/provisional-accounts/unmerge/bot`, "POST", payload);
  }

  partnerSdkToken(payload: Record<string, unknown>) {
    return this.#request<Record<string, unknown>>(`/partner-sdk/token`, "POST", payload);
  }

  botPartnerSdkToken(payload: Record<string, unknown>) {
    return this.#request<Record<string, unknown>>(`/partner-sdk/token/bot`, "POST", payload);
  }

  deleteCurrentUserApplicationRoleConnection(applicationId: string, token: string) {
    return this.#userRequest<void>(`/users/@me/applications/${snowflake(applicationId)}/role-connection`, token, "DELETE");
  }

  getCurrentUserApplicationRoleConnection(applicationId: string, token: string) {
    return this.#userRequest<Record<string, unknown>>(`/users/@me/applications/${snowflake(applicationId)}/role-connection`, token, "GET");
  }

  updateCurrentUserApplicationRoleConnection(applicationId: string, token: string, payload: Record<string, unknown>) {
    return this.#userRequest<Record<string, unknown>>(`/users/@me/applications/${snowflake(applicationId)}/role-connection`, token, "PUT", payload);
  }

  getCurrentUserConnections(token: string) {
    return this.#userRequest<Record<string, unknown>[] | null>(`/users/@me/connections`, token, "GET");
  }

  getCurrentUserGuildMember(guildId: string, token: string) {
    return this.#userRequest<Record<string, unknown>>(`/users/@me/guilds/${snowflake(guildId)}/member`, token, "GET");
  }

  #bearer(path: string, token: string) {
    if (!token || /\s/.test(token)) throw new TypeError("Expected an OAuth2 access token");
    return this.#request<Record<string, unknown>>(path, "GET", undefined, token);
  }

  getCurrentAuthorization(token: string) { return this.#bearer("/oauth2/@me", token); }
  getUserInfo(token: string) { return this.#bearer("/oauth2/userinfo", token); }

  getGuildWidgetPng(guild: string, style: "shield" | "banner1" | "banner2" | "banner3" | "banner4" = "shield") {
    if (!/^\d+$/.test(guild) || !/^(shield|banner[1-4])$/.test(style)) throw new TypeError("Invalid guild or style");
    return this.#request<Uint8Array>(`/guilds/${guild}/widget.png?style=${style}`, "GET", undefined, undefined, true);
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

  respond(interaction: Pick<ButtonInteraction, "id" | "token">, reply: string | MessagePayload) {
    if (!/^\d+$/.test(interaction.id) || !/^[A-Za-z0-9._-]+$/.test(interaction.token) || /^\.{1,2}$/.test(interaction.token))
      throw new Error("Invalid interaction");
    const data = this.#payload(reply);
    return this.#request<void>(`/interactions/${interaction.id}/${interaction.token}/callback`, "POST", { type: 4, data });
  }

  /** Bind one channel. Text and replies never ping users or roles. */
  chat(channelId: string) {
    const channel = snowflake(channelId);
    return {
      say: (text: string) => this.sendMessage(channel, text),
      reply: (id: string, text: string) => this.#request<Message>(
        `/channels/${channel}/messages`, "POST", {
          content: text, message_reference: {message_id: snowflake(id)},
          allowed_mentions: {parse: [], replied_user: false},
        }),
      get: (id: string) => this.getMessage(channel, snowflake(id)),
      edit: (id: string, text: string) => this.editMessage(channel, snowflake(id), text),
      delete: (id: string) => this.deleteMessage(channel, snowflake(id)),
      typing: () => this.rest.triggerTyping(channel),
      react: (id: string, emoji: string) => this.rest.addReaction(channel, snowflake(id), emoji),
      superReact: (id: string, emoji: string) => this.rest.addReaction(channel, snowflake(id), emoji, { burst: true }),
      unreact: (id: string, emoji: string) => this.rest.deleteOwnReaction(channel, snowflake(id), emoji),
      pin: (id: string) => this.rest.pinChannelMessage(channel, snowflake(id)),
      unpin: (id: string) => this.rest.unpinChannelMessage(channel, snowflake(id)),
    };
  }

  sendMessage(channel: string, content: string | MessagePayload) {
    return this.#messages<Message>(channel, "POST", content);
  }

  listMessages(channel: string) {
    return this.#messages<Message[]>(channel, "GET");
  }

  getMessage(channel: string, id: string) {
    return this.#messages<Message>(channel, "GET", undefined, id);
  }

  editMessage(channel: string, id: string, content: string | MessagePayload) {
    return this.#messages<Message>(channel, "PATCH", content, id);
  }

  deleteMessage(channel: string, id: string) {
    return this.#messages<void>(channel, "DELETE", undefined, id);
  }
}

/** Scenario controls always use loopback, independent of production clients. */
export class MockCord {
  readonly api: Client;
  constructor(readonly botId = "1") { this.api = new Client("MOCK", "", botId); }

  async superReact(channel: string, message: string, user: string, emoji: string, present = true) {
    await this.#post("reaction", {
      channel_id: channel, message_id: message, user_id: user, emoji, burst: true, present,
    });
  }

  async createBot(username: string) {
    const row = await this.#post<{ id: string }>("bots", { username });
    return new MockCord(snowflake(row.id));
  }

  async createGuild(name: string) {
    return snowflake((await this.#post<{id: string}>("guilds", { name })).id);
  }

  async createVoiceChannel(guild: string, name: string) {
    const row = await this.api.rest.createGuildChannel(snowflake(guild), { name, type: 2 });
    return snowflake(String(row?.id));
  }

  setBoosts(guild: string, count: number) {
    return this.#post<{premium_tier: number; premium_subscription_count: number}>(
      `guilds/${snowflake(guild)}/boosts`, { count }, undefined, "PUT");
  }

  async createChannel(name: string) {
    const row = await this.api.rest.createGuildChannel("999", { name, type: 0 });
    return snowflake(String(row?.id));
  }

  async #post<T>(action: "guilds" | `guilds/${string}/boosts` | "reaction" | "bots" | "wait" | "click" | "fsm" | "messages" | "reset" | "fault" | "events", data?: Record<string, unknown>, signal = AbortSignal.timeout(10000), method = data ? "POST" : "GET"): Promise<T> {
    const response = await fetch("http://127.0.0.1:18081/api/v10/mock/" + action, {
      method,
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(data),
      redirect: "error",
      signal,
    });
    if (!response.ok) throw new Error("MockCord status " + response.status);
    return (await response.json()) as T;
  }

  async setProfile(user: string, fields: { username?: string; global_name?: string | null; bio?: string | null; avatar?: string | null }) {
    if (!/^[1-9]\d*$/.test(user)) throw new TypeError("Expected a user ID");
    const res = await fetch("http://127.0.0.1:18081/api/v10/mock/users/" + user, {
      method: "PATCH", headers: { "Content-Type": "application/json" }, body: JSON.stringify(fields),
      redirect: "error", signal: AbortSignal.timeout(10000),
    });
    if (!res.ok) throw new Error("MockCord status " + res.status);
    return await res.json() as Message["author"] & { global_name?: string | null; bio?: string; avatar?: string | null };
  }

  clickButton(message: Pick<Message, "channel_id" | "id">, customId: string, user = "2") {
    return this.#post<ButtonInteraction>("click", {
      channel_id: message.channel_id, message_id: message.id, custom_id: customId, user_id: user,
    });
  }

  async ask(content: string, options: { channel?: string; user?: string; expected?: string; timeoutMs?: number } = {}) {
    const prompt = await this.injectMessage(options.channel ?? "123", options.user ?? "2", content);
    return this.waitForReply(prompt, { content: options.expected, timeoutMs: options.timeoutMs });
  }

  webhook() { return this.api.webhook("7", "mock-hook"); }

  waitForReply(prompt: Pick<Message, "channel_id" | "id">, options: { content?: string; timeoutMs?: number } = {}) {
    return this.#post<Message>("wait", {
      channel_id: prompt.channel_id, after: prompt.id, author_id: this.botId,
      content: options.content, timeout_ms: options.timeoutMs ?? 5000,
    });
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

  /** Match the newest retained click for a prompt, including clicks before polling started. */
  async waitForButton(
    message: Pick<Message, "id" | "channel_id">,
    { user, customId, timeout = 10000 }: { user?: string; customId?: string; timeout?: number } = {},
  ): Promise<ButtonInteraction> {
    const signal = AbortSignal.timeout(timeout);
    while (true) {
      signal.throwIfAborted();
      for (const event of await this.events(signal)) {
        if (event.type !== "INTERACTION_CREATE") continue;
        const click = event.data as unknown as ButtonInteraction;
        if (click.type === 3 && click.data.component_type === 2 && click.message.id === message.id &&
            click.message.channel_id === message.channel_id && (user === undefined || click.member.user.id === user) &&
            (customId === undefined || click.data.custom_id === customId)) return click;
      }
      await Bun.sleep(Math.min(100, timeout));
    }
  }

  events(signal?: AbortSignal) {
    return this.#post<Array<{id: number; time: number; type: string; data: Record<string, unknown>}>>("events", undefined, signal);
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

/** A two-button prompt. Route the response by its ":yes" or ":no" suffix. */
export function confirm(text: string, key: string): MessagePayload {
  if (!key.trim() || key.length > 96) throw new RangeError("Expected a key of 1–96 UTF-16 units");
  return {
    content: text,
    components: [actionRow(button("Confirm", key + ":yes", 3), button("Cancel", key + ":no", 2))],
  };
}

export { Gateway, type GatewayOptions };
export { voiceState } from "./dispatch";
export type { DispatchMap, DispatchName } from "./dispatch";

/** Run an isolated scenario, stopping only our child even when the callback throws. */
export async function withMockCord<T>(run: (mock: MockCord) => Promise<T>, binary = "mockcord") {
  const child = Bun.spawn([binary], { stdout: "pipe", stderr: "inherit" });
  const timer = setTimeout(() => child.kill(9), 10_000);
  try {
    const reader = child.stdout.getReader();
    let banner = "";
    while (!banner.includes("\n") && banner.length < 256) {
      const chunk = await reader.read();
      if (chunk.done) break;
      banner += new TextDecoder().decode(chunk.value);
    }
    if (banner.split("\n", 1)[0].trimEnd() !== "MockCord http://127.0.0.1:18081")
      throw Error("MockCord failed to start. Check port 18081");
    clearTimeout(timer);
    reader.releaseLock();
    return await run(new MockCord());
  } finally {
    clearTimeout(timer);
    if (child.exitCode === null) child.kill(9);
    await child.exited;
  }
}

/** Unix milliseconds. Pass decimal text or bigint to preserve all 64 bits. */
export function snowflakeTimeMs(id: string | bigint): number {
  if (typeof id !== "bigint" && (typeof id !== "string" || !/^(0|[1-9]\d{0,19})$/.test(id)))
    throw new TypeError("Expected an unsigned 64-bit snowflake");
  const value = BigInt(id);
  if (value < 0n || value > 0xffffffffffffffffn) throw new RangeError("Snowflake out of range");
  return Number(value >> 22n) + 1420070400000;
}

export function heading(text: string): string {
  return "# " + text;
}

export function subheading(text: string): string {
  return "## " + text;
}

export function subtext(text: string): string {
  return "-# " + text;
}

export function bullets(...items: string[]): string {
  return items.map((item) => "- " + item).join("\n");
}

export function numbered(...items: string[]): string {
  return items.map((item, i) => (i + 1) + ". " + item).join("\n");
}
export * from "./logging";
export * from "./metrics";
import type { RestMetrics } from "./metrics";
