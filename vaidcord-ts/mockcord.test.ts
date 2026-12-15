import { test, expect } from "bun:test";
import { Client, MockCord } from "./index";

test("require explicit credentials for production", () => {
  expect(() => new Client("PROD")).toThrow();
});

test("send and read back a local message", async () => {
  const api = new Client();
  const sent = await api.sendMessage("123", "**Bun** online");
  expect(sent.author.bot).toBe(true);
  expect(await api.listMessages("123")).toContainEqual(sent);
  await expect(api.sendMessage("123", " ")).rejects.toThrow("400");
  await expect(api.listMessages("999")).rejects.toThrow("404");
});

test("voice room relays a PCM frame to the other participant", async () => {
  const a = new WebSocket("ws://127.0.0.1:18081/voice");
  const b = new WebSocket("ws://127.0.0.1:18081/voice");
  b.binaryType = "arraybuffer";
  try {
    await Promise.all([a, b].map(ws => new Promise<void>((resolve, reject) => {
      ws.onopen = () => resolve();
      ws.onerror = reject;
    })));
    const data = new Promise<ArrayBuffer>(resolve => {
      b.onmessage = event => resolve(event.data);
    });
    const pcm = Int16Array.from({ length: 960 }, (_, i) => i - 480);
    a.send(pcm);
    expect(new Int16Array(await data)).toEqual(pcm);
  } finally {
    a.close();
    b.close();
  }
});

test("guest fixtures and message lifecycle stay in their channel", async () => {
  const mock = new MockCord();
  const api = mock.api;
  const before = await api.listMessages("123");
  expect(await api.listMessages("124")).toEqual([]);
  const guest = await mock.injectMessage("124", "42", "!join");
  expect(guest.author.id).toBe("42");
  expect(guest.author.bot).toBe(false);
  await expect(mock.injectMessage("124", "1", "fake bot")).rejects.toThrow("400");
  await expect(api.editMessage("124", guest.id, "changed")).rejects.toThrow("403");
  await expect(api.getMessage("123", guest.id)).rejects.toThrow("404");
  const sent = await api.sendMessage("124", "waiting");
  await api.editMessage("124", sent.id, "ready");
  expect((await api.getMessage("124", sent.id)).content).toBe("ready");
  await api.deleteMessage("124", sent.id);
  await expect(api.getMessage("124", sent.id)).rejects.toThrow("404");
  expect(await mock.resetChannel("124")).toBe(1);
  expect(await api.listMessages("124")).toEqual([]);
  expect(await api.listMessages("123")).toEqual(before);
});

test("a single HTTP failure leaves control requests usable", async () => {
  const mock = new MockCord();
  await mock.httpError(503);
  try {
    await mock.events();
    await expect(mock.api.listMessages("123")).rejects.toThrow("503");
    await mock.api.listMessages("123");
    expect((await mock.events()).some(e => e.type === "REST" && e.data.injected)).toBe(true);
  } finally {
    await mock.clearFaults();
  }
});

test("FSM reports bind to stored guest messages and preserve scope", async () => {
  const mock = new MockCord();
  const guest = await mock.injectMessage("123", "51", "!join");
  const member = await mock.reportState(guest, "member", null, "Signup:name");
  expect(member.user_id).toBe("51");
  const user = await mock.reportState(guest, "user", null, "Active");
  expect(await mock.states()).toContainEqual(member);
  expect(await mock.states()).toContainEqual(user);
  const next = await mock.reportState(guest, "member", "Signup:name", null);
  expect((await mock.states())[0]).toEqual(next);
  expect(await mock.states()).not.toContainEqual(member);
  await mock.api.deleteMessage("123", guest.id);
  await expect(mock.reportState(guest, "member", null, "bad")).rejects.toThrow("404");
});

test("guild search respects repeated filters and paginates the combined result", async () => {
  const mock = new MockCord();
  const first = await mock.injectMessage("123", "71", "Сигнал +&猫");
  const last = await mock.injectMessage("124", "72", "Сигнал +&猫");
  try {
    const page = await mock.api.searchGuildMessages("999", {
      content: "сигнал +&猫", author_id: ["71", "72"], channel_id: ["123", "124"],
      sort_order: "asc", offset: 1, limit: 1,
    });
    if ("retry_after" in page) throw Error("unexpected pending index");
    expect(page.total_results).toBe(2);
    expect(page.messages[0][0].id).toBe(last.id);
    expect(page.messages[0][0].hit).toBe(true);
    await expect(mock.api.searchGuildMessages("999", {limit: 26})).rejects.toThrow("400");
  } finally {
    await mock.api.deleteMessage("123", first.id);
    await mock.api.deleteMessage("124", last.id);
  }
});

test("wait for a pending index and stream two pages", async () => {
  const mock = new MockCord();
  const ids: string[] = [];
  try {
    for (let i = 0; i < 26; i++) ids.push((await mock.injectMessage("123", "93", "test")).id);
    await mock.indexPending(2);
    const seen: string[] = [];
    for await (const hit of mock.api.iterSearchHits("999", { author_id: ["93"], limit: 26 })) {
      seen.push(hit.id);
    }
    expect(seen).toEqual([...ids].reverse());
    await mock.indexPending(1, 11);
    await expect(mock.api.searchGuildMessagesReady("999")).rejects.toThrow("still pending");
  } finally {
    await mock.clearFaults();
    for (const id of ids) await mock.api.deleteMessage("123", id);
  }
});
