import { expect, test } from "bun:test";
import { Logger, Gateway, MockCord, Router, messageGuard, provide } from "./index";

test("Gateway resumes a dropped connection and routes member chunks and opcode 8 limits", async () => {
  const mock = new MockCord();
  const levels: string[] = [];
  const logger = new Logger("gateway", { sink: e => levels.push(e.level) });
  const gateway = new Gateway({ intents: 3, logger });
  const seen: string[] = [];
  let first = 0;
  let result: unknown;
  gateway.on("READY", async (_, seq) => {
    first = seq;
    seen.push("READY");
    await mock.dropConnection();
  });
  gateway.on("RESUMED", (_, seq) => {
    seen.push("RESUMED");
    if (seq > first) {
      gateway.requestGuildMembers("999", { query: "Guest", nonce: "first" });
      gateway.requestGuildMembers("999", { nonce: "second" });
    }
  });
  gateway.on("GUILD_MEMBERS_CHUNK", data => seen.push(data.nonce!));
  gateway.on("RATE_LIMITED", data => {
    result = data;
    gateway.stop();
  });
  await gateway.start(AbortSignal.timeout(3500));
  expect(levels).toEqual(["SUCCESS", "RETRYING", "SUCCESS"]);
  expect(seen).toEqual(["READY", "RESUMED", "first"]);
  expect(result).toMatchObject({ opcode: 8, meta: { guild_id: "999", nonce: "second" } });
  expect((result as {retry_after: number}).retry_after).toBeGreaterThan(0);
});

test("Gateway rejects invalid settings", () => {
  expect(() => new Gateway({ mode: "PROD", intents: 1 })).toThrow();
  expect(() => new Gateway({ intents: -1 })).toThrow();
  expect(() => new Gateway({ intents: 0, shard: [3, 2] })).toThrow();
});

test("OAuth2 uses per-call credentials, widget stays binary", async () => {
  const { api } = new MockCord();
  expect((await api.getCurrentAuthorization("mock-user")).scopes).toContain("openid");
  expect((await api.getUserInfo("mock-user")).sub).toBe("2");
  await expect(api.getUserInfo("bad")).rejects.toThrow("401");
  expect((await api.rest.getBotApplicationInfo())?.id).toBe("1");
  expect((await api.rest.getPublicKeys())?.keys).toEqual([]);
  const image = await api.getGuildWidgetPng("999", "banner4");
  expect(image.slice(0, 4)).toEqual(new Uint8Array([137, 80, 78, 71]));
  await expect(api.getGuildWidgetPng("123")).rejects.toThrow("404");
});

test("all dispatch names route, missed ACK resumes, invalid session identifies, fatal close stops", async () => {
  const names = (await Bun.file(import.meta.dir + "/../tools/gateway-events.txt").text()).trim().split(/\r?\n/);
  const seen = new Set<string>();
  const sent: Array<{ op: number; d: any }> = [];
  const Native = globalThis.WebSocket;
  let connections = 0;
  class ScriptedSocket {
    static OPEN = 1;
    readyState = 1;
    onmessage?: (frame: { data: string }) => void;
    onclose?: (event: { code: number }) => void;
    constructor() {
      connections++;
      queueMicrotask(() => this.frame(10, { heartbeat_interval: 30 }));
    }
    frame(op: number, d: unknown, t?: string, s?: number) {
      this.onmessage?.({ data: JSON.stringify({ op, d, t, s }) });
    }
    send(raw: string) {
      const request = JSON.parse(raw);
      sent.push(request);
      queueMicrotask(() => {
        if (request.op === 2 && connections === 1) {
          this.frame(0, { session_id: "session", resume_gateway_url: "wss://invalid.example" }, "READY", 1);
          let seq = 1;
          for (const t of names.slice(1)) this.frame(0, {}, t, ++seq);
          // No ACK. The next scheduled heartbeat must reconnect.
        } else if (request.op === 6) this.frame(9, false);
        else if (request.op === 2) this.onclose?.({ code: 4014 });
      });
    }
    close() { this.readyState = 3; }
  }
  globalThis.WebSocket = ScriptedSocket as unknown as typeof WebSocket;
  try {
    const gateway = new Gateway({ intents: ["guilds", "guildMessages", "messageContent"], token: "ignored-in-mock" });
    for (const name of names) gateway.on(name as keyof import("./dispatch").DispatchMap, () => seen.add(name));
    await expect(gateway.start(AbortSignal.timeout(7500))).rejects.toThrow("4014");
    expect(seen).toEqual(new Set(names));
    expect(connections).toBe(3);
    expect(sent[0].d.intents).toBe(33281);
    expect(sent.map(item => item.op)).toEqual([2, 1, 6, 2]);
    expect(sent[2].d).toEqual({ token: "local", session_id: "session", seq: names.length });
  } finally {
    globalThis.WebSocket = Native;
  }
}, 9000);

test("client gateway exchanges messages with a second MockCord client", async () => {
  const mock = new MockCord();
  const gateway = mock.api.gateway({ intents: 1 | 512 | 32768 });
  const replies: string[] = [];
  gateway.use(messageGuard({ channels: ["123"], allowBots: true }), provide("room", m => m.channel_id));
  const labels: unknown[] = [];
  new Router().use(provide("label", (_, data) => "room-" + data.room))
    .command("!ping", (_, __, data) => labels.push(data.label)).mount(gateway);
  let answer: ReturnType<MockCord["ask"]> | undefined;
  gateway.on("READY", () => { answer = mock.ask("!ping", { user: "42", expected: "Pong!" }); });
  gateway.on("MESSAGE_CREATE", async message => {
    if (message.content === "!ping") await mock.api.sendMessage("123", "Pong!");
    if (message.author?.bot && message.content === "Pong!") {
      replies.push(message.content);
      gateway.stop();
    }
  });
  await gateway.start(AbortSignal.timeout(3000));
  expect(replies).toEqual(["Pong!"]);
  expect(labels).toEqual(["room-123"]);
  expect((await answer)?.content).toBe("Pong!");
});
