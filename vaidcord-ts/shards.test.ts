import { expect, test } from "bun:test";
import { Client, Gateway, IdentifyQueue, Router, messageGuard } from "./index";
import { withRateLimitRetry } from "./rest";

const limits = {total: 5, remaining: 3, reset_after: 60_000, max_concurrency: 2};

test("identify buckets respect five seconds, cancellation and a shared budget", async () => {
  const queue = new IdentifyQueue(limits);
  const signal = new AbortController().signal;
  const sent: number[] = [];
  const identify = (id: number, stop = signal) => queue.identify(id, stop, () => { sent.push(performance.now()); });
  await identify(0);
  const abort = new AbortController();
  const waiting = identify(2, abort.signal);
  abort.abort();
  await waiting;
  await identify(1);
  expect(queue.remaining).toBe(1);
  expect(sent[1] - sent[0]).toBeLessThan(1000);
  await identify(2);
  expect(sent[2] - sent[0]).toBeGreaterThanOrEqual(5000);
  await expect(identify(3)).rejects.toThrow("exhausted");
  expect(sent).toHaveLength(3);
}, 9000);

test("reject malformed metadata and over-budget groups before opening sockets", async () => {
  const client = new Client("MOCK");
  expect(() => new IdentifyQueue({...limits, max_concurrency: 0})).toThrow();
  client.rest.getBotGateway = async () => ({shards: 4, session_start_limit: limits});
  await expect(client.shards({intents: 1})).rejects.toThrow("Insufficient");
  const queue = new IdentifyQueue({...limits, remaining: 0, reset_after: 0});
  expect(queue.remaining).toBe(limits.total);
});

test("mount feature modules with local middleware and independent cleanup", async () => {
  const gateway = new Gateway({intents: 0});
  const calls: string[] = [];
  let runs = 0;
  const router = new Router()
    .use(messageGuard({channels: ["123"]}), (_, next) => { runs++; return next(); })
    .command("!tag", (_, args) => calls.push(args))
    .command("!help", () => calls.push("help"));
  const handlers = new Set<(message: any) => unknown>();
  gateway.on = ((_: string, fn: (message: any) => unknown) => {
    handlers.add(fn);
    return () => handlers.delete(fn);
  }) as typeof gateway.on;
  const off = router.mount(gateway);
  const dispatch = async (content: string, channel_id = "123", bot = false) => {
    for (const fn of handlers) await fn({content, channel_id, author: {bot}});
  };
  await dispatch("!tagger");
  await dispatch("!tag  one two ");
  await dispatch("!help", "124");
  await dispatch("!help", "123", true);
  off();
  await dispatch("!help");
  expect(calls).toEqual(["one two"]);
  expect(runs).toBe(2);
});

test("MockCord group discovers its count and dispatches READY", async () => {
  const client = new Client("MOCK");
  let ready = 0;
  const feature = new Router().on("READY", () => { ready++; group.stop(); });
  const group = await client.shards({intents: 1, routers: [feature]});
  expect(group.shards).toHaveLength(1);
  await group.start(AbortSignal.timeout(2500));
  expect(ready).toBe(1);
  expect(group.queue.remaining).toBe(999);
});

test("only safe reads retry ambiguous failures and transient HTTP responses", async () => {
  let count = 0;
  const res = await withRateLimitRetry(async () => {
    if (++count === 1) throw Error("disconnected");
    if (count === 2) return new Response(null, {status: 503, headers: {"Retry-After":"0"}});
    return Response.json({ok: true});
  }, "GET");
  expect(res.status).toBe(200);
  expect(count).toBe(3);
  count = 0;
  await expect(withRateLimitRetry(async () => { count++; throw Error("lost"); }, "POST")).rejects.toThrow("lost");
  expect(count).toBe(1);
});

test("two sessions share the budget, send shard tuples and stop together on fatal close", async () => {
  const api = new Client("MOCK");
  api.rest.getBotGateway = async () => ({shards: 2, session_start_limit: limits});
  const group = await api.shards({intents: 1});
  const original = globalThis.WebSocket;
  const identified: number[][] = [];
  const closed: number[] = [];
  class Socket {
    static OPEN = 1;
    readyState = 1;
    onmessage?: (event: {data: string}) => void;
    onclose?: (event: {code: number}) => void;
    constructor() {
      queueMicrotask(() => this.onmessage?.({data: JSON.stringify({op: 10, d: {heartbeat_interval: 30000}})}));
    }
    send(data: string) {
      const {op, d} = JSON.parse(data);
      if (op !== 2) return;
      identified.push(d.shard);
      if (identified.length === 2) queueMicrotask(() => this.onclose?.({code: 4014}));
    }
    close(code: number) {
      this.readyState = 3;
      closed.push(code);
      this.onclose?.({code});
    }
  }
  globalThis.WebSocket = Socket as unknown as typeof WebSocket;
  try {
    await expect(group.start(AbortSignal.timeout(1000))).rejects.toThrow("4014");
    expect(identified).toEqual([[0, 2], [1, 2]]);
    expect(group.queue.remaining).toBe(1);
    expect(closed).toHaveLength(2);
  } finally {
    globalThis.WebSocket = original;
  }
});
